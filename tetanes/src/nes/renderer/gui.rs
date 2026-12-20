use crate::{
    feature,
    nes::{
        RunState,
        action::{Debug, DebugKind, DebugStep, Feature, Setting, Ui as UiAction},
        config::{Config, FrameRate, RecentRom, RendererConfig},
        emulation::FrameStats,
        event::{
            ConfigEvent, DebugEvent, EmulationEvent, NesEvent, NesEventProxy, RendererEvent,
            Response, UiEvent,
        },
        input::Gamepads,
        renderer::{
            gui::{
                debugger::CpuDebugger,
                keybinds::Keybinds,
                lib::{
                    ShortcutText, ShowShortcut, ToggleValue, ViewportOptions, cursor_to_zapper,
                    input_down,
                },
                ppu_viewer::PpuViewer,
                preferences::Preferences,
            },
            painter::RenderState,
            texture::Texture,
        },
        rom::{HOMEBREW_ROMS, RomAsset},
        version::Version,
    },
    sys::{SystemInfo, info::System},
};
use egui::{
    Align, Area, Button, CentralPanel, Color32, Context, CornerRadius, CursorIcon, Direction,
    DragValue, FontData, FontDefinitions, FontFamily, Frame, Grid, Image, Layout, Order, Panel,
    PopupCloseBehavior, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, Vec2,
    ViewportClass, ViewportId, Visuals,
    containers::menu::{MenuConfig, SubMenuButton},
    hex_color, include_image,
    style::{
        CodeVisuals, GridStyle, HandleShape, Selection, TableStyle, TextCursorStyle, WidgetVisuals,
    },
};
use egui_plot::{
    Corner, HLine, HoverPosition, Legend, Line, LineStyle, Plot, PlotBounds, PlotPoint, PlotPoints,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tetanes_core::{
    action::Action as DeckAction,
    common::{NesRegion, ResetKind},
    control_deck::LoadedRom,
    cpu::instr::InstrRef,
    debug::{Access, RunTo},
    input::PortDevice,
    ppu,
    time::{Duration, Instant},
};
use tracing::{error, info, warn};
use winit::event::WindowEvent;

pub mod debugger;
mod keybinds;
pub mod lib;
pub mod palette;
pub mod panes;
pub mod ppu_viewer;
mod preferences;

const UI_SETTINGS_TITLE: &str = "🔧 UI Settings";
#[cfg(debug_assertions)]
const UI_INSPECTION_TITLE: &str = "🔍 UI Inspection";
#[cfg(debug_assertions)]
const UI_MEMORY_TITLE: &str = "📝 UI Memory";

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Menu {
    About,
    Debugger,
    Keybinds,
    PerfStats,
    PpuViewer,
    Preferences,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MessageType {
    Info,
    Warn,
    Error,
}

#[derive(Debug)]
#[must_use]
pub struct Gui {
    ctx: Context,
    initialized: bool,
    /// `--debug` asked to stop the console, which waits for the first ROM to load.
    stop_for_debug: bool,
    title: String,
    tx: NesEventProxy,
    pub nes_texture: Texture,
    /// Splash logo shown while no ROM is loaded.
    logo_texture: Texture,
    corrupted_cpu_instr: Option<InstrRef>,
    pub run_state: RunState,
    pub menu_height: f32,
    nes_frame: Rect,
    about_open: bool,
    ui_settings_id: ViewportId,
    ui_settings_open: Arc<AtomicBool>,
    #[cfg(debug_assertions)]
    ui_inspection_id: ViewportId,
    #[cfg(debug_assertions)]
    ui_inspection_open: Arc<AtomicBool>,
    #[cfg(debug_assertions)]
    ui_memory_id: ViewportId,
    #[cfg(debug_assertions)]
    ui_memory_open: Arc<AtomicBool>,
    perf_stats_open: bool,
    /// Whether the plot was shown last frame, so the window can be resized when that changes.
    perf_stats_plot_shown: bool,
    update_window_open: bool,
    version: Version,
    pub keybinds: Keybinds,
    preferences: Preferences,
    debugger: CpuDebugger,
    ppu_viewer: PpuViewer,
    apu_mixer_open: bool,
    viewport_info_open: bool,
    replay_recording: bool,
    audio_recording: bool,
    frame_stats: FrameStats,
    /// Per-frame times, in seconds since [`Gui::start`] against milliseconds, for the plot.
    ///
    /// Capped at [`Gui::MAX_FRAME_TIME_HISTORY`] rather than at the configured history, so
    /// widening the plot's window shows samples already collected instead of starting over.
    frame_time_history: VecDeque<PlotPoint>,
    messages: Vec<(MessageType, String, Instant)>,
    pub loaded_rom: Option<LoadedRom>,
    about_homebrew_rom_open: Option<RomAsset>,
    start: Instant,
    sys: System,
    pub error: Option<String>,
    enable_auto_update: bool,
    dont_show_updates: bool,
}

impl Gui {
    const MSG_TIMEOUT: Duration = Duration::from_secs(3);
    const MAX_MESSAGES: usize = 5;
    const NO_ROM_LOADED: &'static str = "No ROM is loaded.";
    /// About five minutes at 60 fps, and the ceiling the history drag offers.
    const MAX_FRAME_TIME_HISTORY: usize = 18_000;

    /// Create a `Gui` instance.
    pub fn new(
        ctx: Context,
        tx: NesEventProxy,
        render_state: &mut RenderState,
        cfg: &Config,
    ) -> Self {
        let nes_texture = Texture::new(
            render_state,
            cfg.texture_size(),
            cfg.deck.region.aspect_ratio(),
            Some("nes frame"),
        );
        // The painter shades the textures it registered itself, so decoding the logo into one puts
        // it under the selected shader. Going through egui's image loader would leave it flat.
        let logo = image::load_from_memory(include_bytes!("../../../assets/tetanes.png"))
            .expect("tetanes.png is compiled in and decodes as a PNG")
            .to_rgba8();
        let logo_texture = Texture::new(
            render_state,
            Vec2::new(logo.width() as f32, logo.height() as f32),
            1.0,
            Some("tetanes logo"),
        );
        logo_texture.update(&render_state.queue, &logo);

        Self {
            ctx,
            initialized: false,
            stop_for_debug: cfg.renderer.open_debugger,
            title: Config::WINDOW_TITLE.to_string(),
            tx: tx.clone(),
            nes_texture,
            logo_texture,
            corrupted_cpu_instr: None,
            run_state: RunState::Running,
            menu_height: 0.0,
            nes_frame: Rect::ZERO,
            about_open: false,
            ui_settings_id: egui::ViewportId::from_hash_of(UI_SETTINGS_TITLE),
            ui_settings_open: Arc::new(AtomicBool::new(false)),
            #[cfg(debug_assertions)]
            ui_inspection_id: egui::ViewportId::from_hash_of(UI_INSPECTION_TITLE),
            #[cfg(debug_assertions)]
            ui_inspection_open: Arc::new(AtomicBool::new(false)),
            #[cfg(debug_assertions)]
            ui_memory_id: egui::ViewportId::from_hash_of(UI_MEMORY_TITLE),
            #[cfg(debug_assertions)]
            ui_memory_open: Arc::new(AtomicBool::new(false)),
            perf_stats_open: false,
            perf_stats_plot_shown: cfg.renderer.perf_stats_plot,
            update_window_open: false,
            version: Version::new(),
            keybinds: Keybinds::new(tx.clone()),
            preferences: Preferences::new(tx.clone()),
            debugger: CpuDebugger::new(tx.clone(), &cfg.renderer.debugger_panes),
            ppu_viewer: PpuViewer::new(tx, &cfg.renderer.ppu_viewer_panes, render_state),
            apu_mixer_open: false,
            viewport_info_open: false,
            replay_recording: false,
            audio_recording: false,
            frame_stats: FrameStats::new(),
            frame_time_history: VecDeque::new(),
            messages: Vec::new(),
            loaded_rom: None,
            about_homebrew_rom_open: None,
            start: Instant::now(),
            sys: System::default(),
            error: None,
            enable_auto_update: false,
            dont_show_updates: false,
        }
    }

    pub fn on_window_event(&mut self, event: &WindowEvent) -> Response {
        match event {
            WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. }
                if self.keybinds.wants_input() =>
            {
                Response {
                    consumed: true,
                    ..Default::default()
                }
            }
            _ => Response::default(),
        }
    }

    pub fn on_event(&mut self, queue: &wgpu::Queue, event: &mut NesEvent) {
        match event {
            NesEvent::Ui(UiEvent::UpdateAvailable(version)) => {
                self.version.set_latest(version.clone());
                self.update_window_open = true;
                self.ctx.request_repaint();
            }
            NesEvent::Emulation(event) => match event {
                EmulationEvent::ReplayRecord(recording) => {
                    self.replay_recording = *recording;
                }
                EmulationEvent::AudioRecord(recording) => {
                    self.audio_recording = *recording;
                }
                EmulationEvent::CpuCorrupted { instr } => {
                    self.corrupted_cpu_instr = Some(*instr);
                    self.ctx.request_repaint();
                }
                EmulationEvent::RunState(mode) => {
                    self.run_state = *mode;
                }
                _ => (),
            },
            NesEvent::Renderer(event) => match event {
                RendererEvent::FrameStats(stats) => {
                    self.frame_stats = *stats;
                    if self.frame_time_history.len() >= Self::MAX_FRAME_TIME_HISTORY {
                        self.frame_time_history.pop_front();
                    }
                    self.frame_time_history.push_back(PlotPoint::new(
                        stats
                            .timestamp
                            .saturating_duration_since(self.start)
                            .as_secs_f64(),
                        stats.frame_time_raw,
                    ));
                }
                // Toggling true is handled in the menu widget
                RendererEvent::ShowMenubar(show) if !*show => {
                    self.menu_height = 0.0;
                }
                RendererEvent::ReplayLoaded => {
                    self.run_state = RunState::Running;
                    self.tx.event(EmulationEvent::RunState(self.run_state));
                }
                RendererEvent::RomUnloaded => {
                    self.run_state = RunState::Running;
                    self.tx.event(EmulationEvent::RunState(self.run_state));
                    self.loaded_rom = None;
                    self.title = Config::WINDOW_TITLE.to_string();
                    self.debugger.drop_cart_breakpoints();
                }
                RendererEvent::RomLoaded(rom) => {
                    self.run_state = RunState::Running;
                    self.tx.event(EmulationEvent::RunState(self.run_state));
                    self.title = format!("{} :: {}", Config::WINDOW_TITLE, rom.name);
                    self.loaded_rom = Some(rom.clone());
                    // `--debug` stops here rather than at the first frame, since there is no
                    // console to stop until a ROM is in it.
                    if std::mem::take(&mut self.stop_for_debug) {
                        self.pause_for_debugger();
                    }
                }
                RendererEvent::Menu(menu) => match menu {
                    Menu::About => self.about_open = !self.about_open,
                    Menu::Debugger => {
                        self.debugger.toggle_open(&self.ctx);
                        if self.debugger.open() {
                            self.pause_for_debugger();
                        }
                    }
                    Menu::Keybinds => self.keybinds.toggle_open(&self.ctx),
                    Menu::PerfStats => {
                        self.perf_stats_open = !self.perf_stats_open;
                        self.tx
                            .event(EmulationEvent::ShowFrameStats(self.perf_stats_open));
                    }
                    Menu::PpuViewer => self.ppu_viewer.toggle_open(&self.ctx),
                    Menu::Preferences => self.preferences.toggle_open(&self.ctx),
                },
                _ => (),
            },
            NesEvent::Debug(DebugEvent::Cpu(snapshot)) => {
                self.debugger.update_snapshot(std::mem::take(snapshot));
                self.ctx.request_repaint_of(self.debugger.id());
            }
            NesEvent::Debug(DebugEvent::AddressSpace(address_space)) => {
                self.debugger
                    .update_address_space(std::mem::take(address_space));
                self.ctx.request_repaint_of(self.debugger.id());
            }
            NesEvent::Debug(DebugEvent::Marks(marks)) => {
                self.debugger.adopt_marks(std::mem::take(marks));
                self.ctx.request_repaint_of(self.debugger.id());
            }
            NesEvent::Debug(DebugEvent::Ppu(ppu)) => {
                self.ppu_viewer.update_ppu(queue, std::mem::take(ppu));
                self.ctx.request_repaint_of(self.ppu_viewer.id());
            }
            NesEvent::Debug(DebugEvent::AccessBreak(hit)) => {
                self.run_state = RunState::ManuallyPaused;
                self.debugger.center_on_pc();
                let access = if hit.access.contains(Access::WRITE) {
                    "wrote"
                } else {
                    "read"
                };
                self.add_message(
                    MessageType::Info,
                    format!(
                        "${:04X} {access} ${:04X} = ${:02X}",
                        hit.pc, hit.addr, hit.value
                    ),
                );
                self.ctx
                    .send_viewport_cmd_to(self.debugger.id(), egui::ViewportCommand::Focus);
            }
            NesEvent::Debug(DebugEvent::Breakpoint(addr)) => {
                // The console stopped itself, so this only mirrors the state the UI keeps -
                // `ManuallyPaused` like opening the Debugger, since `AutoPaused` would resume on
                // the next focus change and run straight past where the player wanted to look.
                self.run_state = RunState::ManuallyPaused;
                self.debugger.center_on_pc();
                self.add_message(MessageType::Info, format!("Breakpoint at ${addr:04X}"));
                self.ctx
                    .send_viewport_cmd_to(self.debugger.id(), egui::ViewportCommand::Focus);
            }
            NesEvent::Debug(DebugEvent::RanTo(run_to, addr)) => {
                // Reported the way a breakpoint is, since the console stopped itself either way.
                // Only the message differs, naming what was waited for.
                self.run_state = RunState::ManuallyPaused;
                self.debugger.center_on_pc();
                let reached = match run_to {
                    RunTo::Address(_) => "Ran to".to_string(),
                    RunTo::Nmi => "NMI at".to_string(),
                    RunTo::Irq => "IRQ at".to_string(),
                    RunTo::Interrupt => "Interrupt at".to_string(),
                };
                self.add_message(MessageType::Info, format!("{reached} ${addr:04X}"));
                self.ctx
                    .send_viewport_cmd_to(self.debugger.id(), egui::ViewportCommand::Focus);
            }
            _ => (),
        }
    }

    /// The debugger's viewport ID.
    pub const fn debugger_viewport_id(&self) -> ViewportId {
        self.debugger.id()
    }

    /// Pause emulation when the debugger opens.
    fn pause_for_debugger(&mut self) {
        if self.loaded_rom.is_some() && !self.run_state.paused() {
            // `ManuallyPaused`. `AutoPaused` resumes when the main window regains focus which
            // usually isn't desired.
            self.run_state = RunState::ManuallyPaused;
            self.tx.event(EmulationEvent::RunState(self.run_state));
        }
    }

    pub fn add_message<S>(&mut self, ty: MessageType, text: S)
    where
        S: Into<String>,
    {
        let text = text.into();
        match ty {
            MessageType::Info => info!("{text}"),
            MessageType::Warn => warn!("{text}"),
            MessageType::Error => error!("{text}"),
        }
        self.messages
            .push((ty, text, Instant::now() + Self::MSG_TIMEOUT));
    }

    pub fn loaded_region(&self) -> Option<NesRegion> {
        self.loaded_rom.as_ref().map(|rom| rom.region)
    }

    pub fn aspect_ratio(&self, cfg: &Config) -> f32 {
        let region = cfg
            .deck
            .region
            .is_auto()
            .then(|| self.loaded_region())
            .flatten()
            .unwrap_or(cfg.deck.region);
        region.aspect_ratio()
    }

    /// Create the UI.
    pub fn ui(&mut self, ui: &mut Ui, cfg: &Config, gamepads: &Gamepads) {
        if !self.initialized {
            self.initialize(ui, cfg);
        }

        // Escape gives a text box back, so the next one reaches the emulator.
        //
        // Every viewport shares one egui `Context`, so a box focused in the Debugger makes every
        // window report its keys consumed - and the key never reaches that box to release it
        // either. Asked here, at the root, since the focus it clears is shared too.
        if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            ui.memory_mut(egui::Memory::stop_text_input);
        }

        if cfg.renderer.show_menubar {
            Panel::top("menubar").show(ui, |ui| self.menubar(ui, cfg));
        }

        let viewport_opts = ViewportOptions {
            enabled: !self.keybinds.wants_input(),
            always_on_top: cfg.renderer.always_on_top,
        };

        CentralPanel::default()
            .frame(Frame::canvas(ui.style()))
            .show(ui, |ui| {
                self.nes_frame(ui, viewport_opts.enabled, cfg, gamepads);
            });

        self.preferences.show(ui, viewport_opts, cfg.clone());
        self.keybinds.show(ui, viewport_opts, cfg.clone(), gamepads);
        self.debugger.show(ui, viewport_opts, cfg.clone());
        self.ppu_viewer.show(ui, viewport_opts);

        self.show_about_window(ui, viewport_opts.enabled);
        self.show_about_homebrew_window(ui, viewport_opts.enabled);

        self.show_performance_window(ui, viewport_opts.enabled, cfg);
        self.show_update_window(ui, viewport_opts.enabled, cfg);

        Self::show_viewport(
            UI_SETTINGS_TITLE,
            ui,
            viewport_opts,
            &self.ui_settings_open,
            |ctx, ui| {
                ScrollArea::both().show(ui, |ui| ctx.settings_ui(ui));
            },
        );

        #[cfg(debug_assertions)]
        {
            Self::show_viewport(
                UI_INSPECTION_TITLE,
                ui,
                viewport_opts,
                &self.ui_inspection_open,
                |ctx, ui| {
                    ScrollArea::both().show(ui, |ui| ctx.inspection_ui(ui));
                },
            );
            Self::show_viewport(
                UI_MEMORY_TITLE,
                ui,
                viewport_opts,
                &self.ui_memory_open,
                |ctx, ui| {
                    ScrollArea::both().show(ui, |ui| ctx.memory_ui(ui));
                },
            );
        }
    }

    fn initialize(&mut self, ui: &mut Ui, cfg: &Config) {
        let theme = if cfg.renderer.dark_theme {
            Self::dark_theme()
        } else {
            Self::light_theme()
        };
        ui.set_visuals(theme);
        {
            let style = ui.style_mut();
            style.spacing.scroll.floating = false;
            style.spacing.scroll.foreground_color = false;
            style.spacing.scroll.bar_width = 8.0;
        }

        const FONT: (&str, &[u8]) = (
            "pixeloid-sans",
            include_bytes!("../../../assets/pixeloid-sans.ttf"),
        );
        const BOLD_FONT: (&str, &[u8]) = (
            "pixeloid-sans-bold",
            include_bytes!("../../../assets/pixeloid-sans-bold.ttf"),
        );
        const MONO_FONT: (&str, &[u8]) = (
            "pixeloid-mono",
            include_bytes!("../../../assets/pixeloid-mono.ttf"),
        );

        egui_extras::install_image_loaders(ui);

        let mut fonts = FontDefinitions::default();
        for (name, data) in [FONT, BOLD_FONT, MONO_FONT] {
            let font_data = FontData::from_static(data);
            fonts.font_data.insert(name.to_string(), font_data.into());
        }

        match fonts.families.get_mut(&FontFamily::Proportional) {
            Some(font) => font.insert(0, FONT.0.to_string()),
            None => tracing::warn!("failed to set proportional font"),
        }
        match fonts.families.get_mut(&FontFamily::Monospace) {
            Some(font) => font.insert(0, MONO_FONT.0.to_string()),
            None => tracing::warn!("failed to set monospace font"),
        }
        ui.set_fonts(fonts);

        if cfg.renderer.open_debugger {
            self.debugger.set_open(true, ui.ctx());
        }

        // Check for update on start
        if self.version.requires_updates() {
            let notify_latest = false;
            self.version.check_for_updates(&self.tx, notify_latest);
        }

        self.initialized = true;
    }

    fn show_about_window(&mut self, ctx: &Context, enabled: bool) {
        let mut about_open = self.about_open;
        egui::Window::new("ℹ About TetaNES")
            .open(&mut about_open)
            .show(ctx, |ui| self.about(ui, enabled));
        self.about_open = about_open;
    }

    fn show_about_homebrew_window(&mut self, ctx: &Context, enabled: bool) {
        let Some(rom) = self.about_homebrew_rom_open else {
            return;
        };

        let mut about_homebrew_open = true;
        egui::Window::new(format!("ℹ About {}", rom.name))
            .open(&mut about_homebrew_open)
            .show(ctx, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.strong("Author(s):");
                        ui.label(rom.authors);
                        ui.add_space(12.0);

                        ui.strong("Description:");
                        ui.label(rom.description);
                        ui.add_space(12.0);

                        ui.strong("Source:");
                        ui.hyperlink(rom.source);
                    });
                });
            });
        if !about_homebrew_open {
            self.about_homebrew_rom_open = None;
        }
    }

    pub(super) fn show_viewport_info_window(
        &mut self,
        ctx: &Context,
        id: egui::ViewportId,
        info: &egui::ViewportInfo,
    ) {
        egui::Window::new(format!("ℹ Viewport Info ({id:?})"))
            .open(&mut self.viewport_info_open)
            .show(ctx, |ui| info.ui(ui));
    }

    fn show_performance_window(&mut self, ctx: &Context, enabled: bool, cfg: &Config) {
        const TITLE: &str = "🛠 Performance Stats";

        let mut perf_stats_open = self.perf_stats_open;
        // A title bar truncates to the width it is given rather than widening the window, and the
        // grid alone is narrower than this title. Measuring the title tracks the UI scale.
        let style = ctx.global_style();
        let title_width = ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(
                    TITLE.to_string(),
                    egui::TextStyle::Heading.resolve(&style),
                    Color32::PLACEHOLDER,
                )
                .size()
                .x
        });
        let spacing = &style.spacing;
        // The collapse arrow and the close button flank the title, and the window frame insets it.
        let title_bar_width =
            title_width + 2.0 * (spacing.interact_size.x + spacing.item_spacing.x);
        let mut window = egui::Window::new(TITLE)
            .open(&mut perf_stats_open)
            .min_width(title_bar_width);
        // A window only ever grows to fit its contents, so dropping the plot would leave it stuck
        // at the plot's width. Pinch it shut for the one frame the toggle changes on and it
        // re-expands to whatever it now holds.
        if self.perf_stats_plot_shown != cfg.renderer.perf_stats_plot {
            self.perf_stats_plot_shown = cfg.renderer.perf_stats_plot;
            window = window.max_width(0.0).resizable(false);
            ctx.request_repaint();
        }
        window.show(ctx, |ui| {
            ui.add_enabled_ui(enabled, |ui| self.performance_stats(ui, cfg));
        });
        self.perf_stats_open = perf_stats_open;
    }

    pub(super) fn close_viewport(&self, viewport_id: ViewportId) {
        match viewport_id {
            id if id == self.debugger.id => self.debugger.set_open(false, &self.ctx),
            id if id == self.keybinds.id => self.keybinds.set_open(false, &self.ctx),
            id if id == self.ppu_viewer.id => self.ppu_viewer.set_open(false, &self.ctx),
            id if id == self.preferences.id => self.preferences.set_open(false, &self.ctx),
            id if id == self.ui_settings_id => {
                self.ui_settings_open.store(false, Ordering::Release);
                self.ctx
                    .send_viewport_cmd_to(self.ui_settings_id, egui::ViewportCommand::Close);
            }
            #[cfg(debug_assertions)]
            id if id == self.ui_inspection_id => {
                self.ui_inspection_open.store(false, Ordering::Release);
                self.ctx
                    .send_viewport_cmd_to(self.ui_inspection_id, egui::ViewportCommand::Close);
            }
            #[cfg(debug_assertions)]
            id if id == self.ui_memory_id => {
                self.ui_memory_open.store(false, Ordering::Release);
                self.ctx
                    .send_viewport_cmd_to(self.ui_memory_id, egui::ViewportCommand::Close);
            }
            _ => (),
        }
    }

    fn show_viewport(
        title: impl Into<String>,
        ui: &mut Ui,
        opts: ViewportOptions,
        open: &Arc<AtomicBool>,
        add_contents: impl Fn(&Context, &mut Ui) + Send + Sync + 'static,
    ) {
        if !open.load(Ordering::Acquire) {
            return;
        }

        let title = title.into();
        let viewport_id = egui::ViewportId::from_hash_of(&title);
        let mut viewport_builder = egui::ViewportBuilder::default().with_title(&title);
        if opts.always_on_top {
            viewport_builder = viewport_builder.with_always_on_top();
        }

        let open = Arc::clone(open);
        let ctx = ui.ctx().clone();
        ui.show_viewport_deferred(viewport_id, viewport_builder, move |ui, class| {
            if class == ViewportClass::EmbeddedWindow {
                let mut window_open = open.load(Ordering::Acquire);
                egui::Window::new(&title)
                    .open(&mut window_open)
                    .vscroll(true)
                    .show(ui, |ui| {
                        ui.add_enabled_ui(opts.enabled, |ui| add_contents(&ctx, ui));
                    });
                open.store(window_open, Ordering::Release);
            } else {
                CentralPanel::default().show(ui, |ui| {
                    ui.add_enabled_ui(opts.enabled, |ui| add_contents(&ctx, ui));
                });
                if ui.input(|i| i.viewport().close_requested()) {
                    open.store(false, Ordering::Release);
                }
            }
        });
    }

    fn show_update_window(&mut self, ctx: &Context, enabled: bool, cfg: &Config) {
        let mut update_window_open = self.update_window_open && cfg.renderer.show_updates;
        let mut close_window = false;
        egui::Window::new("🌐 Update Available")
            .open(&mut update_window_open)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    ui.label(format!(
                        "An update is available for TetaNES! (v{})",
                        self.version.latest(),
                    ));
                    ui.hyperlink("https://github.com/lukexor/tetanes/releases");

                    ui.add_space(15.0);

                    // TODO: Add auto-update for each platform
                    if self.enable_auto_update {
                        ui.label("Would you like to install it and restart?");
                        ui.add_space(15.0);

                        ui.checkbox(&mut self.dont_show_updates, "Don't show this again");
                        ui.add_space(15.0);

                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            let res = ui.button("Skip").on_hover_text(format!(
                                "Keep the current version of TetaNES (v{}).",
                                self.version.current()
                            ));
                            if res.clicked() {
                                close_window = true;
                            }

                            let res = ui.button("Continue").on_hover_text(format!(
                                "Install the latest version (v{}) restart TetaNES.",
                                self.version.current()
                            ));
                            if res.clicked()
                                && let Err(err) = self.version.install_update_and_restart()
                            {
                                self.add_message(
                                    MessageType::Error,
                                    format!("Failed to install update: {err}"),
                                );
                                close_window = true;
                            }
                        });
                    } else {
                        ui.label("Click the above link to download the update for your system.");
                        ui.add_space(15.0);

                        ui.checkbox(&mut self.dont_show_updates, "Don't show this again");
                        ui.add_space(15.0);

                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            if ui.button("  OK  ").clicked() {
                                close_window = true;
                            }
                        });
                    }
                });
            });
        if close_window
            || update_window_open != self.update_window_open && cfg.renderer.show_updates
        {
            self.update_window_open = false;
            if self.dont_show_updates == cfg.renderer.show_updates {
                self.tx
                    .event(ConfigEvent::ShowUpdates(!self.dont_show_updates));
                self.dont_show_updates = false;
            }
        }
    }

    fn menubar(&mut self, ui: &mut Ui, cfg: &Config) {
        ui.add_enabled_ui(!self.keybinds.wants_input(), |ui| {
            let inner_res = egui::MenuBar::new().ui(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    Self::toggle_dark_mode_button(&self.tx, ui);
                    ui.separator();

                    ui.menu_button("📁 File", |ui| self.file_menu(ui, cfg));
                    ui.menu_button("🔨 Controls", |ui| self.controls_menu(ui, cfg));
                    ui.menu_button("🔧 Config", |ui| self.config_menu(ui, cfg));
                    // icon: screen
                    ui.menu_button("🖵 Window", |ui| self.window_menu(ui, cfg));
                    ui.menu_button("🕷 Debug", |ui| self.debug_menu(ui, cfg));
                    ui.menu_button("❓ Help", |ui| self.help_menu(ui));

                    if cfg!(debug_assertions) {
                        ui.separator();
                        ui.label(
                            RichText::new("⚠ Debug build ⚠")
                                .small()
                                .color(ui.visuals().warn_fg_color),
                        )
                        .on_hover_text("TetaNES was compiled with debug assertions enabled.");
                    }
                });
            });
            let spacing = ui.style().spacing.item_spacing;
            let border = 1.0;
            let height = inner_res.response.rect.height() + spacing.y + border;
            if height != self.menu_height {
                self.menu_height = height;
                self.tx.event(RendererEvent::ResizeTexture);
            }
        });
    }

    pub fn toggle_dark_mode_button(tx: &NesEventProxy, ui: &mut Ui) {
        if ui.style().visuals.dark_mode {
            let button = Button::new("☀").frame(false);
            let res = ui.add(button).on_hover_text("Switch to light mode");
            if res.clicked() {
                ui.ctx().set_visuals(Self::light_theme());
                tx.event(ConfigEvent::DarkTheme(false));
            }
        } else {
            let button = Button::new("🌙").frame(false);
            let res = ui.add(button).on_hover_text("Switch to dark mode");
            if res.clicked() {
                ui.ctx().set_visuals(Self::dark_theme());
                tx.event(ConfigEvent::DarkTheme(true));
            }
        }
    }

    fn file_menu(&mut self, ui: &mut Ui, cfg: &Config) {
        let button = Button::new("📂 Load ROM...").shortcut_text(cfg.shortcut(UiAction::LoadRom));
        if ui.add(button).clicked() {
            if self.loaded_rom.is_some() {
                self.run_state = RunState::AutoPaused;
                self.tx.event(EmulationEvent::RunState(self.run_state));
            }
            self.tx.event(UiEvent::LoadRomDialog);
        }

        ui.menu_button("🍺 Homebrew ROM...", |ui| self.homebrew_rom_menu(ui));

        let tx = &self.tx;

        ui.add_enabled_ui(self.loaded_rom.is_some(), |ui| {
            let button =
                Button::new("⏹ Unload ROM...").shortcut_text(cfg.shortcut(UiAction::UnloadRom));
            let res = ui.add(button).on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::UnloadRom);
            }

            let button =
                Button::new("🎞 Load Replay").shortcut_text(cfg.shortcut(UiAction::LoadReplay));
            let res = ui
                .add(button)
                .on_hover_text("Load a replay file for the currently loaded ROM.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                self.run_state = RunState::AutoPaused;
                tx.event(EmulationEvent::RunState(self.run_state));
                tx.event(UiEvent::LoadReplayDialog);
            }
        });

        if feature!(Filesystem) {
            ui.menu_button("🗄 Recently Played...", |ui| {
                // Sizing pass here since the width of the submenu can change as recent ROMS are
                // added or cleared.
                ui.scope_builder(UiBuilder::new().sizing_pass(), |ui| {
                    if cfg.renderer.recent_roms.is_empty() {
                        ui.label("No recent ROMs");
                    } else {
                        for rom in &cfg.renderer.recent_roms {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            if ui.button(rom.name()).clicked() {
                                match rom {
                                    RecentRom::Homebrew { name } => {
                                        match HOMEBREW_ROMS.iter().find(|rom| rom.name == name) {
                                            Some(rom) => {
                                                tx.event(EmulationEvent::LoadRom((
                                                    rom.name.to_string(),
                                                    rom.data(),
                                                )));
                                            }
                                            None => {
                                                tx.event(UiEvent::Message((
                                                    MessageType::Error,
                                                    "Failed to load rom".into(),
                                                )));
                                            }
                                        }
                                    }
                                    RecentRom::Path(path) => {
                                        tx.event(EmulationEvent::LoadRomPath(path.to_path_buf()))
                                    }
                                }
                            }
                        }
                    }
                });
            });

            ui.separator();
        }

        if feature!(Storage) {
            ui.add_enabled_ui(self.loaded_rom.is_some(), |ui| {
                let button =
                    Button::new("💾 Save State").shortcut_text(cfg.shortcut(DeckAction::SaveState));
                let res = ui
                    .add(button)
                    .on_hover_text("Save the current state to the selected save slot.")
                    .on_disabled_hover_text(Self::NO_ROM_LOADED);
                if res.clicked() {
                    tx.event(EmulationEvent::SaveState(cfg.emulation.save_slot));
                };

                let button =
                    Button::new("⎗ Load State").shortcut_text(cfg.shortcut(DeckAction::LoadState));
                let res = ui
                    .add(button)
                    .on_hover_text("Load a previous state from the selected save slot.")
                    .on_disabled_hover_text(Self::NO_ROM_LOADED);
                if res.clicked() {
                    tx.event(EmulationEvent::LoadState(cfg.emulation.save_slot));
                }
            });

            // icon: # in a square
            ui.menu_button("󾠬 Save Slot...", |ui| {
                Preferences::save_slot_radio(
                    tx,
                    ui,
                    cfg.emulation.save_slot,
                    cfg,
                    ShowShortcut::Yes,
                );
            });
        }

        if feature!(OsViewports) {
            ui.separator();

            let button = Button::new("⎆ Quit").shortcut_text(cfg.shortcut(UiAction::Quit));
            if ui.add(button).clicked() {
                tx.event(UiEvent::Terminate);
            };
        }
    }

    fn homebrew_rom_menu(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().show(ui, |ui| {
            for rom in HOMEBREW_ROMS {
                ui.horizontal(|ui| {
                    if ui.button(rom.name).clicked() {
                        self.tx
                            .event(EmulationEvent::LoadRom((rom.name.to_string(), rom.data())));
                    }
                    let res = ui.button("ℹ").on_hover_ui(|ui| {
                        ui.set_max_width(400.0);
                        Self::about_homebrew(ui, rom);
                    });
                    if res.clicked() {
                        self.about_homebrew_rom_open = Some(rom);
                    }
                });
            }
        });
    }

    fn controls_menu(&mut self, ui: &mut Ui, cfg: &Config) {
        let tx = &self.tx;

        ui.add_enabled_ui(self.loaded_rom.is_some(), |ui| {
            let button = Button::new(if self.run_state.paused() {
                "▶ Resume"
            } else {
                "⏸ Pause"
            })
            .shortcut_text(cfg.shortcut(UiAction::TogglePause));
            let res = ui.add(button).on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                self.run_state = match self.run_state {
                    RunState::Running => RunState::ManuallyPaused,
                    RunState::ManuallyPaused | RunState::AutoPaused => RunState::Running,
                };
                tx.event(EmulationEvent::RunState(self.run_state));
            };
        });

        let button = Button::new(if cfg.audio.enabled {
            "🔇 Mute"
        } else {
            "🔊 Unmute"
        })
        .shortcut_text(cfg.shortcut(Setting::ToggleAudio));
        if ui.add(button).clicked() {
            tx.event(ConfigEvent::AudioEnabled(!cfg.audio.enabled));
        };

        ui.separator();

        ui.add_enabled_ui(self.loaded_rom.is_some(), |ui| {
            ui.add_enabled_ui(cfg.emulation.rewind, |ui| {
                // `VisualRewind`'s key, because tapping it is what rewinds instantly;
                // `InstantRewind` is unbound by default and would leave this label blank.
                let button = Button::new("⟲ Instant Rewind")
                    .shortcut_text(cfg.shortcut(Feature::VisualRewind));
                let disabled_hover_text = if self.loaded_rom.is_none() {
                    Self::NO_ROM_LOADED
                } else {
                    "Rewind can be enabled under the `Config` menu."
                };
                let res = ui
                    .add(button)
                    .on_hover_text("Instantly rewind state to a previous point.")
                    .on_disabled_hover_text(disabled_hover_text);
                if res.clicked() {
                    tx.event(EmulationEvent::InstantRewind);
                };
            });

            let button = Button::new("🔃 Reset")
                .shortcut_text(cfg.shortcut(DeckAction::Reset(ResetKind::Soft)));
            let res = ui
                .add(button)
                .on_hover_text("Emulate a soft reset of the NES.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::Reset(ResetKind::Soft));
            };

            let button = Button::new("🔌 Power Cycle")
                .shortcut_text(cfg.shortcut(DeckAction::Reset(ResetKind::Hard)));
            let res = ui
                .add(button)
                .on_hover_text("Emulate a power cycle of the NES.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::Reset(ResetKind::Hard));
            };
        });

        if feature!(Filesystem) {
            ui.separator();

            ui.add_enabled_ui(self.loaded_rom.is_some(), |ui| {
                let button = Button::new("🖼 Screenshot")
                    .shortcut_text(cfg.shortcut(Feature::TakeScreenshot));
                let res = ui.add(button).on_disabled_hover_text(Self::NO_ROM_LOADED);
                if res.clicked() {
                    tx.event(EmulationEvent::Screenshot);
                };

                let button_txt = if self.replay_recording {
                    "⏹ Stop Replay Recording"
                } else {
                    "🎞 Record Replay"
                };
                let button = Button::new(button_txt)
                    .shortcut_text(cfg.shortcut(Feature::ToggleReplayRecording));
                let res = ui
                    .add(button)
                    .on_hover_text("Record or stop recording a game replay file.")
                    .on_disabled_hover_text(Self::NO_ROM_LOADED);
                if res.clicked() {
                    tx.event(EmulationEvent::ReplayRecord(!self.replay_recording));
                };

                let button_txt = if self.audio_recording {
                    "⏹ Stop Audio Recording"
                } else {
                    "🎤 Record Audio"
                };
                let button = Button::new(button_txt)
                    .shortcut_text(cfg.shortcut(Feature::ToggleAudioRecording));
                let res = ui
                    .add(button)
                    .on_hover_text("Record or stop recording a audio file.")
                    .on_disabled_hover_text(Self::NO_ROM_LOADED);
                if res.clicked() {
                    tx.event(EmulationEvent::AudioRecord(!self.audio_recording));
                };
            });
        }
    }

    fn config_menu(&mut self, ui: &mut Ui, cfg: &Config) {
        let tx = &self.tx;

        Preferences::zapper_checkbox(
            tx,
            ui,
            cfg.deck.ports,
            cfg.shortcut(DeckAction::ToggleZapperConnected),
        );
        Preferences::rewind_checkbox(
            tx,
            ui,
            cfg.emulation.rewind,
            cfg.shortcut(Setting::ToggleRewinding),
        );
        Preferences::overscan_checkbox(
            tx,
            ui,
            cfg.renderer.hide_overscan,
            cfg.shortcut(Setting::ToggleOverscan),
        );

        ui.separator();

        ui.menu_button("🕒 Emulation Speed...", |ui| {
            let speed = cfg.emulation.speed;
            let button =
                Button::new("Increment").shortcut_text(cfg.shortcut(Setting::IncrementSpeed));
            if ui.add(button).clicked() {
                let new_speed = cfg.next_increment_speed();
                if speed != new_speed {
                    tx.event(ConfigEvent::Speed(new_speed));
                }
            }

            let button =
                Button::new("Decrement").shortcut_text(cfg.shortcut(Setting::DecrementSpeed));
            if ui.add(button).clicked() {
                let new_speed = cfg.next_decrement_speed();
                if speed != new_speed {
                    tx.event(ConfigEvent::Speed(new_speed));
                }
            }
            Preferences::speed_slider(tx, ui, cfg.emulation.speed);
        });
        ui.menu_button("🏃 Run Ahead...", |ui| {
            Preferences::run_ahead_slider(tx, ui, cfg.emulation.run_ahead);
        });

        ui.separator();

        ui.menu_button("🌉 Video Filter...", |ui| {
            Preferences::video_filter_radio(tx, ui, cfg.deck.filter, cfg, ShowShortcut::Yes);
        });
        ui.menu_button("🕶 Shader...", |ui| {
            Preferences::shader_radio(tx, ui, cfg.renderer.shader, cfg, ShowShortcut::Yes);
        });
        ui.menu_button("🌎 Nes Region...", |ui| {
            Preferences::nes_region_radio(tx, ui, cfg.deck.region);
        });
        ui.menu_button("🎮 Four Player...", |ui| {
            Preferences::four_player_radio(tx, ui, cfg.deck.four_player);
        });
        ui.menu_button("🔌 Port 2...", |ui| {
            Preferences::port_radio(tx, ui, cfg.deck.ports, 1);
        });
        ui.menu_button("🔌 Expansion Port...", |ui| {
            Preferences::expansion_radio(tx, ui, cfg.deck.expansion);
        });
        // Menus close on any click by default, which dismisses this one the moment the
        // text field is clicked into, so it only closes on a click outside of it. Every
        // other submenu is made of one-shot items where closing on click is what's wanted.
        SubMenuButton::new("📓 Game Genie Codes...")
            .config(MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside))
            .ui(ui, |ui| {
                self.preferences.show_genie_codes_entry(ui, cfg);

                ui.separator();

                Preferences::genie_codes_list(tx, ui, cfg, true);
            });

        ui.separator();

        let mut preferences_open = self.preferences.open();
        // icon: gear
        let toggle = ToggleValue::new(&mut preferences_open, "🔧 Preferences")
            .shortcut_text(cfg.shortcut(Menu::Preferences));
        if ui.add(toggle).clicked() {
            self.preferences.set_open(preferences_open, &self.ctx);
        }

        let mut keybinds_open = self.keybinds.open();
        // icon: keyboard
        let toggle = ToggleValue::new(&mut keybinds_open, "🖮 Keybinds")
            .shortcut_text(cfg.shortcut(Menu::Keybinds));
        if ui.add(toggle).clicked() {
            self.keybinds.set_open(keybinds_open, &self.ctx);
        };
    }

    fn window_menu(&mut self, ui: &mut Ui, cfg: &Config) {
        use Setting::*;

        let tx = &self.tx;
        let RendererConfig {
            scale,
            fullscreen,
            always_on_top,
            show_menubar,
            show_messages,
            ..
        } = cfg.renderer;

        ui.menu_button("📏 Window Scale...", |ui| {
            let button = Button::new("Increment").shortcut_text(cfg.shortcut(IncrementScale));
            if ui.add(button).clicked() {
                let new_scale = cfg.next_increment_scale();
                if scale != new_scale {
                    tx.event(ConfigEvent::Scale(scale));
                }
            }

            let button = Button::new("Decrement").shortcut_text(cfg.shortcut(DecrementScale));
            if ui.add(button).clicked() {
                let new_scale = cfg.next_decrement_scale();
                if scale != new_scale {
                    tx.event(ConfigEvent::Scale(scale));
                }
            }

            Preferences::window_scale_radio(tx, ui, cfg.renderer.scale);
        });
        egui::gui_zoom::zoom_menu_buttons(ui);

        ui.separator();

        Preferences::fullscreen_checkbox(tx, ui, fullscreen, cfg.shortcut(ToggleFullscreen));
        Preferences::embed_viewports_checkbox(tx, ui, cfg, cfg.shortcut(ToggleEmbedViewports));
        Preferences::always_on_top_checkbox(tx, ui, always_on_top, cfg.shortcut(ToggleAlwaysOnTop));

        ui.separator();

        Preferences::menubar_checkbox(tx, ui, show_menubar, cfg.shortcut(ToggleMenubar));
        Preferences::messages_checkbox(tx, ui, show_messages, cfg.shortcut(ToggleMessages));
        if feature!(ScreenReader) {
            Preferences::screen_reader_checkbox(ui, cfg.shortcut(ToggleScreenReader));
        }
    }

    fn debug_menu(&mut self, ui: &mut Ui, cfg: &Config) {
        let tx = self.tx.clone();

        let mut perf_stats_open = self.perf_stats_open;
        let toggle = ToggleValue::new(&mut perf_stats_open, "🛠 Performance Stats")
            .shortcut_text(cfg.shortcut(Menu::PerfStats));
        let res = ui
            .add(toggle)
            .on_hover_text("Enable a performance statistics overlay");
        if res.clicked() {
            self.perf_stats_open = perf_stats_open;
            tx.event(EmulationEvent::ShowFrameStats(self.perf_stats_open));
        }

        let mut gui_settings_open = self.ui_settings_open.load(Ordering::Acquire);
        let toggle = ToggleValue::new(&mut gui_settings_open, UI_SETTINGS_TITLE);
        let res = ui.add(toggle).on_hover_text("Toggle the UI style window");
        if res.clicked() {
            self.ui_settings_open
                .store(gui_settings_open, Ordering::Release);
        }

        #[cfg(debug_assertions)]
        {
            let mut gui_inspection_open = self.ui_inspection_open.load(Ordering::Acquire);
            let toggle = ToggleValue::new(&mut gui_inspection_open, "🔍 UI Inspection");
            let res = ui
                .add(toggle)
                .on_hover_text("Toggle the UI inspection window");
            if res.clicked() {
                self.ui_inspection_open
                    .store(gui_inspection_open, Ordering::Release);
            }

            let mut gui_memory_open = self.ui_memory_open.load(Ordering::Acquire);
            let toggle = ToggleValue::new(&mut gui_memory_open, "📝 UI Memory");
            let res = ui.add(toggle).on_hover_text("Toggle the UI memory window");
            if res.clicked() {
                self.ui_memory_open
                    .store(gui_memory_open, Ordering::Release);
            }

            ui.toggle_value(&mut self.viewport_info_open, "ℹ Viewport Info");

            #[cfg(target_arch = "wasm32")]
            if ui.button("❗Test panic!").clicked() {
                panic!("panic test");
            }
        }

        ui.separator();

        let debugger_shortcut = cfg.shortcut(Debug::Toggle(DebugKind::Cpu));
        let mut debugger_open = self.debugger.open();
        let toggle =
            ToggleValue::new(&mut debugger_open, "🐛 Debugger").shortcut_text(debugger_shortcut);
        let res = ui.add(toggle).on_hover_text("Toggle the Debugger.");
        if res.clicked() {
            self.debugger.set_open(debugger_open, &self.ctx);
            if debugger_open {
                self.pause_for_debugger();
            }
        }

        let ppu_viewer_shortcut = cfg.shortcut(Debug::Toggle(DebugKind::Ppu));
        let mut open = self.ppu_viewer.open();
        let toggle =
            ToggleValue::new(&mut open, "🌇 PPU Viewer").shortcut_text(ppu_viewer_shortcut);
        let res = ui.add(toggle).on_hover_text("Toggle the PPU Viewer.");
        if res.clicked() {
            self.ppu_viewer.set_open(open, &self.ctx);
        }

        ui.add_enabled_ui(false, |ui| {
            let apu_mixer_shortcut = cfg.shortcut(Debug::Toggle(DebugKind::Apu));
            let toggle = ToggleValue::new(&mut self.apu_mixer_open, "🎼 APU Mixer")
                .shortcut_text(apu_mixer_shortcut);
            ui.add(toggle)
                .on_hover_text("Toggle the APU Mixer.")
                .on_disabled_hover_text("Not yet implemented.");
        });

        ui.separator();

        ui.add_enabled_ui(self.loaded_rom.is_some(), |ui| {
            let button =
                Button::new("➡ Step").shortcut_text(cfg.shortcut(Debug::Step(DebugStep::Into)));
            let res = ui
                .add(button)
                .on_hover_text("Step a single CPU instruction.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::DebugStep(DebugStep::Into));
            }

            let button =
                Button::new("⬆ Step Out").shortcut_text(cfg.shortcut(Debug::Step(DebugStep::Out)));
            let res = ui
                .add(button)
                .on_hover_text("Step out of the current CPU function.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::DebugStep(DebugStep::Out));
            }

            let button = Button::new("⮫ Step Over")
                .shortcut_text(cfg.shortcut(Debug::Step(DebugStep::Over)));
            let res = ui
                .add(button)
                .on_hover_text("Step over the next CPU instruction.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::DebugStep(DebugStep::Over));
            }

            let button = Button::new("➖ Step Scanline")
                .shortcut_text(cfg.shortcut(Debug::Step(DebugStep::Scanline)));
            let res = ui
                .add(button)
                .on_hover_text("Step an entire PPU scanline.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::DebugStep(DebugStep::Scanline));
            }

            let button = Button::new("🖼 Step Frame")
                .shortcut_text(cfg.shortcut(Debug::Step(DebugStep::Frame)));
            let res = ui
                .add(button)
                .on_hover_text("Step an entire PPU Frame.")
                .on_disabled_hover_text(Self::NO_ROM_LOADED);
            if res.clicked() {
                tx.event(EmulationEvent::DebugStep(DebugStep::Frame));
            }
        });
    }

    fn nes_frame(&mut self, ui: &mut Ui, enabled: bool, cfg: &Config, gamepads: &Gamepads) {
        ui.add_enabled_ui(enabled, |ui| {
            let tx = &self.tx;

            let panel = CentralPanel::default().show(ui, |ui| {
                if self.loaded_rom.is_some() {
                    let layout = Layout {
                        main_dir: Direction::TopDown,
                        main_align: Align::Center,
                        cross_align: Align::Center,
                        ..Default::default()
                    };
                    ui.with_layout(layout, |ui| {
                        let image = Image::from_texture(self.nes_texture.sized())
                            .shrink_to_fit()
                            .sense(Sense::click());

                        let zapper = cfg.deck.ports.contains(&PortDevice::Zapper);
                        let hover_cursor = if zapper {
                            CursorIcon::Crosshair
                        } else {
                            CursorIcon::Default
                        };

                        let res = ui.add(image).on_hover_cursor(hover_cursor);
                        self.nes_frame = res.rect;

                        if zapper {
                            if res.clicked() {
                                tx.event(EmulationEvent::ZapperTrigger);
                            }
                            if cfg
                                .action_input(DeckAction::ZapperAimOffscreen)
                                .is_some_and(|input| input_down(ui, gamepads, cfg, input))
                            {
                                let pos = (ppu::size::WIDTH + 10, ppu::size::HEIGHT + 10);
                                tx.event(EmulationEvent::ZapperAim(pos));
                            } else if let Some(Pos2 { x, y }) = res
                                .hover_pos()
                                .and_then(|Pos2 { x, y }| cursor_to_zapper(x, y, res.rect))
                            {
                                let pos = (x.round() as u16, y.round() as u16);
                                tx.event(EmulationEvent::ZapperAim(pos));
                            }
                        }
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.horizontal_centered(|ui| {
                            let image = Image::from_texture(self.logo_texture.sized())
                                .shrink_to_fit()
                                .tint(Color32::GRAY);
                            ui.add(image);
                        });
                    });
                }
            });

            // The panel above fills `ui`, so anything laid out after it in `ui` lands below the
            // window and is clipped. The status overlays float in an `Area` over the panel instead.
            let panel_rect = panel.response.rect;
            Area::new(ui.scope_id().with("nes_frame_overlay"))
                .order(Order::Middle)
                .fixed_pos(panel_rect.min)
                .constrain_to(panel_rect)
                .show(ui.ctx(), |ui| {
                    ui.set_max_width(panel_rect.width());
                    ui.add_enabled_ui(enabled, |ui| self.status_overlay(ui, cfg));
                });
        });
    }

    /// Draws the recording labels, CPU error recovery, error bar, messages and pause icon over
    /// the top of the game.
    fn status_overlay(&mut self, ui: &mut Ui, cfg: &Config) {
        let mut recording_labels = Vec::new();
        if self.replay_recording {
            recording_labels.push("Replay");
        }
        if self.audio_recording {
            recording_labels.push("Audio");
        }
        if !recording_labels.is_empty() {
            Frame::side_top_panel(ui.style()).show(ui, |ui| {
                ui.with_layout(
                    Layout::top_down_justified(Align::LEFT).with_main_wrap(true),
                    |ui| {
                        ui.label(
                            RichText::new(format!("Recording {}...", recording_labels.join(" & ")))
                                .italics(),
                        )
                    },
                );
            });
        }

        if cfg.renderer.show_messages {
            if let Some(instr) = self.corrupted_cpu_instr {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.with_layout(
                        Layout::top_down_justified(Align::LEFT).with_main_wrap(true),
                        |ui| {
                            ui.colored_label(
                                Color32::RED,
                                format!(
                                    "Invalid CPU opcode: ${:02X} {:?} #{:?} encountered. Title: {}",
                                    instr.opcode,
                                    instr.instr,
                                    instr.addr_mode,
                                    self.loaded_rom
                                        .as_ref()
                                        .map(|rom| rom.name.as_str())
                                        .unwrap_or_default()
                                ),
                            );

                            ui.vertical(|ui| {
                                ui.label("Recovery options:");
                                ui.horizontal(|ui| {
                                    if ui.button("Reset").clicked() {
                                        self.tx.event(EmulationEvent::Reset(ResetKind::Soft));
                                        self.corrupted_cpu_instr = None;
                                    }
                                    if ui.button("Power Cycle").clicked() {
                                        self.tx.event(EmulationEvent::Reset(ResetKind::Hard));
                                        self.corrupted_cpu_instr = None;
                                    }
                                });
                                ui.horizontal(|ui| {
                                    if ui.button("Clear Save States").clicked() {
                                        preferences::State::clear_save_states(&self.tx);
                                    }
                                    if ui.button("Load ROM").clicked() {
                                        self.tx.event(UiEvent::LoadRomDialog);
                                    }
                                });
                            });
                        },
                    );
                });
            }

            if self.error.is_some() {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.with_layout(
                        Layout::top_down_justified(Align::LEFT).with_main_wrap(true),
                        |ui| {
                            self.error_bar(ui);
                        },
                    );
                });
            }

            if !self.messages.is_empty() {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.with_layout(
                        Layout::top_down_justified(Align::LEFT).with_main_wrap(true),
                        |ui| {
                            self.message_bar(ui);
                        },
                    );
                });
            }

            if self.run_state.paused() {
                Frame::new().inner_margin(5.0).show(ui, |ui| {
                    ui.heading(RichText::new("⏸").color(Color32::LIGHT_GRAY).size(40.0));
                });
            }
        }
    }

    fn performance_stats(&mut self, ui: &mut Ui, cfg: &Config) {
        ui.horizontal(|ui| {
            let mut plot = cfg.renderer.perf_stats_plot;
            if ui.toggle_value(&mut plot, "📊 Plot").changed() {
                self.tx.event(ConfigEvent::PerfStatsPlot(plot));
            }

            if plot {
                ui.label("History:");
                let mut history = cfg.renderer.perf_stats_history;
                let drag = DragValue::new(&mut history)
                    .range(60..=Self::MAX_FRAME_TIME_HISTORY)
                    .speed(10);
                if ui.add(drag).changed() {
                    self.tx.event(ConfigEvent::PerfStatsHistory(history));
                }

                if ui.button("🔄 Clear").clicked() {
                    self.tx.event(EmulationEvent::ResetFrameStats);
                    self.frame_time_history.clear();
                }
            }
        });

        ui.separator();

        ui.horizontal(|ui| {
            self.performance_stats_grid(ui, cfg);
            if cfg.renderer.perf_stats_plot {
                ui.separator();
                self.performance_plot(ui, cfg);
            }
        });
    }

    /// The frame rate the emulator is pacing to, and the frame time that implies.
    ///
    /// This is the same [`FrameRate`] the emulation thread paces to, so NTSC is 60.0 rather than
    /// the hardware's 60.0988 and the thresholds match what a frame is actually given.
    fn frame_rate_target(cfg: &Config) -> (f32, f32) {
        let fps = f32::from(FrameRate::from(cfg.deck.region)) * cfg.emulation.speed;
        (fps, to_display_precision(1000.0 / fps))
    }

    fn performance_stats_grid(&mut self, ui: &mut Ui, cfg: &Config) {
        let grid = Grid::new("perf_stats").num_columns(2).spacing([40.0, 6.0]);
        grid.show(ui, |ui| {
            ui.ctx().request_repaint_after(Duration::from_secs(1));

            self.sys.update();

            let good_color = if ui.style().visuals.dark_mode {
                hex_color!("#b8cc52")
            } else {
                hex_color!("#86b300")
            };
            let warn_color = ui.style().visuals.warn_fg_color;
            let bad_color = ui.style().visuals.error_fg_color;
            let (target_fps, target_frame_time) = Self::frame_rate_target(cfg);
            // Both closures compare the value as it is displayed. Comparing the raw f32 makes a
            // steady 60.00 fps flicker green/yellow as it crosses 59.9999.
            let fps_color = |fps| match to_display_precision(fps) {
                fps if fps < target_fps / 2.0 => bad_color,
                fps if fps < target_fps => warn_color,
                _ => good_color,
            };
            let frame_time_color = |time| match to_display_precision(time) {
                time if time <= target_frame_time => good_color,
                time if time <= target_frame_time * 2.0 => warn_color,
                _ => bad_color,
            };

            let fps = self.frame_stats.fps;
            ui.strong("FPS:");
            if fps.is_finite() {
                ui.colored_label(fps_color(fps), format!("{fps:.2}"));
            } else {
                ui.label("N/A");
            }
            ui.end_row();

            let fps_min = self.frame_stats.fps_min;
            ui.strong("FPS (min):");
            if fps_min.is_finite() {
                ui.colored_label(fps_color(fps_min), format!("{fps_min:.2}"));
            } else {
                ui.label("N/A");
            }
            ui.end_row();

            let frame_time = self.frame_stats.frame_time;
            ui.strong("Frame Time:");
            if frame_time.is_finite() {
                ui.colored_label(frame_time_color(frame_time), format!("{frame_time:.2} ms"));
            } else {
                ui.label("N/A");
            }
            ui.end_row();

            let frame_time_max = self.frame_stats.frame_time_max;
            ui.strong("Frame Time (max):");
            if frame_time_max.is_finite() {
                ui.colored_label(
                    frame_time_color(frame_time_max),
                    format!("{frame_time_max:.2} ms"),
                );
            } else {
                ui.label("N/A");
            }
            ui.end_row();

            ui.strong("Frame Count:");
            ui.label(format!("{}", self.frame_stats.frame_count));
            ui.end_row();

            let dropped_frames = self.frame_stats.dropped_frames;
            ui.strong("Dropped Frames:");
            ui.colored_label(
                if dropped_frames > 0 {
                    warn_color
                } else {
                    good_color
                },
                format!("{dropped_frames}"),
            );
            ui.end_row();

            if let Some(stats) = self.sys.stats() {
                let cpu_color = |cpu| match cpu {
                    cpu if cpu <= 25.0 => good_color,
                    cpu if cpu <= 50.0 => warn_color,
                    _ => bad_color,
                };
                const fn bytes_to_mb(bytes: u64) -> u64 {
                    bytes / 0x100000
                }

                ui.label("");
                ui.end_row();

                ui.strong("CPU:");
                ui.colored_label(
                    cpu_color(stats.cpu_usage),
                    format!("{:.2}%", stats.cpu_usage),
                );
                ui.end_row();

                ui.strong("Memory:");
                ui.label(format!("{} MB", bytes_to_mb(stats.memory)));
                ui.end_row();

                let du = stats.disk_usage;
                ui.strong("Disk read new/total:");
                ui.label(format!(
                    "{:.2}/{:.2} MB",
                    bytes_to_mb(du.read_bytes),
                    bytes_to_mb(du.total_read_bytes)
                ));
                ui.end_row();

                ui.strong("Disk written new/total:");
                ui.label(format!(
                    "{:.2}/{:.2} MB",
                    bytes_to_mb(du.written_bytes),
                    bytes_to_mb(du.total_written_bytes),
                ));
                ui.end_row();
            }

            ui.label("");
            ui.end_row();

            ui.strong("Run Time:");
            let run_time = {
                let secs = self.start.elapsed().as_secs();
                let days = secs / 86_400;
                let hours = (secs % 86_400) / 3_600;
                let mins = (secs % 3_600) / 60;
                let secs = secs % 60;
                if days > 0 {
                    format!("{days}d {hours}h {mins}m {secs}s")
                } else if hours > 0 {
                    format!("{hours}h {mins}m {secs}s")
                } else if mins > 0 {
                    format!("{mins}m {secs}s")
                } else {
                    format!("{secs}s")
                }
            };
            ui.label(run_time);
            ui.end_row();

            let (cursor_pos, zapper_pos) = match ui.input(|i| i.pointer.latest_pos()) {
                Some(Pos2 { x, y }) => {
                    let zapper_pos = match cursor_to_zapper(x, y, self.nes_frame) {
                        Some(Pos2 { x, y }) => format!("({x:.0}, {y:.0})"),
                        None => "(-, -)".to_string(),
                    };
                    (format!("({x:.0}, {y:.0})"), zapper_pos)
                }
                None => ("(-, -)".to_string(), "(-, -)".to_string()),
            };

            ui.strong("Cursor Pos:");
            ui.label(cursor_pos);
            ui.end_row();

            if cfg.deck.ports.contains(&PortDevice::Zapper) {
                ui.strong("Zapper Pos:");
                ui.label(zapper_pos);
                ui.end_row();
            }
        });
    }

    fn performance_plot(&self, ui: &mut Ui, cfg: &Config) {
        let (target_fps, target_frame_time) = Self::frame_rate_target(cfg);
        let target_frame_time = f64::from(target_frame_time);
        // Dim, so the reference reads as a backdrop to the trace rather than competing with it.
        let target_color = ui.style().visuals.warn_fg_color.gamma_multiply(0.4);
        let history = cfg
            .renderer
            .perf_stats_history
            .min(self.frame_time_history.len());
        // One allocation of a few kilobytes per repaint. `PlotPoints::Borrowed` would need a
        // contiguous slice, and `VecDeque::make_contiguous` moves the whole ring to supply one.
        let points = self
            .frame_time_history
            .range(self.frame_time_history.len() - history..)
            .copied()
            .collect::<Vec<_>>();

        // A window of fixed duration: the trace draws rightward into an empty plot and scrolls
        // once it reaches the edge, instead of the whole x range rescaling on every sample.
        let window = cfg.renderer.perf_stats_history as f64 / f64::from(target_fps);
        let (x_min, x_max) = match (points.first(), points.last()) {
            (Some(first), Some(last)) if last.x - first.x >= window => (last.x - window, last.x),
            (Some(first), _) => (first.x, first.x + window),
            _ => (0.0, window),
        };

        // Framed on the values rather than on zero, so a spike of a millisecond or two is legible.
        // The padding has a floor, or a steady trace magnifies its own noise into mountains.
        let (y_low, y_high) = points.iter().fold(
            (target_frame_time, target_frame_time),
            |(low, high), point| (low.min(point.y), high.max(point.y)),
        );
        let pad = ((y_high - y_low) * 0.15).max(target_frame_time * 0.05);

        Plot::new("performance_plot")
            .legend(Legend::default().position(Corner::LeftBottom))
            .x_axis_label("seconds")
            .y_axis_label("ms")
            // The crosshair is drawn regardless, but the readout beside it only appears when a
            // formatter says what to write in it.
            .label_formatter(|hover| {
                let (name, point) = match hover {
                    HoverPosition::NearDataPoint {
                        plot_name,
                        position,
                        ..
                    } => (*plot_name, position),
                    HoverPosition::Elsewhere { position } => ("", position),
                };
                let fps = 1000.0 / point.y;
                let mut label = String::new();
                if !name.is_empty() {
                    label.push_str(name);
                    label.push('\n');
                }
                label.push_str(&format!("{:.2} ms at {:.1} s", point.y, point.x));
                if fps.is_finite() {
                    label.push_str(&format!("\n{fps:.2} fps"));
                }
                Some(label)
            })
            // The bounds are set per frame to keep the window scrolling, which leaves nothing for
            // panning or zooming to do.
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .height(220.0)
            .width(ui.available_width().max(400.0))
            .show(ui, |plot_ui| {
                plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                    [x_min, (y_low - pad).max(0.0)],
                    [x_max, y_high + pad],
                ));
                plot_ui.hline(
                    HLine::new("Target", target_frame_time)
                        .color(target_color)
                        .style(LineStyle::dashed_loose()),
                );
                plot_ui.line(
                    Line::new("Frame Time", PlotPoints::Owned(points)).color(hex_color!("#a9491f")),
                );
            });
    }

    fn help_menu(&mut self, ui: &mut Ui) {
        if self.version.requires_updates() && ui.button("🌐 Check for Updates...").clicked() {
            let notify_latest = true;
            self.version.check_for_updates(&self.tx, notify_latest);
        }
        ui.toggle_value(&mut self.about_open, "ℹ About");
    }

    fn about(&mut self, ui: &mut Ui, enabled: bool) {
        ui.add_enabled_ui(enabled, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                let image = Image::new(include_image!("../../../assets/tetanes_icon.png"))
                    .max_height(50.0)
                    .shrink_to_fit();
                ui.add(image);

                ui.vertical(|ui| {
                    let grid = Grid::new("version").num_columns(2).spacing([40.0, 6.0]);
                    grid.show(ui, |ui| {
                        ui.strong("Version:");
                        ui.label(self.version.current());
                        ui.end_row();

                        ui.strong("GitHub:");
                        ui.hyperlink("https://github.com/lukexor/tetanes");
                        ui.end_row();
                    });

                    if feature!(Filesystem) {
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            let grid = Grid::new("directories").num_columns(2).spacing([40.0, 6.0]);
                            grid.show(ui, |ui| {
                                let config_dir = Config::default_config_dir();
                                ui.strong("Preferences:");
                                ui.label(format!("{}", config_dir.display()));
                                ui.end_row();

                                let data_dir = Config::default_data_dir();
                                ui.strong("Save States/RAM, Replays: ");
                                ui.label(format!("{}", data_dir.display()));
                                ui.end_row();

                                let picture_dir = Config::default_picture_dir();
                                ui.strong("Screenshots: ");
                                ui.label(format!("{}", picture_dir.display()));
                                ui.end_row();

                                let audio_dir = Config::default_audio_dir();
                                ui.strong("Audio Recordings: ");
                                ui.label(format!("{}", audio_dir.display()));
                                ui.end_row();
                            });
                        });
                    }
                });
            });
        });
    }

    fn about_homebrew(ui: &mut Ui, rom: RomAsset) {
        ScrollArea::vertical().show(ui, |ui| {
            ui.strong("Author(s):");
            ui.label(rom.authors);
            ui.add_space(12.0);

            ui.strong("Description:");
            ui.label(rom.description);
            ui.add_space(12.0);

            ui.strong("Source:");
            ui.hyperlink(rom.source);
        });
    }

    fn message_bar(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        self.messages.retain(|(_, _, expires)| now < *expires);
        self.messages.dedup_by(|a, b| a.1.eq(&b.1));
        for (ty, message, _) in self.messages.iter().take(Self::MAX_MESSAGES) {
            let visuals = &ui.style().visuals;
            let (icon, color) = match ty {
                MessageType::Info => ("ℹ", visuals.widgets.noninteractive.fg_stroke.color),
                MessageType::Warn => ("⚠", visuals.warn_fg_color),
                MessageType::Error => ("❗", visuals.error_fg_color),
            };
            ui.colored_label(color, format!("{icon} {message}"));
        }
    }

    fn error_bar(&mut self, ui: &mut Ui) {
        if let Some(error) = self.error.clone() {
            let available_width = ui.available_width();
            ui.set_min_width(available_width);
            ui.horizontal(|ui| {
                let res = ui.colored_label(Color32::RED, error);
                ui.add_space(available_width - res.rect.width() - 30.0);
                if ui.button("❌").clicked() {
                    self.error = None;
                }
            });
        }
    }

    pub fn dark_theme() -> egui::Visuals {
        Visuals {
            dark_mode: true,
            widgets: egui::style::Widgets {
                noninteractive: WidgetVisuals {
                    weak_bg_fill: hex_color!("#14191f"),
                    bg_fill: hex_color!("#14191f"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#253340")), // separators, indentation lines
                    fg_stroke: Stroke::new(1f32, hex_color!("#e6b673")), // normal text color
                    corner_radius: CornerRadius::ZERO,
                    expansion: 0.0,
                },
                inactive: WidgetVisuals {
                    weak_bg_fill: hex_color!("#253340"), // button background
                    bg_fill: hex_color!("#253340"),      // checkbox background
                    bg_stroke: Stroke::default(),
                    fg_stroke: Stroke::new(1f32, hex_color!("#a9491f")), // button text
                    corner_radius: CornerRadius::ZERO,
                    expansion: 0.0,
                },
                hovered: WidgetVisuals {
                    weak_bg_fill: hex_color!("#212733"),
                    bg_fill: hex_color!("#212733"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#f29718")), // e.g. hover over window edge or button
                    fg_stroke: Stroke::new(1.5f32, hex_color!("#ffb454")),
                    corner_radius: CornerRadius::ZERO,
                    expansion: 1.0,
                },
                active: WidgetVisuals {
                    weak_bg_fill: hex_color!("#253340"),
                    bg_fill: hex_color!("#253340"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#fed7aa")),
                    fg_stroke: Stroke::new(1f32, hex_color!("#fed7aa")),
                    corner_radius: CornerRadius::ZERO,
                    expansion: 1.0,
                },
                open: WidgetVisuals {
                    weak_bg_fill: hex_color!("#151a1e"),
                    bg_fill: hex_color!("#14191f"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#253340")),
                    fg_stroke: Stroke::new(1f32, hex_color!("#ffb454")),
                    corner_radius: CornerRadius::ZERO,
                    expansion: 0.0,
                },
            },
            selection: Selection {
                bg_fill: hex_color!("#253340"),
                stroke: Stroke::new(1f32, hex_color!("#ffb454")),
            },
            hyperlink_color: hex_color!("#36a3d9"),
            faint_bg_color: Color32::from_additive_luminance(5), // visible, but barely so
            extreme_bg_color: hex_color!("#091015"),             // e.g. TextEdit background
            code: CodeVisuals {
                bg_color: hex_color!("#253340"),
                ..CodeVisuals::dark()
            },
            warn_fg_color: hex_color!("#e7c547"),
            error_fg_color: hex_color!("#ff3333"),
            window_corner_radius: CornerRadius::ZERO,
            window_fill: hex_color!("#14191f"),
            window_stroke: Stroke::new(1f32, hex_color!("#253340")),
            window_highlight_topmost: true,
            menu_corner_radius: CornerRadius::ZERO,
            panel_fill: hex_color!("#14191f"),
            text_cursor: TextCursorStyle {
                stroke: Stroke::new(1f32, hex_color!("#95e6cb")),
                ..Default::default()
            },
            grid: GridStyle {
                striped: true,
                ..Default::default()
            },
            table: TableStyle {
                striped: true,
                ..Default::default()
            },
            handle_shape: HandleShape::Rect { aspect_ratio: 1.25 },
            ..Default::default()
        }
    }

    pub fn light_theme() -> egui::Visuals {
        egui::Visuals {
            dark_mode: false,
            widgets: egui::style::Widgets {
                noninteractive: WidgetVisuals {
                    weak_bg_fill: hex_color!("#ffffff"),
                    bg_fill: hex_color!("#ffffff"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#d9d7ce")), // separators, indentation lines
                    fg_stroke: Stroke::new(1f32, hex_color!("#253340")), // normal text color
                    corner_radius: CornerRadius::ZERO,
                    expansion: 0.0,
                },
                inactive: WidgetVisuals {
                    weak_bg_fill: hex_color!("#d9d8d7"), // button background
                    bg_fill: hex_color!("#d9d8d7"),      // checkbox background
                    bg_stroke: Stroke::default(),
                    fg_stroke: Stroke::new(1f32, hex_color!("#a2441b")), // button text
                    corner_radius: CornerRadius::ZERO,
                    expansion: 0.0,
                },
                hovered: WidgetVisuals {
                    weak_bg_fill: hex_color!("#ffd9b3"),
                    bg_fill: hex_color!("#ffd9b3"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#ff6a00")), // e.g. hover over window edge or button
                    fg_stroke: Stroke::new(1.5f32, hex_color!("#ff6a00")),
                    corner_radius: CornerRadius::ZERO,
                    expansion: 1.0,
                },
                active: WidgetVisuals {
                    weak_bg_fill: hex_color!("#d9d7ce"),
                    bg_fill: hex_color!("#d9d7ce"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#3e4b59")),
                    fg_stroke: Stroke::new(1f32, hex_color!("#3e4b59")),
                    corner_radius: CornerRadius::ZERO,
                    expansion: 1.0,
                },
                open: WidgetVisuals {
                    weak_bg_fill: hex_color!("#f3f3f3"),
                    bg_fill: hex_color!("#ffffff"),
                    bg_stroke: Stroke::new(1f32, hex_color!("#d9d7ce")),
                    fg_stroke: Stroke::new(1f32, hex_color!("#ff6a00")),
                    corner_radius: CornerRadius::ZERO,
                    expansion: 0.0,
                },
            },
            selection: Selection {
                bg_fill: hex_color!("#efc9a3"),
                stroke: Stroke::new(1f32, hex_color!("#b2340b")),
            },
            hyperlink_color: hex_color!("#36a3d9"),
            faint_bg_color: Color32::from_additive_luminance(5), // visible, but barely so
            extreme_bg_color: hex_color!("#e6e1cf"),             // e.g. TextEdit background
            code: CodeVisuals {
                bg_color: hex_color!("#fafafa"),
                ..CodeVisuals::light()
            },
            warn_fg_color: hex_color!("#e7c547"),
            error_fg_color: hex_color!("#ff3333"),
            window_fill: hex_color!("#f0eee4"),
            window_stroke: Stroke::new(1f32, hex_color!("#d9d8d7")),
            panel_fill: hex_color!("#f0eee4"),
            text_cursor: TextCursorStyle {
                stroke: Stroke::new(1f32, hex_color!("#4cbf99")),
                ..Default::default()
            },
            ..Self::dark_theme()
        }
    }
}

/// Rounds to the two decimals the performance stats are formatted with.
///
/// Thresholds are compared against this rather than the raw value, so a reading colors as the
/// number the user sees.
fn to_display_precision(value: f32) -> f32 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::to_display_precision;

    #[test]
    fn a_reading_that_displays_as_the_target_is_not_under_it() {
        // Both format as "60.00", so both land on the same side of the threshold. A raw
        // comparison splits them and the label flickers between two colors.
        assert!(to_display_precision(59.9987) >= 60.0);
        assert!(to_display_precision(60.0004) >= 60.0);
        // A reading that displays as a miss still colors as one.
        assert!(to_display_precision(59.99) < 60.0);
    }
}

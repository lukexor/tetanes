<!-- markdownlint-disable-file no-duplicate-heading -->

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.1](https://github.com/lukexor/tetanes/compare/1.0.0..1.0.1) - 2026-12-20


## [1.0.0](https://github.com/lukexor/tetanes/compare/0.19.0..1.0.0) - 2026-11-24

### ⛰️  Features

- *(core)* [**breaking**] Draw the stable line at the console's case - ([d15e95c](https://github.com/lukexor/tetanes/commit/d15e95cae829e69be34baf11b24c5c01aa344c4f))
**BREAKING**: `Cart` fields are private behind getters, its board and memory need `unstable`, `input::Input` and `video::Video` need `unstable`, and `Joypad`, `Zapper`, `PowerPad` and `GameInfo` are non-exhaustive.
- *(core)* [**breaking**] Put the emulated components behind an `unstable` feature - ([b80c86c](https://github.com/lukexor/tetanes/commit/b80c86c97c8a428e4f711d47b6c3a4be77bb5ea6))
**BREAKING**: `apu`, `bus`, `cart`, `cpu`, `debug`, `mapper`, `memory`, `ppu`, `fs::v3`, `ControlDeck::bus`/`bus_mut`/`load_bus`/`restore_state`/`clock_*_until` and the debugger hooks need the `unstable` feature.


### 🐛 Bug Fixes

- *(ci)* Strip CR from Windows checksums in the release table - ([033b6ca](https://github.com/lukexor/tetanes/commit/033b6ca6ae1ff98c90212f28fd2f432a0b74dd53))
- *(macos)* Sign the app binary before copying it onto the disk image - ([74cc7c1](https://github.com/lukexor/tetanes/commit/74cc7c194fa9723324a6f47a03fe000b6007f5a3))
- *(release)* Sign the whole macOS bundle and list every release asset - ([75a5c56](https://github.com/lukexor/tetanes/commit/75a5c56b0fb65ed35954b44bbf9fad503884dbda))


### 🚜 Refactor

- *(core)* [**breaking**] Drop the deprecated error module and the platform shims from the public API - ([c510de2](https://github.com/lukexor/tetanes/commit/c510de292e57f5012faadbf62922bc95e9b80cb1))
**BREAKING**: `tetanes_core::error` is removed and `tetanes_core::sys` is private.
- *(input)* [**breaking**] Mark PortDevice and ExpansionDevice non-exhaustive - ([f473a36](https://github.com/lukexor/tetanes/commit/f473a369e093e598fbbef1592b6e2992bd7a515c))
**BREAKING**: matches on `PortDevice` and `ExpansionDevice` need a wildcard arm.


### 📚 Documentation


- Describe 1.0 stability in the README - ([3d2e7b3](https://github.com/lukexor/tetanes/commit/3d2e7b3d682b93a143b9b0679346e60b21b6aa31))

### 🎨 Styling


- Format the unstable-feature expectations - ([285c4eb](https://github.com/lukexor/tetanes/commit/285c4eb4dd7dbaa2cf8cf286260593a9c45ff1c4))


## [0.19.0](https://github.com/lukexor/tetanes/compare/0.18.0..0.19.0) - 2026-11-23

### ⛰️  Features

- *(debugger)* Make the cartridge IRQ writable - ([ae432c6](https://github.com/lukexor/tetanes/commit/ae432c6be3eb300cb2acf519bbb20307ca4bc9d0))
- *(debugger)* Lay out pending interrupts like Mesen and make them writable - ([982d273](https://github.com/lukexor/tetanes/commit/982d273ddce2ffd4109eb656a8d6bc093df65477))
- *(debugger)* Show interrupt state and edit controller input - ([85cdf28](https://github.com/lukexor/tetanes/commit/85cdf282e6fde93393bd46a5f56d19d65786c739))
- *(linux)* Embed update information in the AppImage - ([15ecb8e](https://github.com/lukexor/tetanes/commit/15ecb8ee0579702eeb8c7f93857a0a5de409352b))
- *(mapper)* Add VRC7 FM audio - ([13f1d7c](https://github.com/lukexor/tetanes/commit/13f1d7ce53595bcfc43375ae07d9486215f8b55b))
- *(mapper)* Add VRC7 (mapper 085) banking and IRQ - ([a848594](https://github.com/lukexor/tetanes/commit/a84859470a854fbf7852c65949b35bd5629c475f))
- *(mapper)* Add MMC3 multicarts PAL-ZZ (037) and NES-QJ (047) - ([7b24aea](https://github.com/lukexor/tetanes/commit/7b24aea39786dbffe78081e9ed08b063721aecbe))
- *(mapper)* Add VRC3 (mapper 073) - ([f54daf5](https://github.com/lukexor/tetanes/commit/f54daf5b43debaa30e911454d057fd9e55b0de8a))
- *(mapper)* Add Sunsoft-3 (mapper 067) - ([8bd5b57](https://github.com/lukexor/tetanes/commit/8bd5b573d6ae1c45d1e6d22315fc98e0829a0e5a))
- *(mapper)* Add UN1ROM (094) and UNROM 74HC08 (180) - ([4b2bf1d](https://github.com/lukexor/tetanes/commit/4b2bf1d4cbec3f200f12dd667380bc86a7a7366a))
- *(mapper)* Add Irem LROG017 (077), JF-16/IF-12 (078) and TAM-S1 (097) - ([87b24e6](https://github.com/lukexor/tetanes/commit/87b24e691220189aa543bcf59bd5d1b344040c5a))
- *(mapper)* Add Sunsoft-2 (mappers 089, 093) - ([8c244d5](https://github.com/lukexor/tetanes/commit/8c244d5ac36025cd17abcfbdc30d6fd90d730a26))
- *(mapper)* Add Jaleco JF-17/JF-19 (mappers 072, 092) and JF-11/14 (140) - ([62a9256](https://github.com/lukexor/tetanes/commit/62a9256901ba442d3da5288dc01b5f70a02d6bc8))
- *(mapper)* Add Irem H3001 (mapper 065) - ([d7a12c2](https://github.com/lukexor/tetanes/commit/d7a12c2a52d0f086ac77eb1c4213750a6a48a425))
- *(mapper)* Add Jaleco JF-13 (mapper 086) - ([ecbd52d](https://github.com/lukexor/tetanes/commit/ecbd52db886d378f1976f59ac35ba3afb6641420))
- *(mapper)* Add CPROM (mapper 013) and Sunsoft-4 (mapper 068) - ([f8b2841](https://github.com/lukexor/tetanes/commit/f8b284165cd69ddffa3d769707b3be63a98339a6))
- *(mapper)* Add Tengen RAMBO-1 (mapper 064) - ([b5645ee](https://github.com/lukexor/tetanes/commit/b5645eea3d5e4c7bdf9a2f5af6684ba31c7b8776))
- *(mapper)* Add Irem G-101 (mapper 032) and VRC1 (mapper 075) - ([3449c3a](https://github.com/lukexor/tetanes/commit/3449c3a0c44237d4c46796ec473570b6efd3a70d))
- *(mapper)* Add UNROM 512 (mapper 30) - ([f8a8198](https://github.com/lukexor/tetanes/commit/f8a819816faa10eff6b856699ac1e13e39772623))
- *(mapper)* Add Taito X1-005 (mappers 080, 207) and X1-017 (082) - ([64eb2f6](https://github.com/lukexor/tetanes/commit/64eb2f643571e993df7f003c552abae15d7dc23b))
- *(mapper)* Add mappers 070, 087, 152, 184, 185 and 232 - ([5a1ad7f](https://github.com/lukexor/tetanes/commit/5a1ad7fdeea77e3ae9d33b116605006c35aab38f))
- *(mapper)* Add TxSROM (mapper 118) and TQROM (mapper 119) - ([741c62b](https://github.com/lukexor/tetanes/commit/741c62b8846e14503f8cdd56aa0e72359816a9df))
- *(ui)* Give the Power Pad its own keybinds tab, with a map of the mat - ([87ff962](https://github.com/lukexor/tetanes/commit/87ff9628fbb1412774719d34f23d2918627412a1))
- *(video)* [**breaking**] Settle the video API for 1.0 - ([cb4b230](https://github.com/lukexor/tetanes/commit/cb4b2300a8b2af85b23de0ef7cdf7d7c2f8316fb))
**BREAKING**: `VideoFilter` and `Video` are `#[non_exhaustive]`.

- [**breaking**] Add the Power Pad and Family Trainer Mat as pluggable input devices - ([cd099e8](https://github.com/lukexor/tetanes/commit/cd099e8a06bb608caf163f331b6aab87b00c07e2))
**BREAKING**: `connect_zapper`, `zapper_connected` and `Config::zapper` are replaced by `set_port_device`, `port_device` and `Config::ports`.
- [**breaking**] Save in MessagePack, reading version 3 files through fs::v3 - ([beac9bb](https://github.com/lukexor/tetanes/commit/beac9bb7b1e068267c69c2e6d7605099e69bad1a))
**BREAKING**: save states, SRAM, replays and `ControlDeck::serialize_state_into` output are MessagePack, and `serialized_state_len` varies by a few bytes as the console runs.

### 🐛 Bug Fixes

- *(audio)* Pace frames at the running console's region - ([0c33000](https://github.com/lukexor/tetanes/commit/0c33000460b54591682c64a3327ad7c41169c8aa))
- *(input)* Make the Power Pad and Family Trainer mutually exclusive - ([1276615](https://github.com/lukexor/tetanes/commit/1276615ce8b320b4bf203b98cd49170858379a4c))
- *(ui)* Float status messages over the game instead of below it - ([0f185af](https://github.com/lukexor/tetanes/commit/0f185af3b49793d7939d10a74b136bbde20950f5))
- *(ui)* Bind new actions' default keys in an existing config - ([0953cd9](https://github.com/lukexor/tetanes/commit/0953cd9a9458f9ba99369fd2b45b5a27181f0c18))
- *(web)* Decode base64 entries when downloading save states - ([e8b1b28](https://github.com/lukexor/tetanes/commit/e8b1b287f7e3595b65eb5aeb081a61a6790f34bd))


### 📚 Documentation


- Update the supported-mapper table's total - ([474149e](https://github.com/lukexor/tetanes/commit/474149e6bf2863494ce1e282d682901ce7d77474))

### 🎨 Styling


- Use US spelling throughout, enforced by typos - ([9f09012](https://github.com/lukexor/tetanes/commit/9f09012e8bb801980ff5d5ddf7e960aa9e8ad2c7))


## [0.18.0](https://github.com/lukexor/tetanes/compare/0.17.0..0.18.0) - 2026-11-20

### 🐛 Bug Fixes

- *(deps)* Clear the cargo-deny advisories failing the security audit - ([a31f226](https://github.com/lukexor/tetanes/commit/a31f2263dcea9d8430653f23f93b979a72e29c74))
- *(linux)* Bundle xkbcommon in the AppImage - ([0e2694c](https://github.com/lukexor/tetanes/commit/0e2694ca7ecfd66cf03cb9d84d580a0b567b8cfc))
- *(renderer)* Pass the display handle to wgpu so the GL fallback can draw - ([8312b5c](https://github.com/lukexor/tetanes/commit/8312b5c4726a1e62b01696d6aff30c580a0d403e))

- Replace unmaintained chrono with jiff - ([08c6ac9](https://github.com/lukexor/tetanes/commit/08c6ac9b9f913cbc1f824743475c2e8336efa95c))
- Name the .deb after the target architecture - ([324c19d](https://github.com/lukexor/tetanes/commit/324c19d946eda3c5e32fe77e8cb09e93382a5df3))
- Satisfy the lints added in the latest nightly - ([b98bd46](https://github.com/lukexor/tetanes/commit/b98bd465237e35d60406d00cfe6a2aeb953493e1))


## [0.17.0](https://github.com/lukexor/tetanes/compare/0.16.1..0.17.0) - 2026-09-07

### 🐛 Bug Fixes

- *(ui)* Draw the splash logo through a texture the painter shades - ([1978953](https://github.com/lukexor/tetanes/commit/1978953ccdcb11c1a7a3a17eb4109217eec9aa4a))
- *(ui)* Shade emulator output rather than the whole window - ([0bf7eec](https://github.com/lukexor/tetanes/commit/0bf7eeca4fe92079e3d021ca4a1014ba44d87094))



## [0.16.1](https://github.com/lukexor/tetanes/compare/0.16.0..0.16.1) - 2026-09-07

### ⛰️  Features

- *(web)* Follow the framing site's color scheme - ([459aba9](https://github.com/lukexor/tetanes/commit/459aba9744145646b67ed062ebafbfdc0e573c88))


### 🐛 Bug Fixes

- *(build)* Fail on a packaging step that exits non-zero - ([b2a3120](https://github.com/lukexor/tetanes/commit/b2a3120a9637dad987f69f624ea8f561f6517e0e))
- *(debug)* Draw one window when viewports are embedded - ([9aa878f](https://github.com/lukexor/tetanes/commit/9aa878fbf3e75e172ea909a2fd42cc99c5bcd498))
- *(ui)* Draw one window per viewport when viewports embed - ([8c09e5f](https://github.com/lukexor/tetanes/commit/8c09e5f7ca33f2418a8cd0c9763bd6034c76a179))
- *(web)* Paint the dark background the framing site uses - ([ed7e192](https://github.com/lukexor/tetanes/commit/ed7e1927a5aa193b44eccd04461c908ee7355272))


### ⚙️ Miscellaneous Tasks


- Name the dev binaries in kebab-case - ([a3fae7f](https://github.com/lukexor/tetanes/commit/a3fae7fbcdc15bf7f824e6492a8a7ab49807bf09))


## [0.16.0](https://github.com/lukexor/tetanes/compare/0.15.0..0.16.0) - 2026-09-06

### ⛰️  Features

- *(bench)* Add `--bench` to time the frontend's frame path - ([679e916](https://github.com/lukexor/tetanes/commit/679e916689ab1d7180dd4dffd6107f5c592a4947))
- *(debug)* Let the center pane be closed like the others - ([9838a06](https://github.com/lukexor/tetanes/commit/9838a064bf676ce6b4f63e278c2d0d7cb8d4cf20))
- *(debug)* Read sprite tiles through the board's sprite bank set - ([3f8def0](https://github.com/lukexor/tetanes/commit/3f8def0d05d69a3e827d4daa0dd5805dcd5f4f36))
- *(debug)* Show the PPU viewer's four views at once - ([c8e5e25](https://github.com/lukexor/tetanes/commit/c8e5e251f5f58b632545f2ecd72d431bd59e0859))
- *(debug)* Run to an address or to the next interrupt - ([f648c81](https://github.com/lukexor/tetanes/commit/f648c816eb9306ac06c1ac1fbb6bf7aae2c3b8aa))
- *(debug)* Act on a disassembly row from its menu - ([ef2ddcd](https://github.com/lukexor/tetanes/commit/ef2ddcd5738e01aa9d470d76e1d00f877e594119))
- *(debug)* Name an address, and write a note about it - ([e19b2e2](https://github.com/lukexor/tetanes/commit/e19b2e2126c52a8508728b6f8de7c320e9132e5b))
- *(debug)* Remember what a session learned about a ROM - ([a13680e](https://github.com/lukexor/tetanes/commit/a13680e2f90b5879c0b9dd13a259ef4c58107784))
- *(debug)* Modify state, and a hex view to do it in - ([f487c67](https://github.com/lukexor/tetanes/commit/f487c67d95cc28dfb5f0b2ee59890360b5faeaca))
- *(debug)* Show how execution reached where it stopped - ([76d33dc](https://github.com/lukexor/tetanes/commit/76d33dc7eb28ab3e66f1d0de50e12cc6d69c41fc))
- *(debug)* Watch expressions and what they come to - ([0f7a1f4](https://github.com/lukexor/tetanes/commit/0f7a1f41663b7cdc02e31db8412f7a3bbebb413d))
- *(debug)* Edit a breakpoint in a window of its own - ([a43b679](https://github.com/lukexor/tetanes/commit/a43b67942cba9e3eee6222c6977fab79658f5c3d))
- *(debug)* Let breakpoints overlap, and mark every row they cover - ([b88af40](https://github.com/lukexor/tetanes/commit/b88af4021ec642aa2a999e442368c58ed501481d))
- *(debug)* Type a condition beside a breakpoint - ([a93602f](https://github.com/lukexor/tetanes/commit/a93602f4b05a75e2c2ae0ee390e79ac9360d8a68))
- *(debug)* Let a breakpoint carry a condition - ([4061f45](https://github.com/lukexor/tetanes/commit/4061f4531a2936cdba663edffa539c0a61c1ad7f))
- *(debug)* Describe the instruction on hover - ([be175d4](https://github.com/lukexor/tetanes/commit/be175d446885e970a6a237e7097b6ee000a1c157))
- *(debug)* Describe the registers on hover - ([7c83c8c](https://github.com/lukexor/tetanes/commit/7c83c8cadedadbf3fa90116c91d2af91f08dc96d))
- *(debug)* Key a breakpoint to the bank it was set in - ([a46a691](https://github.com/lukexor/tetanes/commit/a46a691f7a44d5a4b18bcb87ab189aa7c58004b1))
- *(debug)* Break on reads and writes, not only on execution - ([c4212fe](https://github.com/lukexor/tetanes/commit/c4212fed2172bf4cfe82fb125fef88dfe5a27917))
- *(debug)* Give the disassembly a gutter and tintable parts - ([5e47164](https://github.com/lukexor/tetanes/commit/5e47164d4038009c61085ab95aa35c528d1ef080))
- *(debug)* Split the debugger window into panes - ([eac12f6](https://github.com/lukexor/tetanes/commit/eac12f6107937919bde935c7633dfe4fbbf6d954))
- *(debug)* Stop the console at breakpoint addresses - ([fc4d4d5](https://github.com/lukexor/tetanes/commit/fc4d4d512182471c48d8343189a75d369fffe2ec))
- *(debug)* Keep code map marks when the debugger closes - ([dc94341](https://github.com/lukexor/tetanes/commit/dc94341b350fcd6602a56c7c46606dc890ef7cba))
- *(debug)* Record which bytes have executed in a code map - ([06fc997](https://github.com/lukexor/tetanes/commit/06fc9973ff6181b81dcf0d918e205ed4123510a4))
- *(perf)* Added performance plot for frame time - ([42e2e99](https://github.com/lukexor/tetanes/commit/42e2e9989b7ee7d555074c002f100031d436047c))
- *(ui)* Disassemble what has executed, plus the routine at PC - ([594510c](https://github.com/lukexor/tetanes/commit/594510ca20e156dc33c6033d1d069d7816b2b616))
- *(ui)* Implement debugger step over and step out - ([c07a16e](https://github.com/lukexor/tetanes/commit/c07a16e707594e66844b9b118f8dd6304e471009))
- *(ui)* Show the whole address space in the debugger - ([8fba86b](https://github.com/lukexor/tetanes/commit/8fba86beef494a1429d45d8776a82ac28e0ae979))
- *(ui)* Implement basic Debugger - ([85c849f](https://github.com/lukexor/tetanes/commit/85c849f2e593788e014ec749b94df017a1141e35))

- Record executed program counters for the debugger - ([3542c33](https://github.com/lukexor/tetanes/commit/3542c338a3732c9bc660826e70b5888947947453))

### 🐛 Bug Fixes

- *(config)* Keep the rest of the config when a pane name is unknown - ([3513000](https://github.com/lukexor/tetanes/commit/3513000015786ec96140eb91553882b063beefdb))
- *(debug)* Wrap the scroll overlay on both axes - ([ce8b1e4](https://github.com/lukexor/tetanes/commit/ce8b1e45c93a0599fed7cbdcfa9d524886e1c5c2))
- *(debug)* Answer a new debugger with a snapshot - ([f0a45fa](https://github.com/lukexor/tetanes/commit/f0a45fa2bee7165eb922fc76942514c41d553f4a))
- *(debug)* Size the palette grid in swatches - ([a566d49](https://github.com/lukexor/tetanes/commit/a566d495579771adcee3e5f3fbdacf88e376b8dc))
- *(debug)* Keep the marks a ROM loads with - ([032d314](https://github.com/lukexor/tetanes/commit/032d3147fca5383679c4d480a3fd96602830e037))
- *(debug)* Close the holes review found in the editor and the parser - ([c78ed3f](https://github.com/lukexor/tetanes/commit/c78ed3f007ce63baf480a6d88cc12e7eb1834319))
- *(debug)* Show a watched comparison as true or false - ([a4e0d36](https://github.com/lukexor/tetanes/commit/a4e0d364ec8ddb450b007e2b978d273925d7a010))
- *(debug)* Tidy the watch row, the syntax help and the editor - ([127d75a](https://github.com/lukexor/tetanes/commit/127d75a1c32716d5cfdcda3490af6e40b019867f))
- *(debug)* Close the holes review found in the breakpoint paths - ([5396ade](https://github.com/lukexor/tetanes/commit/5396ade1a17bb2c3cc3fde54a3ddad41d990e6c8))
- *(debug)* Log the executions a recording breakpoint catches - ([49699e3](https://github.com/lukexor/tetanes/commit/49699e324cdc2ca2992805e30fd2501670e29d6b))
- *(debug)* Record history again when its pane reopens - ([f12611e](https://github.com/lukexor/tetanes/commit/f12611ea6b5d2ad55d137b01a89174600677fe09))
- *(debug)* Stop every step kind at a breakpoint - ([48818ab](https://github.com/lukexor/tetanes/commit/48818abecd66e029a14f3ac53d7f076238430549))
- *(debug)* Select the row a go-to lands on - ([fa5b05d](https://github.com/lukexor/tetanes/commit/fa5b05db03a54eec444855bed5ad1a36cff27817))
- *(debug)* Disassemble cart RAM the game runs code from - ([47e54bd](https://github.com/lukexor/tetanes/commit/47e54bdd2df9ac6283c9c9b46b5b5e0a535ff431))
- *(debug)* Stop breakpoints firing on accesses the program never made [skip-gate] - ([fc972c3](https://github.com/lukexor/tetanes/commit/fc972c3bd43357e9e79b9e7cce151858746c92fd))
- *(debug)* Center on a stop, and list what a recording breakpoint caught [skip-gate] - ([8901b32](https://github.com/lukexor/tetanes/commit/8901b32882234d303083be6a9066a0e7c14bbf2f))
- *(debug)* Bracket the effective address, and widen what the boxes accept - ([210595b](https://github.com/lukexor/tetanes/commit/210595b858187b9cc9b9c6695aa58a2fddaeccd7))
- *(debugger)* Fix resize/collapsible on edit breakpoint - ([eb84dc6](https://github.com/lukexor/tetanes/commit/eb84dc6e552953d5889f0c08887e6f9ae7dfd5c8))
- *(debugger)* Increase default width - ([c76de97](https://github.com/lukexor/tetanes/commit/c76de97933456935da401e902d4123fb2ab263e7))
- *(ui)* Scope the deck and setting shortcuts to the console's window - ([f6e802a](https://github.com/lukexor/tetanes/commit/f6e802a986d11658699cd66691a8cd438e7bcc91))
- *(ui)* Give a text box back on Escape - ([bec2d05](https://github.com/lukexor/tetanes/commit/bec2d0588091490da2c6ba50496d61278d9a0614))
- *(ui)* Keep PC on the center line of the disassembly - ([07f1e3e](https://github.com/lukexor/tetanes/commit/07f1e3ed8e33a05cbab8c54172cac2b5755a44c1))
- *(ui)* Keep PC on a row of its own, and step from the debugger window - ([cae1b94](https://github.com/lukexor/tetanes/commit/cae1b94bf87a9b0b129a17383164510f83fa9f03))

- Fixed recursion limit failing lints - ([e9d6e38](https://github.com/lukexor/tetanes/commit/e9d6e3817177252995050e84cad26a0272d8ec35))
- Clean up api consistency - ([d7f0047](https://github.com/lukexor/tetanes/commit/d7f004737ab7d5c4119eecf6a5ae3515849b663d))
- Disable default run_ahead and make it opt-in instead of opt-out - ([277b531](https://github.com/lukexor/tetanes/commit/277b53152e6f913c2051be3edd3d8db6c8c78280))
- Run the file dialog off the event loop - ([143bef4](https://github.com/lukexor/tetanes/commit/143bef40c38e0edbdc946544f2e0066485f84668))

### 🚜 Refactor

- *(ui)* Drop the shortcut guards the outer arm already makes - ([2422771](https://github.com/lukexor/tetanes/commit/2422771bd6f6cbfa63934ee75ee42c6894b1fd11))


### 📚 Documentation

- *(debug)* Correct the stale references the debugger work left [skip-gate] - ([fff9d33](https://github.com/lukexor/tetanes/commit/fff9d33a2ff8e88103788b40f0f5076a164b5c74))

- Update readme and roadmap - ([4df7e82](https://github.com/lukexor/tetanes/commit/4df7e8281c4b06ff8de534df498d322cfdc98ddc))
- Tidy the debugger comments and doc comments - ([ee2fad7](https://github.com/lukexor/tetanes/commit/ee2fad706cd166583f15ca7fd4a852ae8de33c06))

### 🎨 Styling

- *(debug)* Lay the detail hovers out as rows - ([e1e82a1](https://github.com/lukexor/tetanes/commit/e1e82a15dc0012809ac66ca42b813a6e24ec3b41))


### ⚙️ Miscellaneous Tasks

- *(libretro)* A buildbot recipe, and tell users the core exists - ([1e7f8a1](https://github.com/lukexor/tetanes/commit/1e7f8a17b33cea18ef0772fd740457ca51793e95))



## [0.15.0](https://github.com/lukexor/tetanes/compare/0.14.2..0.15.0) - 2026-08-06

### ⛰️  Features

- *(mapper)* Add Taito TC0190/TC0350 and TC0690 (Mappers 33, 48) - ([b127fe6](https://github.com/lukexor/tetanes/commit/b127fe62b37edcfd95ed9ed23cbb7822bb60779b))
- *(mapper)* Serve tier 3a bank-switchers from page tables - ([9b63b40](https://github.com/lukexor/tetanes/commit/9b63b40efd92f8a48920b639107b3e306a2df0f2))


### 🐛 Bug Fixes

- *(audio)* Ramp the output in and out instead of cutting - ([5d25e83](https://github.com/lukexor/tetanes/commit/5d25e8367dd4b33abb6db405229cd512ea139fde))
- *(audio)* Pace on a deadline and hold the buffer with rate control - ([8d27d27](https://github.com/lukexor/tetanes/commit/8d27d27bcb8572e6da5e9c2f46de52c045a6c437))
- *(audio)* Prime the output stream before it starts consuming - ([e67a133](https://github.com/lukexor/tetanes/commit/e67a13383ad42293c240219cf564e96e62a86e08))
- *(core)* [**breaking**] Hand out one nes frame per clock_frame call - ([7cca0af](https://github.com/lukexor/tetanes/commit/7cca0af3c7cc03a83bdf6ae6329a6b17c8a8c8b3))
**BREAKING**: `ControlDeck::clock_frame` returns `Result<Clocked>` rather than `Result<()>` and clocks at most one NES frame per call; drive it with `while deck.clock_frame()? == Clocked::Continue {}` to clock a whole display frame as before.
- *(input)* Add enter/shift defaults for start/select - ([68776d2](https://github.com/lukexor/tetanes/commit/68776d2ba8346c44a3ed91e34c1d554f23ae2cbe))
- *(input)* Stop bindings colliding and buttons sticking - ([d2a6bf7](https://github.com/lukexor/tetanes/commit/d2a6bf7a475fbf0733fd4965a16b716e15998591))
- *(input)* Fixed shortcuts to be on press instead of on release - ([099462f](https://github.com/lukexor/tetanes/commit/099462f1839a3ccc78de824780b0ccb52672613d))
- *(input)* Fixed modifier rolling and stuck joypad keys - ([568023c](https://github.com/lukexor/tetanes/commit/568023cae3364a227238497b7d87906d216c1f7f))
- *(libretro)* Six defects found in review, and the claims that hid them - ([28b97dd](https://github.com/lukexor/tetanes/commit/28b97dd8856f3d81ab25071df9d2d076f740a493))
- *(ppu-viewer)* Fixed oam tab zoom - ([f150119](https://github.com/lukexor/tetanes/commit/f150119ab51fc413ea6e02b8e2edcd4ae9fc9a31))
- *(preferences)* Fixed game-genie entry closing when focused in menu - ([2e4b9d6](https://github.com/lukexor/tetanes/commit/2e4b9d64e3222fc0baec1ed32c3dd3bb92dbe5b8))
- *(renderer)* Sync wgpu surface to window size so menu clicks land - ([a39fede](https://github.com/lukexor/tetanes/commit/a39fede957b41be6e494bbeed5a446289dbc3dc6))
- *(rewind)* Render every rewound frame below 1x - ([ae4d19b](https://github.com/lukexor/tetanes/commit/ae4d19b0c75e741c9bd9d1a97b36d987ce3c30c8))

- Drop Game Genie codes when the cart is swapped - ([3ae10ff](https://github.com/lukexor/tetanes/commit/3ae10ff924781ca3d4dcb70704ae2fa3bcd49244))

### 🚜 Refactor

- *(core)* [**breaking**] Take readers and writers, not paths - ([04bc7ae](https://github.com/lukexor/tetanes/commit/04bc7aec2f2ad5a72d35c795b8144890dbdedd37))
**BREAKING**: `fs` and `ControlDeck` save/load now take `Read`/`Write`, the path-taking forms are `*_path`, `fs::load_bytes` is gone since `&[u8]` is already a reader, and `Config::data_dir` is replaced by `Config::sram_dir: Option<PathBuf>`.
- *(core)* [**breaking**] Flatten ownership so Bus holds the console - ([c34e8b8](https://github.com/lukexor/tetanes/commit/c34e8b883817bb2d882ec4dd26600d0dcabc45de))
**BREAKING**: `ControlDeck::cpu()` returns registers only; the console is `ControlDeck::bus()`, and save states, rewind and replay are now `Bus` rather than `Cpu`. `ControlDeck::load_cpu` is `load_bus`. `Mapper` and `Memory` moved from `Ppu` to `Bus`, as did the debugger. `PpuDebugger` is `Debugger` and its callback takes `&Bus`. `Ppu::load_nametables`/`load_pattern_tables`/`load_oam` take the CHR window to read from. The `memory::Read` and `memory::Write` traits are removed in favor of inherent methods. Save states from earlier builds will not load.
- *(core)* [**breaking**] Make video::Frame a fixed-size buffer - ([b79a2fe](https://github.com/lukexor/tetanes/commit/b79a2fefc16376587eb8c2f044f3583bcd43789b))
**BREAKING**: `video::Frame` no longer derefs to `Vec<u8>`. Callers using it as a `Vec` should use `as_slice`, `as_array`, or indexing; callers that resized it have no replacement, as the size is now part of the type.
- *(core)* [**breaking**] Collapse the clocking API and clean up public surface - ([2b4fd1e](https://github.com/lukexor/tetanes/commit/2b4fd1eb4e4b102c9342f4d42a75d6eff077e1e7))
**BREAKING**: MSRV is now 1.88; 1.85 could not build the crate at all. `Map::sync` is `Map::update_banks`, `Ppu::sync_mapper` is `Ppu::rebuild_mapper_state`, and MMC5's colliding `update_chr_banks` is `select_chr_set`. Frame buffers are fixed-size: `Ppu::frame_buffer` and `ControlDeck::frame_buffer_raw` return `&[u16; ppu::size::FRAME]`, `ControlDeck::frame_buffer` returns `&[u8; Frame::SIZE]`, and `frame_buffer_into` takes `&mut [u8; Frame::SIZE]`. `ControlDeck::apu_mut` returns `&mut Apu`, `joypad` takes `&self`, and `wram` returns `&[u8; bus::size::WRAM]`. Clocking clears the previous call's audio samples instead of accumulating; opt out with `Config::clear_audio_on_clock = false`. The five older `clock_*` entry points are deprecated shims rather than removals.
- *(core)* [**breaking**] Delete the convention-only traits from common.rs - ([61cedf4](https://github.com/lukexor/tetanes/commit/61cedf42a12cfc94537d523fb21d63e40ecba8ee))
**BREAKING**: the `Clock`, `Reset`, `Regional`, `Sample` and `Sram` traits are gone, and the prelude drops them. `clock`, `reset`, `region`, `set_region`, `output`, `save` and `load` are inherent methods on each component and forward exactly as before, so a call like `deck.cpu_mut().clock()` is unchanged - only the trait import goes away.
- *(core)* [**breaking**] Delete the pre-page-table memory path - ([9ca8ae6](https://github.com/lukexor/tetanes/commit/9ca8ae64e1c69b267a14621bb0cecb6a1a1ad85a))
**BREAKING**: `mapper::Banks`, `mapper::BankAccess`, `ppu::CIRam` and the `mem` module are gone. `mem::Memory<D>` is now `memory::Buffer<D>`, and `memory::Memory` is the page-table address space. The `Cart::prg_rom` and `Cart::chr_rom` fields become the `Cart::memory` arena, with `prg_rom()` and `chr_rom()` accessors returning the unpadded bytes. `Ppu::ciram` is gone - nametables are page entries. `Map`'s read hooks lose their `_hook` suffix: `prg_read`, `prg_peek`, `chr_read`, `chr_peek`.
- *(ppu)* [**breaking**] Hold the PPU registers as fields, not structs - ([145a954](https://github.com/lukexor/tetanes/commit/145a95453b8111839df58840df0ce0529385ea09))
**BREAKING**: `ppu::ctrl::Ctrl`, `ppu::mask::Mask` and `ppu::status::Status` are gone; read the `ctrl_*`, `mask_*` and `status_*` fields on `Ppu` instead.
- *(ui)* Follow the debugger accessors, and stop building one to discard it - ([2606f3e](https://github.com/lukexor/tetanes/commit/2606f3e33246a4e65c6f79606fcb1c02344a8758))


### 📚 Documentation

- *(core)* Describe the code as it stands, not its history - ([5a5b65b](https://github.com/lukexor/tetanes/commit/5a5b65bddb1a806d113bfa48683f4000a47d9176))

- Correct the supported-mapper table's counts, VRC4f and percentages - ([ebcc66c](https://github.com/lukexor/tetanes/commit/ebcc66c4277ee9866dee457fcf1491804f38de8a))
- Correct stale facts in CLAUDE.md, the mapper docs and the README table - ([b702137](https://github.com/lukexor/tetanes/commit/b70213730005ffcf5e91b3bc073a1cfe8869ec67))
- Fix stale references and drop history from the branch's comments - ([97a2850](https://github.com/lukexor/tetanes/commit/97a2850fc67cdd2fdec4a43e16c7519cb1728b7d))

### ⚡ Performance

- *(core)* [**breaking**] Keep the cart's ROM out of save states - ([12156e5](https://github.com/lukexor/tetanes/commit/12156e56b69a12774b37e06ad45772cbf03ed1da))
**BREAKING**: save states and rewind snapshots no longer carry the cart's ROM, so a state can only be applied to the game it came from. `Cpu::load` and `ControlDeck::load_cpu` are fallible, returning `cpu::StateMismatch` when the state does not belong to the loaded cart.
- *(rewind)* Re-render rewound frames instead of storing them - ([1ba7f48](https://github.com/lukexor/tetanes/commit/1ba7f48a7f3b8a8f2dc567cab4c9809ef0cbe8a4))


### ⚙️ Miscellaneous Tasks


- Clear the must_use, const fn and rustdoc warnings - ([5ef3404](https://github.com/lukexor/tetanes/commit/5ef3404c090e5ce564f5a08dd888bc4732060389))
- Fixed cd - ([0022029](https://github.com/lukexor/tetanes/commit/002202939ed2ed381d8415040fdea4d113dbabc3))


## [0.14.2](https://github.com/lukexor/tetanes/compare/0.14.1..0.14.2) - 2026-06-11

### 🐛 Bug Fixes

- *(input)* Track gamepad event ownership for UI consumption - ([b1d48e2](https://github.com/lukexor/tetanes/commit/b1d48e2b59e5f4cbe920c3edf4630a0681e3e63a))
- *(keybinds)* Dismiss the Set Keybind dialog on capture - ([80e50cc](https://github.com/lukexor/tetanes/commit/80e50ccf14405aef29b644d98f26271276a8cf41))

- Fixed ppu viewer - ([99d823e](https://github.com/lukexor/tetanes/commit/99d823e821ea014958124c137b7c1909cc2005f6))

### ⚙️ Miscellaneous Tasks


- Updated deps - ([7c66287](https://github.com/lukexor/tetanes/commit/7c6628786cc3d6254b498564592dc7c6f63976c1))
- Clarify artifact names - ([db285fe](https://github.com/lukexor/tetanes/commit/db285fee0e31fd5a4c3a66ff1c84fa0d25f49666))
- Fix release flags - ([e9f84d9](https://github.com/lukexor/tetanes/commit/e9f84d96ae42f0553427ed0beb5e22c558782a46))
- Fix web build - ([d1326a0](https://github.com/lukexor/tetanes/commit/d1326a0bc0e3f0eefa8e18f34e6b1602b72fdf06))
- Fixed build-artifacts - ([b51d392](https://github.com/lukexor/tetanes/commit/b51d39241aa701e3f6b3638ddaef71dabaeaa9cc))


## [0.14.1](https://github.com/lukexor/tetanes/compare/0.13.0..0.14.1) - 2026-04-20

### 🐛 Bug Fixes


- Fixed missing debug cfg guards - ([2b64734](https://github.com/lukexor/tetanes/commit/2b647342356cd6ae48b38e28427af47ef62e2186))

### 🎨 Styling


- Fixed formatting - ([d7e37de](https://github.com/lukexor/tetanes/commit/d7e37de56a47b475a01b259b9988e1574e75b33e))
- Fixed nightly lints - ([801bb3c](https://github.com/lukexor/tetanes/commit/801bb3c95a95a7f98efb5a993f2efe7061daf00b))

### ⚙️ Miscellaneous Tasks


- Update packages - ([439af37](https://github.com/lukexor/tetanes/commit/439af377f93c0fb8af1353d1802da6ab5b8c407d))


## [0.13.0](https://github.com/lukexor/tetanes/compare/0.12.2..0.13.0) - 2026-02-14

### 🐛 Bug Fixes


- Change cycle to u32 to improve 32-bit platforms like wasm - ([86f597c](https://github.com/lukexor/tetanes/commit/86f597c3c1422040e8f98ac4dfb29f3a2ffdc81f))
- Add hours and minutes to run time - ([4b5f6e6](https://github.com/lukexor/tetanes/commit/4b5f6e6fcec20e053e2ca736e1e4eec09d35803f))
- Fixed closing secondary windows - ([81b0e81](https://github.com/lukexor/tetanes/commit/81b0e81bae07d6dd6b459fbbb79550aa45c1e7b1))
- Fixed linux link spelling and small html loader issue - ([637385d](https://github.com/lukexor/tetanes/commit/637385d7ccbb157204bd3d90a311abc8d438a60e))

### ⚡ Performance


- Cpu opcode refactor - ([8916097](https://github.com/lukexor/tetanes/commit/8916097c39ee18828d9fd7bf70185a19eaf8e098))

### 🎨 Styling


- Fix nightly lints - ([40cd6e4](https://github.com/lukexor/tetanes/commit/40cd6e4520a1915f4b18537e14b160d11c4eda36))

### ⚙️ Miscellaneous Tasks


- Updated deps - ([ccb7463](https://github.com/lukexor/tetanes/commit/ccb7463c98be1e35fe7e6a47c2df9d76796ee349))
- Update deps - ([782dc21](https://github.com/lukexor/tetanes/commit/782dc213f25f34cc47af0c2f71cdf9bfd44ae28b))
- Try to shore up CD builds/uploads - ([96d3193](https://github.com/lukexor/tetanes/commit/96d3193aebefded818cff7bf6bd00bade1341a7f))


## [0.12.2](https://github.com/lukexor/tetanes/compare/0.12.1..0.12.2) - 2025-04-05

### ⛰️  Features


- Recent rom enhancements. closes #391 - ([d70ca9b](https://github.com/lukexor/tetanes/commit/d70ca9bee97444d72af2442ceaf750b6cc03fb4e))
- Add don't show again checkbox to update window. closes #390 - ([5cb1186](https://github.com/lukexor/tetanes/commit/5cb1186a0cd1d0016197f21bf89ad7d44339a94e))

### 🐛 Bug Fixes


- Fixed ctrlc handling - ([131aa18](https://github.com/lukexor/tetanes/commit/131aa1879dd9d5594a66a4f2ce054bfa7674969d))
- Revert input serialization change, as it broke run-ahead - ([6489c57](https://github.com/lukexor/tetanes/commit/6489c579c738f88068423affb3833edd9105e523))
- Fix controls in index - ([567137b](https://github.com/lukexor/tetanes/commit/567137b5418525ec51dd63a50b23230b93a9f952))
- Removed extra touch scaling - ([44f41db](https://github.com/lukexor/tetanes/commit/44f41db0e83fcca49cd472115b5def9417aa6fc4))
- Removed download button for Mobile - ([035362a](https://github.com/lukexor/tetanes/commit/035362a21571782865c3fc4c7609d9f027a52a05))
- Fix touch events - ([1a8d3da](https://github.com/lukexor/tetanes/commit/1a8d3dad5243bb31858575e99e6961c33a2521d4))
- Fixed some configuration/repaint issues - ([8eb07da](https://github.com/lukexor/tetanes/commit/8eb07da1dbc53c7c2cebfe7b206dbd17ee98b1f5))
- Basic cpu error recovery options - ([c60d8d1](https://github.com/lukexor/tetanes/commit/c60d8d1d02dde9e3383849e1af43111f26db29c7))
- Remove color emojis from window titles. closes #410 - ([b149648](https://github.com/lukexor/tetanes/commit/b149648649c875df3303f6208e7de31995e2143b))
- Fix ctrl-c handling while file dialog is open - ([cb006f2](https://github.com/lukexor/tetanes/commit/cb006f2846e302e7498749fc8f079c7bce7b5739))
- Show warning if no audio device on startup. closes #388 - ([b0625e5](https://github.com/lukexor/tetanes/commit/b0625e5ccac22c0114bf19981549c9da1b5f2cab))
- Handle ctrl-c. closes #386 - ([817ee58](https://github.com/lukexor/tetanes/commit/817ee5843a1b8da8676555a52ef2a9a8489477ec))

### 🚜 Refactor


- Changed input serializing - ([ad37b47](https://github.com/lukexor/tetanes/commit/ad37b47ab07a54597eeb91b95fb524a0ea6b4e43))
- Cleaned up Memory struct - ([7cb31fb](https://github.com/lukexor/tetanes/commit/7cb31fb3878ee4e7e9b4ca9eabe123d570cc3176))

### 📚 Documentation


- Fix urls - ([8136c42](https://github.com/lukexor/tetanes/commit/8136c42bdab474e17ceda78819225349a3f1c520))
- Ensure features display in docs.rs - ([f58b31c](https://github.com/lukexor/tetanes/commit/f58b31cc9d27f0187d759796c64e34ccea3f784a))
- Remove custom docs.rs metadata - ([201b3bc](https://github.com/lukexor/tetanes/commit/201b3bc4f2ccddbb7b737fced5fa8ed67fac5d25))

### ⚡ Performance


- Re-enable puffin_egui with patched versions - ([24ee0cc](https://github.com/lukexor/tetanes/commit/24ee0cc6717442fdebead0f075994ab35cb382da))

### 🎨 Styling


- Updated loading for tetanes-web - ([02b7a24](https://github.com/lukexor/tetanes/commit/02b7a2439afb379a577408f586a313fac11a4c36))
- Some small cleanup - ([4757228](https://github.com/lukexor/tetanes/commit/4757228455fc1e9093ce1a6436fe48e8156df918))
- Warn if surface format isn't supported, add test gamma png - ([9a03731](https://github.com/lukexor/tetanes/commit/9a0373154d8527c5051e59e9748d2d6249b91288))

### ⚙️ Miscellaneous Tasks


- Updated dependencies - ([6683613](https://github.com/lukexor/tetanes/commit/66836130cbd3c2409ed25b2af7292ddec8efa032))
- Reduce dependencies - ([b16fcd3](https://github.com/lukexor/tetanes/commit/b16fcd353f7bc3233030c49243ddf1f65c80778e))
- Zip windows installer - ([ccfb7f4](https://github.com/lukexor/tetanes/commit/ccfb7f42184aabda574c783e46b82e9cfb4dd6e6))
- Updated deps - ([828b770](https://github.com/lukexor/tetanes/commit/828b770071cd9a5e54967573abef9d31888017bc))
- Add versions to artifacts - ([a29241f](https://github.com/lukexor/tetanes/commit/a29241f2508972bc998519ec0bdf11041e5c22ba))


## [0.12.1](https://github.com/lukexor/tetanes/compare/0.12.0..0.12.1) - 2025-03-13

### ⛰️  Features


- Added shortcuts for shaders and ppu warmup flag - ([408b122](https://github.com/lukexor/tetanes/commit/408b122ed98f7edb7a26085fb921aa006bde7091))

### 📚 Documentation


- Fixed cargo doc url - ([782f7c5](https://github.com/lukexor/tetanes/commit/782f7c51b68c5fb52b483a3f151bd3db227286a9))
- Updated changelog and readmes - ([a4a3e8c](https://github.com/lukexor/tetanes/commit/a4a3e8c0775a7261b91f4238756ac5a20d2c4b48))

### ⚙️ Miscellaneous Tasks


- Fix/update ci, docs, and fixed nightly issue with tetanes-core - ([a6150ba](https://github.com/lukexor/tetanes/commit/a6150bad6703bbc661d7d5c8b63f5a6d47991868))


<!-- markdownlint-disable-file no-duplicate-heading no-multiple-blanks line-length -->

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.12.0](https://github.com/lukexor/tetanes/compare/tetanes-v0.11.0..tetanes-v0.12.0) - 2025-03-12

### ⛰️  Features


- Jalecoss88006 - ([406777a](https://github.com/lukexor/tetanes/commit/406777abad8d61490aae2a33e2e71fc617db3f55))
- Namco163 - ([89d7fb4](https://github.com/lukexor/tetanes/commit/89d7fb4617bf844ad2090cd92f0e92cda9cc91fc))
- Added sunsoft/fme-7 - ([303dad8](https://github.com/lukexor/tetanes/commit/303dad85d0a6586a88b7067f2070c5ac9e4da6e4))
- Added nina003/nina006 - ([29503c3](https://github.com/lukexor/tetanes/commit/29503c3efc81fb3110eef63e9666de1e0c912015))
- Added dxrom ([#340](https://github.com/lukexor/tetanes/issues/340)) - ([906af59](https://github.com/lukexor/tetanes/commit/906af59038e95874dda254e02998030c913d8c61))
- Ppu-viewer ([#339](https://github.com/lukexor/tetanes/issues/339)) - ([fce7d89](https://github.com/lukexor/tetanes/commit/fce7d89f78148e9a367d47122eef7e6e8fe45b34))
- Bandai mappers 016, 153, 157, 159 ([#335](https://github.com/lukexor/tetanes/issues/335)) - ([f555ea4](https://github.com/lukexor/tetanes/commit/f555ea48d0273bc9d41b998926d451398acbb73c))
- Allow exporting save states in web ([#311](https://github.com/lukexor/tetanes/issues/311)) - ([627bbec](https://github.com/lukexor/tetanes/commit/627bbece49739ff479e69ba9e83df828c4d4a633))
- Add a debug build label - ([46b3d94](https://github.com/lukexor/tetanes/commit/46b3d94e5fd24900a95554a295257f0891ac1c53))
- Add test panic debug button - ([3866efa](https://github.com/lukexor/tetanes/commit/3866efab39ced8f3431ee27d24962a55397a9f07))
- Added screen reader/accesskit support - ([5fd1a73](https://github.com/lukexor/tetanes/commit/5fd1a73f112f74a6c0a81e722485842dd37e0a38))
- Added ui setting/debug windows - ([db8b122](https://github.com/lukexor/tetanes/commit/db8b122af6c5a52ad23ed89ffd6f2feb35515603))
- Enable webgpu for browsers that support it. closes #297 ([#298](https://github.com/lukexor/tetanes/issues/298)) - ([a6bde61](https://github.com/lukexor/tetanes/commit/a6bde619454bf8d77f98d462d89eccea4b0e42fc))

### 🐛 Bug Fixes


- Fixed several issues - ([60fcd90](https://github.com/lukexor/tetanes/commit/60fcd90e740833e94deb98896a17a51fcda38998))
- Fix cycle overflow - ([a4e1f05](https://github.com/lukexor/tetanes/commit/a4e1f058c6e899e9fd11578bfb40a36d6ea1980e))
- Add temporary webgpu flag - ([179e868](https://github.com/lukexor/tetanes/commit/179e868c9e1cee92df1d0568b60403c2df7579cb))
- Temporary wasm fix for check-cfg - ([30c6a61](https://github.com/lukexor/tetanes/commit/30c6a61c0d562f875a0d979ad655e199d7c7019a))
- Fix tetanes-core compiling on stable. closes #360 - ([adc5673](https://github.com/lukexor/tetanes/commit/adc5673a3ed5d80aff339c3ab6d95013fcb2d715))
- Fixed deny.toml - ([2c1f186](https://github.com/lukexor/tetanes/commit/2c1f18603f043c2dcb17db8fa8958ea1cbfd88d4))
- Fixed bank size check - ([c84c012](https://github.com/lukexor/tetanes/commit/c84c012c310ad466c5167b94f0228f5a482dec43))
- Fixed wasm - ([bd27814](https://github.com/lukexor/tetanes/commit/bd278140bcc7e7d433917f14e99038f2e6453027))
- Fixed video frame size - ([153094d](https://github.com/lukexor/tetanes/commit/153094d81d444376b112224409544375588c4f97))
- Fix scroll issues - ([218d786](https://github.com/lukexor/tetanes/commit/218d7860421eb4cfc4d7b833132f4c476935777a))
- Fixed increasing scale on web - ([8c4265e](https://github.com/lukexor/tetanes/commit/8c4265e10fc8b62cd7dcaa8a828fed1a07100a9f))
- Fixed shortcut text - ([cb73c21](https://github.com/lukexor/tetanes/commit/cb73c216936ad49dca4e2595485df4ccea957eaa))
- Fixed joypad keybinds and some UI styling - ([bc2f093](https://github.com/lukexor/tetanes/commit/bc2f093b4d02c54744f791f336a102424a7e5af1))
- Enable puffin on wasm - ([0b6f794](https://github.com/lukexor/tetanes/commit/0b6f79429c5d2a642c0ef6301bbcc9818973a234))
- Fix window theme - ([e3c42c7](https://github.com/lukexor/tetanes/commit/e3c42c7720f558c7348e2b82b3573d4748158850))
- Fixed window aspect ratio - ([17db5c8](https://github.com/lukexor/tetanes/commit/17db5c8a037ab3aefab560bca67545964069658f))
- Don't log/error when sending frames while paused - ([50825f8](https://github.com/lukexor/tetanes/commit/50825f82e9f04418fdefd56707ef2ec50cddd5ed))
- Fixed pause state when loading replay - ([d743b31](https://github.com/lukexor/tetanes/commit/d743b31c190cd93e42e3ab78b497e59bcc4ade88))
- Fixed roms path to default to current directory, if valid, and canonicalize - ([e00273f](https://github.com/lukexor/tetanes/commit/e00273f740f7fc095bc02c7ce6d0ba132a14c9bc))
- Ensure pixel brightness is using the same palette - ([ad2f873](https://github.com/lukexor/tetanes/commit/ad2f873f5652016b96317c000b4abbe0e35de421))
- Move some calculations to vertex shader that don't depend on v_uv - ([a6f262d](https://github.com/lukexor/tetanes/commit/a6f262db5d83950e86e0ec78bb74fc63e5c2bf85))
- Fixed logging location - ([ff36033](https://github.com/lukexor/tetanes/commit/ff36033d7bbbf64924d97d6e9a88dcf4db7dc60c))
- Fixed issue with lower end platforms not supporting larger texture dimensions - ([ef214db](https://github.com/lukexor/tetanes/commit/ef214dbc2f2eee016b7abdb0c2b0ee1858381ee4))
- Fix window resizing while handling zoom changes - ([6b3f690](https://github.com/lukexor/tetanes/commit/6b3f690b8ec21b907d353a7cad8561217e8d9dcf))

### 🚜 Refactor


- [**breaking**] Split mapper traits - ([3e4a372](https://github.com/lukexor/tetanes/commit/3e4a372dfdc4295851c93cca96044f84645ae14e))
- Removed egui-wgpu and egui-winit dependencies. ([#315](https://github.com/lukexor/tetanes/issues/315)) - ([b3d4e2c](https://github.com/lukexor/tetanes/commit/b3d4e2c70c6ee4cfa9aaf53a11c1ae802610ff99))
- Platform/ui cleanup - ([39f66e6](https://github.com/lukexor/tetanes/commit/39f66e6e912f9c95cf9c458cd072e5e041af09e3))
- Moved around platform code to condense it - ([0f18928](https://github.com/lukexor/tetanes/commit/0f18928b8f8ed031cac7a170557c0296916c99bc))
- Prefer deferred viewports ([#306](https://github.com/lukexor/tetanes/issues/306)) - ([e1e60d1](https://github.com/lukexor/tetanes/commit/e1e60d19599ab883cbb034047519e6eb831d6c6c))

### 📚 Documentation


- Extra cpu comments - ([80f3366](https://github.com/lukexor/tetanes/commit/80f3366e3fab1257201ab0d9af673c4318edabef))

### ⚡ Performance


- Restore sprite presence check, ~2% gain - ([c6d353a](https://github.com/lukexor/tetanes/commit/c6d353a8fc12b506656a8cd70561ef1830ba9284))
- More perf and added flamegraph - ([31edf0c](https://github.com/lukexor/tetanes/commit/31edf0c63bcc30867f0049a231e7d366db4bde8d))
- Performance tweaks - ([d9a3019](https://github.com/lukexor/tetanes/commit/d9a3019ec0c0014d8850158d38c27289dc885020))

### 🎨 Styling


- Fix lints - ([bc9f6bc](https://github.com/lukexor/tetanes/commit/bc9f6bc293d413cf780a2aa0253ad7d64951d193))
- Slight cleanup - ([63e31a9](https://github.com/lukexor/tetanes/commit/63e31a9755266bec88d5c79e064506999f03aea2))
- Fixed format - ([d62ea28](https://github.com/lukexor/tetanes/commit/d62ea285cb5fe73ac41e7364f0ca3f32281a0e88))

### ⚙️ Miscellaneous Tasks


- Update deps - ([5b077c0](https://github.com/lukexor/tetanes/commit/5b077c01b1e68a60d3e295fe108732a3b8abbbd6))
- Bumped version - ([28fa93f](https://github.com/lukexor/tetanes/commit/28fa93f226447fd409b5d3846cd0f7e14a793f83))
- Update deps - ([509dbd4](https://github.com/lukexor/tetanes/commit/509dbd48a34cd6a360da0fba3786ed73445381fc))
- Fix ci - ([da64229](https://github.com/lukexor/tetanes/commit/da64229966295d85b0f62b0e3827d76767116602))
- Fix deny.toml - ([64a2401](https://github.com/lukexor/tetanes/commit/64a24010c72926c555ae74ffb4f1acb2c0aefffb))
- Updated deps - ([906c877](https://github.com/lukexor/tetanes/commit/906c877700d551fd74e0545e03f544ea2255823f))
- Updated deps - ([825719e](https://github.com/lukexor/tetanes/commit/825719e7f56ef6263f22a6da82d31f02d05af570))
- Updated deps - ([4712d6d](https://github.com/lukexor/tetanes/commit/4712d6d6de3ce7eccec8f1971fcb0f2411f91e3d))
- Restore nightly ci - ([eb2a2c5](https://github.com/lukexor/tetanes/commit/eb2a2c58ecd802810709f5e367253857d51a47d0))
- Update dependencies - ([4947a8c](https://github.com/lukexor/tetanes/commit/4947a8cf6883eda0b0c55fcd7bcf98cf8fd7dee9))
- Remove puffin_egui reference in wasm - ([16845f3](https://github.com/lukexor/tetanes/commit/16845f39e28c816c847a9d403dbedde38c815c1d))
- More dependency cleanup - ([1971e4f](https://github.com/lukexor/tetanes/commit/1971e4f2c5aaf6f8a2d6ce2a03c978362d44afe1))
- Clean up dependencies - ([254fe54](https://github.com/lukexor/tetanes/commit/254fe543293b0c96c78ce25bdaeef2f250a9fb14))
- Remove auto-assign from triage - ([9a2804b](https://github.com/lukexor/tetanes/commit/9a2804b94b1a412214159495d2e6410a63555572))
- Restrict homebrew cd to .rb files - ([3c1e390](https://github.com/lukexor/tetanes/commit/3c1e3907d7477dbe9f6953d9b8b9b0aeb1ef5966))
- Fix update homebrew formula runs-on - ([9e66a07](https://github.com/lukexor/tetanes/commit/9e66a073fa1ef9e276a2ca85ccc4e4281b50e7bc))
- Fix cd upload - ([892d184](https://github.com/lukexor/tetanes/commit/892d184cc25ca7903cb4a5f7372f47e722866125))
- Restore RELEASE_PLZ_TOKEN - ([18de294](https://github.com/lukexor/tetanes/commit/18de2946b82a44efdba96e5918eba381ad3a1a75))
- Remove need for RELEASE_PLZ_TOKEN - ([b6c8478](https://github.com/lukexor/tetanes/commit/b6c84780123ca5d9dfc841e2a3e6266b7d3cc4b9))
- Try to fix release cd - ([c7d5f51](https://github.com/lukexor/tetanes/commit/c7d5f514a84bd3b728686893e3211b63ec21a9c9))

## [0.11.0](https://github.com/lukexor/tetanes/compare/tetanes-v0.10.0..tetanes-v0.11.0) - 2024-06-12

### ⛰️  Features


- Shader support with crt-easymode ([#285](https://github.com/lukexor/tetanes/pull/285)) - ([e5042ef](https://github.com/lukexor/tetanes/commit/e5042efd45642ac2a13d7ac695bba1cce77c69c9))
- Auto-save cfg at a set interval ([#279](https://github.com/lukexor/tetanes/pull/279)) - ([e6941d8](https://github.com/lukexor/tetanes/commit/e6941d8e47c73910cf99c5ae9d52e9d5f4b7bade))
- Add UI persistence. closes [#257](https://github.com/lukexor/tetanes/pull/257) ([#277](https://github.com/lukexor/tetanes/pull/277)) - ([4c861f7](https://github.com/lukexor/tetanes/commit/4c861f7f59d99ee536e135a238ae3b621178bd08))
- Added config and save/sram state persistence to web ([#274](https://github.com/lukexor/tetanes/pull/274)) - ([8c7f6df](https://github.com/lukexor/tetanes/commit/8c7f6df4a8894b544da1c6480659ee26ea28f342))
- Added always on top option. enabled shortcut for embed viewports - ([489f61e](https://github.com/lukexor/tetanes/commit/489f61ef668094fa8e685a592cad0ec8b46d1c38))
- Added data man demo and changed name of nebs n' debs to demo - ([d7d2bae](https://github.com/lukexor/tetanes/commit/d7d2bae10da45239cf3e8142a00e893dd95fdc23))
- Added mapper 11 - ([03d2074](https://github.com/lukexor/tetanes/commit/03d2074d3d58fcf652fecb9d77f4e96e8c007aae))

### 🐛 Bug Fixes


- Fixed a number of issues caused by the crt-shader PR - ([8c31927](https://github.com/lukexor/tetanes/commit/8c31927ee332d0593402b7c6b632dbcafe4fa964))
- Ntsc tweaks - ([3042fa7](https://github.com/lukexor/tetanes/commit/3042fa7b928faf69e10040b4eb981a4c4f8f3ce3))
- Fixed some frame clocking issues - ([80ef7b5](https://github.com/lukexor/tetanes/commit/80ef7b50df3ea00500df70f86904d0a3cfcfdb53))
- Fixed blocking checking for updates on start - ([f48c634](https://github.com/lukexor/tetanes/commit/f48c63445bf2f2be224c7632781101c9a4075dbe))
- Revert rfd features back - ([30cec26](https://github.com/lukexor/tetanes/commit/30cec26fd44d284e124e33422d2cbcccd5d0814a))
- Fixed Data Man url - ([882004a](https://github.com/lukexor/tetanes/commit/882004ac9f44aa0c51ca88bf99552f9187fad8e9))
- Cleaned up pausing, parking, and control flow. Closes [#251](https://github.com/lukexor/tetanes/pull/251) - ([72cf88a](https://github.com/lukexor/tetanes/commit/72cf88ac6991953222bd3dd1d395f7f9035c98ef))
- Remove unfocused/occluded pausing for now until a less error-prone cross-platform solution can be designed - ([a5549e6](https://github.com/lukexor/tetanes/commit/a5549e6f026d201e9e6c7f0acfc56ee734c85a95))
- Remove bold from controls - ([0cfa0e9](https://github.com/lukexor/tetanes/commit/0cfa0e9edaad86b7566763ef8444649bef462af1))
- Fix excess redraw requests - ([caf88c0](https://github.com/lukexor/tetanes/commit/caf88c002fb8f18072e5fad95c967dd79f09afff))
- Fixed wasm resizing to be restricted by browser viewport ([#243](https://github.com/lukexor/tetanes/pull/243)) - ([b59d4c9](https://github.com/lukexor/tetanes/commit/b59d4c906fbd41d95e21e58bffc28074028947c4))
- Disable rewind when low on memory. clear rewind memory when disabled - ([4d5e1c4](https://github.com/lukexor/tetanes/commit/4d5e1c4dbe43cceb9ab8d4c33ca832830b2d31d8))
- Remove redrawing every clock - ([8cea6c1](https://github.com/lukexor/tetanes/commit/8cea6c14718dfd564b1f8ec9e60fc57b2d0602d0))
- Fixed web build relative urls - ([1423bdb](https://github.com/lukexor/tetanes/commit/1423bdb75766da2d656d24a6075ee38d36002ec9))
- Fixed a number of issues with loading roms and unintentionally blocking wasm - ([e257575](https://github.com/lukexor/tetanes/commit/e257575c24cde809d156ae6451575ec7cfd70aad))
- Fix clock timing on web. closes [#234](https://github.com/lukexor/tetanes/pull/234) - ([57d323d](https://github.com/lukexor/tetanes/commit/57d323d44408269b1c72932baa4b3b534e69f70d))
- Fix frame stats when toggled via menu. closes [#233](https://github.com/lukexor/tetanes/pull/233) - ([347066b](https://github.com/lukexor/tetanes/commit/347066b8f4000dcd88e3a76e8b948b55198ecceb))
- Add scrolling to lists - ([62ff074](https://github.com/lukexor/tetanes/commit/62ff0745a846cc8aed910244448becd98f155abf))
- Fix changing slider/drag values - ([8580135](https://github.com/lukexor/tetanes/commit/8580135f6e1e14a84214ca24efd57dbaf7595997))

### 🚜 Refactor


- Removed a number of panic cases and cleaned up platform checks - ([bdb71a9](https://github.com/lukexor/tetanes/commit/bdb71a96792778cb0ad6bedf44e0ef5cbfa703e4))
- Frame timing cleanup - ([1e920fd](https://github.com/lukexor/tetanes/commit/1e920fdd4ca56010ebe380152c817025a1b4c127))
- Some initialization error handling cleanup - ([507d9a0](https://github.com/lukexor/tetanes/commit/507d9a04c439081afc585761311082b0069c7111))
- Small gui cleanup - ([880e9ee](https://github.com/lukexor/tetanes/commit/880e9ee4b33d8b12924598e688f01b5e79289590))

### 📚 Documentation


- Fixed docs and changelog - ([4c7a694](https://github.com/lukexor/tetanes/commit/4c7a6949e52b6734fd6a78f6d9567c70e12b3ae4))

### ⚙️ Miscellaneous Tasks


- Split out web build so it can run on any platform - ([dcaec14](https://github.com/lukexor/tetanes/commit/dcaec14828288d758c713861a7aef6c03e4da47b))
- Upgrade ringbuf - ([5d7abe2](https://github.com/lukexor/tetanes/commit/5d7abe291493f43b14a0239157dfed930db17d6c))


## [0.10.0](https://github.com/lukexor/tetanes/compare/tetanes-v0.9.0..tetanes-v0.10.0) - 2024-05-16

### ⛰️  Features

- *(mapper)* Added Vrc6 mapper - ([fd2075d](https://github.com/lukexor/tetanes/commit/fd2075d98c7b4ef8643e5ea433c936201e414a04))

- Added controller support - ([7550bce](https://github.com/lukexor/tetanes/commit/7550bce09738cbfc5360c08e8323e70e68d0eb54))
- Initial re-structure of painter and viewports - ([5feabbe](https://github.com/lukexor/tetanes/commit/5feabbe197e59a9999960b40c2f069f7527eb421))
- Perf stats and ui cleanup - ([8d7d0d4](https://github.com/lukexor/tetanes/commit/8d7d0d482958d63d3b2c853dc01bf81f7bf54b84))
- Switched to lazy APU catch-up - ([4a95de3](https://github.com/lukexor/tetanes/commit/4a95de3e1eb364ac13e189b321d4cbe480e67da3))
- Add headless options, run_ahead methods, audio fixes, and performance improvements - ([a1a1b9b](https://github.com/lukexor/tetanes/commit/a1a1b9bae19530dfc4592a33cfb318f8d5e0df75))
- Added run-ahead feature - ([3349045](https://github.com/lukexor/tetanes/commit/3349045adce0ecdf9c38f0ccd41ddcbd72c9f7a8))
- Add cycle-accurate feature - ([6d0db9f](https://github.com/lukexor/tetanes/commit/6d0db9f1c0a5b1b7b83ab3c29b055b2addbad40f))
- Added rewind - ([4cc7b65](https://github.com/lukexor/tetanes/commit/4cc7b657b085666b5500c0f0c6f2eabcb7cdabd2))

### 🐛 Bug Fixes

- *(ppu)* Fixed oam read stomping on sprite0's y-byte - ([dc51191](https://github.com/lukexor/tetanes/commit/dc511914a14d5ccf2071022981a3126b9ff47b40))
- *(wasm)* Overhauled wasm build - ([2892587](https://github.com/lukexor/tetanes/commit/28925874661988423acab72be73b6ffb405924ee))

- Revert frame buffer back to u16 to fix emphasis - ([bc7f5fa](https://github.com/lukexor/tetanes/commit/bc7f5fa741a93877087e3b6f71c7ecfdacc06637))
- Made ppu warm optional, default to false - ([1693681](https://github.com/lukexor/tetanes/commit/16936817a5bd1278c835eedf6fa63d410f047c2a))
- Revert 240pee rename - ([f82f763](https://github.com/lukexor/tetanes/commit/f82f76397ea7e00afe171235e776207ed8b10c2b))
- Fixed 240pee test rom path - ([77f9702](https://github.com/lukexor/tetanes/commit/77f9702f0c2ff6caa073cdbbcf4816614daf8675))
- Fixed saving config - ([361447f](https://github.com/lukexor/tetanes/commit/361447fc1bc178498a23c2464c3f0fe353e5c165))
- Fixed setting APU sample_rate - ([ed52eb7](https://github.com/lukexor/tetanes/commit/ed52eb78d3b2cfb921622c19760d87fe72b1189e))
- Fixed selecting audio sample rate - ([24d6bfc](https://github.com/lukexor/tetanes/commit/24d6bfc78d5ce2021fcea7edbf53a9f2af3f74e9))
- Disabled webgpu since it panics on a double borrow currently - ([c93e7ad](https://github.com/lukexor/tetanes/commit/c93e7adbd2dd5ad3ba8c7fef5f60f874ccf839da))
- Remove toggling vsync and fixed wasm frame rate - ([f937396](https://github.com/lukexor/tetanes/commit/f9373964e5f91c5dc75b7bbd93c456f7253eae8d))
- Some timing and ui fixes - ([fe9d123](https://github.com/lukexor/tetanes/commit/fe9d1232df8294445d60db6ccc448f71df489d44))
- Fixed exrom irq - ([7cc2540](https://github.com/lukexor/tetanes/commit/7cc254034f40c76af6a5c444895afc34e1509e46))
- Removed unused revision - ([4376c9a](https://github.com/lukexor/tetanes/commit/4376c9a1396186dbfcd6a70f8c5d77940eb3f0b8))
- Cleaned up mappers - ([22c97e2](https://github.com/lukexor/tetanes/commit/22c97e228c8afb521be25c7a45eab5bb8b8e83cd))
- Documentation and ui updates - ([38fc88f](https://github.com/lukexor/tetanes/commit/38fc88f873bf2b5b27f0d82bbff82895747581ae))
- Fixed apu tests - ([6ff1362](https://github.com/lukexor/tetanes/commit/6ff1362a080143632a8384207c82adf9f9d244dc))
- More audio fixes - ([7e0f2f5](https://github.com/lukexor/tetanes/commit/7e0f2f5de552ef0b99a07f08e5bd47deced44df4))
- Fixed mmc5 pulse channels - ([0588103](https://github.com/lukexor/tetanes/commit/05881036c965e8ffb9231f0fd0a1738298e9b869))
- Some fixes for audio channels sounding off - ([46a773d](https://github.com/lukexor/tetanes/commit/46a773d81d86a60c6dded568bb1525fcd868468d))
- Fixed apu region sample_period - ([2a440ca](https://github.com/lukexor/tetanes/commit/2a440caa9d1cb43f9097b0a5c5e60a9ab746fa81))
- Fixed some frame rate performance issues - ([ca304b0](https://github.com/lukexor/tetanes/commit/ca304b05dc762478be54a2d365249bb4e05a8b68))
- Fixed replay and rewind - ([55dc8d7](https://github.com/lukexor/tetanes/commit/55dc8d7e06c3ec9366936d02599739119a8cc6f1))
- Fixed some path and config issues - ([ef60f1b](https://github.com/lukexor/tetanes/commit/ef60f1b9bd3f996e8bcb7435ed9da21f827cd327))
- Fixed some region, configs, and features - ([e5d4f4a](https://github.com/lukexor/tetanes/commit/e5d4f4a21cb96bf0051b8827150f76f1b3a579bc))
- Fixed chr_ram test - ([d24009b](https://github.com/lukexor/tetanes/commit/d24009bab6575a1c74cbd138745f57ad7a2c5cd7))
- Fixed apu linear counter loading - ([76ae795](https://github.com/lukexor/tetanes/commit/76ae7958df948e174cc3d9c1fe1f8ce5d3d7279a))
- Read nes2.0 region header - ([0c70e87](https://github.com/lukexor/tetanes/commit/0c70e87a4edc002e018d01598584c6bab1d0a2ae))
- Fixed chr-rom writing - ([50724a6](https://github.com/lukexor/tetanes/commit/50724a6a485cac0c4d87d941931ef2129cab6d4b))
- Improved PAL support - ([acb4db8](https://github.com/lukexor/tetanes/commit/acb4db8cc79af64c594a0990fd5d80043b2bb5cd))

### 🚜 Refactor

- *(cpu)* Moved DMA values inside CPU - ([7257d18](https://github.com/lukexor/tetanes/commit/7257d18ed2154787e8ad25fa1ea309d5442098c4))

- Various event/UI cleanup - ([bd1f984](https://github.com/lukexor/tetanes/commit/bd1f984ffbc41ca0ff73a80a000670c25d0f3361))
- Config overhaul and keybind menus - ([1fbb4ba](https://github.com/lukexor/tetanes/commit/1fbb4bafc66190b7d406434e12cf0666c3453bac))
- Thread local irq - ([cc9cbea](https://github.com/lukexor/tetanes/commit/cc9cbea644acf745ed5d99e2f80a92271c8d8d63))
- Various cleanup - ([889e41f](https://github.com/lukexor/tetanes/commit/889e41fb91f4db51f2269be7ce51d290fba48cca))
- Some audio cleanup - ([6eeff9e](https://github.com/lukexor/tetanes/commit/6eeff9e33a606869f46b29212dd06da18be26ab7))
- Major config overhaul - ([34076be](https://github.com/lukexor/tetanes/commit/34076be0266d3c3838630b57aa705371e9460c2d))
- Major platform and error handling overhaul - ([eb6e546](https://github.com/lukexor/tetanes/commit/eb6e5468ccb9a1d711658d55e6b3f0f84c154ddb))
- Audio mixer overhaul and .raw recording - ([44cc47c](https://github.com/lukexor/tetanes/commit/44cc47c932afb0ba136458fb962cf6ac39e865ac))
- Fixed audio - ([fe26c1b](https://github.com/lukexor/tetanes/commit/fe26c1bbb240ba447cd9487b5f0fb9adead6c2be))
- Clean up some wasm code - ([dd489d3](https://github.com/lukexor/tetanes/commit/dd489d38eca98e180534fe03b4920cc3b5fa4fa3))
- Inlined puffin for now - ([945ff0e](https://github.com/lukexor/tetanes/commit/945ff0e750727717dffab39528e321bf6dc8bc2e))
- Moved audio filtering/decimation to apu - ([4a38d23](https://github.com/lukexor/tetanes/commit/4a38d23df45594def155d1e11ed8869230195580))
- Major module overhaul - ([ca92f51](https://github.com/lukexor/tetanes/commit/ca92f5176855a635cb1244b912030d9c9859f7cd))
- Various updates - ([da213ae](https://github.com/lukexor/tetanes/commit/da213ae36aa0b4763c643d089e390d184d69dc19))
- Cleaned up menus - ([dd9e726](https://github.com/lukexor/tetanes/commit/dd9e726e8e3c9616aa09ff2cebf726462fe96f87))
- Made ram_state consistent - ([81d3bc9](https://github.com/lukexor/tetanes/commit/81d3bc9849c2dd30bca22933c5478b7c787259c7))

### 📚 Documentation


- Updated docs - ([806c078](https://github.com/lukexor/tetanes/commit/806c0789b65644d5a4e7d0365026fcf011d8770b))
- Updated readme - ([16db37d](https://github.com/lukexor/tetanes/commit/16db37d3fc8e1a5507e613e498bf239098e691e4))
- Fixed docs - ([3de4078](https://github.com/lukexor/tetanes/commit/3de40789ba4df94711d5dbf9361857479147e73b))
- Added temporary readme - ([bf0d5db](https://github.com/lukexor/tetanes/commit/bf0d5db99ec0baff09c0e4bdc2c2500d1025080f))
- Fixed README - ([6d48eec](https://github.com/lukexor/tetanes/commit/6d48eec5bb8fb4bfadea5f836776db1f64bbd04a))
- Fix README for real - ([a5fd672](https://github.com/lukexor/tetanes/commit/a5fd672c176c7c6ce52ae75cce656c18c62a221a))
- Fix README - ([05abf3c](https://github.com/lukexor/tetanes/commit/05abf3c89c7003559885c3b40b9d36dd591a9b2b))
- Updated README - ([ffb7b21](https://github.com/lukexor/tetanes/commit/ffb7b2129642d872b968b8017fdd7149e7e71d1d))
- Updated README roadmap - ([0941d86](https://github.com/lukexor/tetanes/commit/0941d863d6bb1a4d5b2347132127c4b350dcebbb))

### ⚡ Performance


- Improved cpu usage - ([e17a901](https://github.com/lukexor/tetanes/commit/e17a901c1a3bc0ce37ff416b19a2ec484234b87f))

### 🧪 Testing


- Fixed test - ([4beb787](https://github.com/lukexor/tetanes/commit/4beb78713c5a71eb3fb31fd293abee535b702184))
- Fixed tests - ([531683d](https://github.com/lukexor/tetanes/commit/531683d24e32ec5ebc17ba54420204c4411b531c))
- Moved tests to tetanes-core - ([3d105ff](https://github.com/lukexor/tetanes/commit/3d105ff5fcc28503844ed6187cf9560361a3f90f))

### ⚙️ Miscellaneous Tasks


- Added linux builds - ([3f9c244](https://github.com/lukexor/tetanes/commit/3f9c244c3b87817d679a91ad9e596bcad79ad498))
- Updated ci for release - ([da465d7](https://github.com/lukexor/tetanes/commit/da465d7f535e02b8526026ca4e443e2a23d58da4))
- Moved lints and added const fns - ([cfe5678](https://github.com/lukexor/tetanes/commit/cfe5678f541a125a742a01fdc157333fb60b3e7e))
- Updated deps and msrv - ([f66b75e](https://github.com/lukexor/tetanes/commit/f66b75ea2be1846c5aa70a4a94616134ebcaabe2))
- Updated deps and msrv - ([01d5f68](https://github.com/lukexor/tetanes/commit/01d5f6877b561c1bc3d5ea1e3b8fed294ee71439))
- Updated tetanes-web dependencies - ([3fe0dba](https://github.com/lukexor/tetanes/commit/3fe0dbaf59d508cddffe1b197e811d3089d22170))
- Updated ci - ([f34a125](https://github.com/lukexor/tetanes/commit/f34a125b98c164566905d9962368fff5bfb346a8))
- Increase MSRV - ([684e771](https://github.com/lukexor/tetanes/commit/684e771a488f1cb88541b62265556b0fc79664a8))
- Refactor workflows - ([41f4bc5](https://github.com/lukexor/tetanes/commit/41f4bc51bdc163704c3b481f72413c77d51a4a59))
- Update Cargo.lock - ([98168f8](https://github.com/lukexor/tetanes/commit/98168f8ef734a7fc5a5ad3592fb76fe07b4d9a62))
- Update license - ([7e84f7f](https://github.com/lukexor/tetanes/commit/7e84f7f38e54d216f5a97fac9af4d9690ed5ea40))
- Add readme badges - ([60c185c](https://github.com/lukexor/tetanes/commit/60c185c61dec39407eee8af5c069ffc456daec52))

## [0.9.0](https://github.com/lukexor/tetanes/compare/v0.8.0..tetanes-v0.9.0) - 2023-10-31

### ⛰️ Features

- Added famicom 4-player support (fixes #78 - ([141e4ed](https://github.com/lukexor/tetanes/commit/141e4ed7b33e93d1cf183be327070d6532a16324))
- Added clock_inspect to Cpu - ([34944e6](https://github.com/lukexor/tetanes/commit/34944e63a4b0c72626c3313d2b849f0fa64a1c62))
- Added `Mapper::empty()` - ([30678c1](https://github.com/lukexor/tetanes/commit/30678c127231614316b3df97d7c95501ae77287c))

### 🐛 Bug Fixes

- *(events)* Fixed toggling menus - ([f30ade8](https://github.com/lukexor/tetanes/commit/f30ade860c3dd5ff995cadd4e409159d7fce9d91))

- Fixed wasm - ([7abd62a](https://github.com/lukexor/tetanes/commit/7abd62ad5a3178b5f77ae6c5c026d336d3237908))
- Fixed warnings - ([f88d760](https://github.com/lukexor/tetanes/commit/f88d760fa4d8c6fd9f532e70ba76f95b54273e5c))
- Fixed a number of bugs - ([5fd85af](https://github.com/lukexor/tetanes/commit/5fd85afd53efb8321f767b98372218eefc6e06a5))
- Fixed default tile attr - ([9002fa8](https://github.com/lukexor/tetanes/commit/9002fa87806fcd56009369bbcd2644400ae7c5a1))
- Fixed exram mode - ([8507984](https://github.com/lukexor/tetanes/commit/85079842d9ffe89b3e8ae61143642e09b3c471e6))
- Fix crosshair changes - ([10d843e](https://github.com/lukexor/tetanes/commit/10d843e78cb04a69ad8d40e334a21268f294861b))
- Fix audio on loading another rom - ([d7cc16c](https://github.com/lukexor/tetanes/commit/d7cc16cf7475f2b8bd632c2fc74a7b3c09447127))
- Improved wasm render performance - ([561be90](https://github.com/lukexor/tetanes/commit/561be907f652a7f4879e943b44274547c0e43172))
- Web audio tweaks - ([5184e11](https://github.com/lukexor/tetanes/commit/5184e11ba6fd104b59668e57744fb03b993483b5))
- Fixed game genie codes - ([0206d6f](https://github.com/lukexor/tetanes/commit/0206d6fd20e5aa66da716eb07c6e077bfe4c5eed))
- Fixed update rate clamping - ([2133b84](https://github.com/lukexor/tetanes/commit/2133b84ba865a0e715fa98129d9d6997540bd3e5))
- Fix resetting sprite presence - ([d219ce0](https://github.com/lukexor/tetanes/commit/d219ce02320573498c84651af1585df08ed0c44e))
- Fixed missing Reset changes - ([808fcac](https://github.com/lukexor/tetanes/commit/808fcac032d3b10731e330ecdcb9c468117a5425))
- Fixed missed clock changes - ([1b5313b](https://github.com/lukexor/tetanes/commit/1b5313bf61115457beb50d919bb1129e54adc7cc))
- Fixed toggling debugger - ([e7bcfc1](https://github.com/lukexor/tetanes/commit/e7bcfc1238fd21f957eed582b92a35e236e9884c))
- Fixed resetting output_buffer - ([0802b2b](https://github.com/lukexor/tetanes/commit/0802b2b35c14f34fc8d3e73f3bd1ce940b4a8f48))
- Fixed confirm quit - ([48d6538](https://github.com/lukexor/tetanes/commit/48d6538d25833a0817b0a27344a58a2a4918ab68))

### 🚜 Refactor

- Various updates - ([da213ae](https://github.com/lukexor/tetanes/commit/da213ae36aa0b4763c643d089e390d184d69dc19))
- Small renames - ([0dea0b6](https://github.com/lukexor/tetanes/commit/0dea0b6d15204f1fdfbe91ef8f9365993ffafaf2))
- Various cleanup - ([8d25103](https://github.com/lukexor/tetanes/commit/8d251030a9782bfb9f18fb29ce67b3853b8cf9bd))
- Cleaned up some interfaces - ([da3ba1b](https://github.com/lukexor/tetanes/commit/da3ba1b1b93f7ecacec3a93746026c0da174cbd4))
- Genie code cleanup - ([e483eb5](https://github.com/lukexor/tetanes/commit/e483eb5e9a793b8883710399a7bb39c3cc6ed3ee))
- Added region getters - ([74d4a76](https://github.com/lukexor/tetanes/commit/74d4a769fd089e3ff18295d88c5eaa60dcc208be))
- Cleaned up setting region - ([45dc2a4](https://github.com/lukexor/tetanes/commit/45dc2a42928a7d9c507351965969b7976ca7b25c))
- Flatten NTSC palette - ([792d7db](https://github.com/lukexor/tetanes/commit/792d7dbc45ec230df4de63b552d24bb4bbabc5c6))
- Converted system palette to array of tuples - ([284f54b](https://github.com/lukexor/tetanes/commit/284f54b877ccbf6103920cba483ee7d0175f4c5d))
- Condensed MapRead and MapWrite to MemMap trait - ([bce1c77](https://github.com/lukexor/tetanes/commit/bce1c7794ab0dc6ab493618f697fcc088864afb0))
- Made control methods consistent - ([f93040d](https://github.com/lukexor/tetanes/commit/f93040d25128f50c20226ba3d52d638dbdd85ac3))
- Switch u16 addresses to use from_le_bytes - ([d8936af](https://github.com/lukexor/tetanes/commit/d8936afaf8e3da54616d430cf3488f64a1aae5ef))
- Moved genie to it's own module - ([77b571f](https://github.com/lukexor/tetanes/commit/77b571f990c4f86d30e160382ff773486a8a54a9))
- Cleaned up Power and Clock traits - ([533c0c3](https://github.com/lukexor/tetanes/commit/533c0c3485cc73f880c4d43b2f937c0e606d0360))
- Cleaned up bg tile fetching - ([0710f16](https://github.com/lukexor/tetanes/commit/0710f162928964209898ef7fdf6aacd3a3e4a1a0))
- Move NTSC palette declaration - ([9edffd1](https://github.com/lukexor/tetanes/commit/9edffd1be33b3f79e1fb1a187bc89d3aede58804))
- Cleaned up memory traits - ([c98f7ff](https://github.com/lukexor/tetanes/commit/c98f7fffc59f3ac399864c7ff130cbaad99762f6))
- Swapped lazy_static for once_cell - ([cc9e67f](https://github.com/lukexor/tetanes/commit/cc9e67f643cf60ad982c88979b92f0ca843d505a))

### ⚡ Performance

- Cleaned up inlines - ([b791cc3](https://github.com/lukexor/tetanes/commit/b791cc3ef7ece4fe0b627ff7332020453aa086ce))
- Added inline to cart clock - ([eb9a0e0](https://github.com/lukexor/tetanes/commit/eb9a0e0d04fa6ec2d7f36935841dbda36a365bf8))
- Changed decoding loops - ([a181ed4](https://github.com/lukexor/tetanes/commit/a181ed46e23534294463856ca3fec3c55cf2938f))
- Performance tweaks - ([0c06758](https://github.com/lukexor/tetanes/commit/0c0675811709a2b590c273cd9010766e055b61ad))

### 🎨 Styling

- Fixed nightly lints - ([3bab00d](https://github.com/lukexor/tetanes/commit/3bab00dd1478be71f11baaed97c3aa8f3cc6d241))

### 🧪 Testing

- Disable broken test for now - ([93857cb](https://github.com/lukexor/tetanes/commit/93857cbd81d5b3f82ed157fdb87c0fa22aff1bc7))
- Remove vimspector for global config - ([56edc15](https://github.com/lukexor/tetanes/commit/56edc15af9285d27d2e180ae585ecf91cc6f1e2a))

### ⚙️ Miscellaneous Tasks

- Increase MSRV - ([684e771](https://github.com/lukexor/tetanes/commit/684e771a488f1cb88541b62265556b0fc79664a8))

## [0.8.0](https://github.com/lukexor/tetanes/compare/v0.7.0...v0.8.0) - 2022-06-20

### Added

- Added `Mapper 024` and `Mapper 026` support.
- Added `Mapper 071` support.
- Added `Mapper 066` support.
- Added `Mapper 155` support. [#36](https://github.com/lukexor/tetanes/pull/36)
- Added configurable keybindings via `config.json`.
- Added `Config` menu.
- Added `Keybind` menu (still a WIP).
- Added `Load ROM` menu.
- Added `About` menu.
- Added `Zapper` light gun support with a mouse.
- Added lots of automated test roms.
- Added `4-Player` support. [#32](https://github.com/lukexor/tetanes/issues/32)
- Added audio `Dynamic Rate Control` feature.
- Added `Cycle Accurate` feature.

### Changed

- Various `README` improvements.
- Default `VSync` to `true`.
- Default `MMC1` to PRG RAM enable.
- Changed audio filtering and playback.
- Redesigned `TetaNES Web` UI and improved performance.

### Fixed

- Fixed Power Cycle/Reset affecting `ppuaddr`.
- Fixed reset causing
  segfault. [#50](https://github.com/lukexor/tetanes/issues/50)
- Fixed reset and load updating the correct ROM
  banks. [#51](https://github.com/lukexor/tetanes/issues/51)
- Fixed `OAM` emulation. [#31](https://github.com/lukexor/tetanes/issues/31)
- Fixed `DMA` emulation. [#30](https://github.com/lukexor/tetanes/issues/30)
- Fixed 512k `SxROM` games.
- Fixed `IRQ` and `NMI` emulation.

### Removed

- Removed `vcpkg` feature support due to flaky failures.

### Breaking

- Major refactor of all features, affecting save and replay files.
- Removed several command-line flags in favor of `config.json` and `Config`
  menu.

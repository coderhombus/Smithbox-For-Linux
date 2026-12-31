# Migration to Smithbox 3.x: checklist

This fork was moved from Smithbox 2.2.4 (upstream `1538fed4c`) to the current upstream `main`:
**`eba929576`** (2026-12-17), which comes after the 3.0.0 tag (`9a20a59f5`). That is 1286 upstream commits.

## How it was done

Since 2.2.4, upstream has rewritten most of the program and added a small platform layer, so that a Linux build can
compile (`Platforms/IPlatform.cs`, `UnixPlatform`, `PlatformServices`, `Smithbox.Data/Native/linux-x64`, and the
`Release-linux` configuration). Porting the 1286 commits one by one onto the 2.2.4 fork wasn't practical, so the fork was
rebuilt the other way around:

1. Import the upstream tree at `eba929576` (commit `e6c13375`). This gives every upstream feature and fix unchanged.
   The fork's own files (`Makefile`, `scripts/`, `README.md`) were kept. Upstream's Windows-only release workflows and
   `CLAUDE.md` were left out.
2. Re-apply on top only what Linux still needs: the old fork's fixes that upstream doesn't have, plus new ones found by
   building and running 3.x on Linux.

The result differs from upstream `eba929576` only in the files listed under
[Difference from upstream](#difference-from-upstream).

Status values: **Not started**, **In progress**, **Implemented** (it builds, but nothing ran it), and **Tested** (it was
run, and the column says how). "Synthetic" means test data made for the test. No real game files were available, so
none were used.

## Upstream features (2.2.4 → 3.0.0+)

| Item | Status | Notes |
|------|--------|-------|
| All upstream code at `eba929576` | Tested | Builds with `Release-linux`. 199 unit tests pass, 0 fail, 2 skipped (upstream's own skips). |
| New editors: Behavior, Cutscene, EMEVD, ESD, FX, FaceGen, Havok, Lua, Projectile, Sound, Time Act, Settings | Implemented | Included with the import. None was opened on real game files. |
| Param Editor | Tested | Synthetic DS1R project under Xvfb: load, edit, save, reload, unsaved-changes prompt on close. |
| Map, Model, Texture and other 3D views | Implemented | The Vulkan app starts on Mesa llvmpipe. No game assets were available to draw. |
| Project editor, Steam game detection | Tested | Project created and loaded; the home screen and project list work. Steam detection is upstream code. |
| ME3 profile creation | Implemented | Upstream looks for `me3` on `PATH` outside Windows. |
| Soapstone server | Tested | A second process found the running Smithbox and called `GetServerInfo`. |
| MCP server (`Smithbox.Mcp`) | Implemented | Built and bundled; not run. |
| In-app updater | Implemented | The fork publishes no releases, so the version check follows upstream (as upstream's code does) and, on Linux and macOS, the download button opens this repository instead of installing upstream's Windows build. The tarball download and install code this fork had added was removed again. |
| Preferences and project files | Tested | Written to `~/.local/share/Smithbox/v3` during the GUI tests. |

## Linux layer

| Item | Status | Notes |
|------|--------|-------|
| Windows-style entry names in game archives (`Path` shim) | Tested | Unit tests; a param saved on Linux keeps its `N:\...` entry names (checked with a separate reader). |
| Case-insensitive file lookup in the VFS | Tested | Unit tests. |
| FMG descriptor registry file-name case | Tested | Upstream test updated; it passes. |
| Writable data folder; `imgui.ini` and camera clips moved off a read-only install | Tested | Installed `.deb` run as a non-root user: nothing written to `/opt`. |
| Oodle bridge for `oo2core_6`/`oo2core_8` (linoodle, no Wine) | Tested (synthetic) | Built. Tested with a stand-in Windows DLL made for the test, not Oodle. It isn't tested with the real game DLLs, because none was available. |
| Oodle 2.9 Linux library (`liboo2corelinux64.so.9`) | Tested (synthetic) | Kept from the old fork. A 300 KB synthetic buffer round-trips through Kraken compression. |
| Copying the game's Oodle DLL, and the search folders | Tested (synthetic) | DLL beside the bridge, in the user folder, copied later, or missing (falls back cleanly). |
| `scripts/linoodle-setup.sh` | Tested (synthetic) | `-d` with a folder, and a fake Steam library containing empty placeholder files. |
| Soapstone discovery on Linux (`/proc/net/tcp`) | Tested | Includes the fix that maps Linux TCP state numbers. |
| SIGTERM, SIGINT and SIGHUP close the app gracefully | Tested | No project open: exits in about 2 s. Unsaved edit: the save prompt appears, and "Save All" writes the file. A signal before the main loop starts (for example during the OpenGL build's startup notice, a modal box) ends the app at once; before this fix it was never acted on. |
| Crash logs on a read-only install | Implemented | Written to the per-user folder when the program folder isn't to be written. |
| Package license field | Tested | The `.rpm` and pacman packages said MIT; they now say GPL-3.0-or-later, Smithbox's license (checked with `rpm -qp` on a built `.rpm`). |
| `LinuxPlatform`: show in folder (D-Bus `FileManager1`, `xdg-open` fallback) | Implemented | No file manager in the test container. |
| Native file dialogs (GTK, through nfd) | Tested | The OpenGL build opened the GTK folder dialog. |
| Native message boxes (SDL) | Tested | The "Import row names?" box appeared and could be answered. |
| `libveldrid-spirv.so` (shader compiling) | Tested | Unit test compiles GLSL to SPIR-V. The Vulkan app compiles its shaders at start. |
| `libNavGen.so` | Tested (synthetic) | Built with CMake; builds a navmesh for a synthetic quad. Upstream code currently doesn't call it. |
| `vgmstream-cli` (Sound Editor) | Implemented | Downloaded from the r2168 release, with its hash pinned, and bundled. It wasn't run: running the downloaded binary was not allowed in the test environment. |
| Tracy profiler | Implemented | Loads `libTracyClient.so` if you add it; not bundled. |
| Native BHD decryption | Not started | Upstream's Rust library; upstream's managed fallback is used, as upstream intends for Linux. |
| Game memory tools (reloaders, Game Link, gib) | Not started | Windows process APIs. Upstream reports them as unavailable on Linux, and they stay that way. Supporting games under Proton would be a separate project. |
| GPU texture encoding | Not started | Direct3D 11. Upstream uses the CPU encoder on Linux. |

## Build and packaging

| Item | Status | Notes |
|------|--------|-------|
| `make build`, `make run`, `make run-opengl`, `make test` | Tested | |
| `make native` / `native-offline` | Tested | |
| `make publish` (self-contained `linux-x64`, flat layout) | Tested | Contains every native library listed above. |
| `smithbox` launcher (`--opengl`, `SMITHBOX_RENDERER`) | Tested | Both builds started through it. |
| `make tarball` | Tested | 178 MB; a portable copy of the program folder. |
| `.deb` | Tested | Installed with `apt`, and run as a non-root user under Xvfb. |
| `.rpm` | Tested (in part) | Built; dependencies and file list checked. Not installed (no RPM-based system). |
| AppImage | Tested | Built and run as a non-root user. |
| pacman package | Implemented | `makepkg` isn't available here. |
| Flatpak | Implemented | `flatpak-builder` isn't available here. |
| GitHub Actions workflow (`build.yml`) | Tested | The Linux job (tests, tarball, `.deb`, `.rpm`, AppImage) passes on GitHub's Ubuntu 24.04 runner. The macOS job passes on the macOS 15 Apple Silicon runner. It runs on pushes to `main` and `claude/**` branches and on pull requests, and keeps the packages as run artifacts. It publishes no releases: those are left to the upstream project. |
| Version from `src/Version.props` (3.0.0) | Tested | Package and tarball names use it; the running app reports 3.0.0.0 over Soapstone. |

## macOS (Apple Silicon)

Added after the Linux port. Upstream already compiles for macOS (`Release-osx`) but ships no Mac build. Nobody has
used it on a Mac at the screen yet. Everything below was checked on GitHub's macOS 15 Apple Silicon runner (a virtual
machine with Apple's paravirtual GPU), or by cross-building on Linux. The CI job's smoke test starts both apps from
the packaged `.zip`, takes a screenshot after 45 s, counts the Smithbox UI's colours in it, and sends SIGTERM.

| Item | Status | Notes |
|------|--------|-------|
| Cross-build from Linux (`make publish-macos`, `osx-arm64`) | Tested | Builds with 0 errors; the apphosts and libraries are arm64 or universal Mach-O files. |
| Unit tests on macOS (`make test-macos`) | Tested | Pass on GitHub's macOS 15 Apple Silicon runner (CI job "macOS"). One Linux test compared path spelling, which differs on macOS's case-insensitive file system; it now checks where the file lands instead. |
| MoltenVK v1.4.2 (Vulkan on Metal), pinned by SHA-256 | Tested | Bundled; Veldrid loads it by full path and enables `VK_KHR_portability_subset`. On the CI runner the Vulkan app drew its home screen (checked by counting the screenshot's UI colours) and closed cleanly on SIGTERM. |
| OpenGL build on macOS (needs OpenGL 3.3 core; macOS has 4.1) | Tested | It crashed at start: the ImGui renderer used `glGenerateTextureMipmap` (OpenGL 4.5) and `glTexStorage2D` (4.2). Now OpenGL 3.0 calls (`glTexImage2D`, `glGenerateMipmap`). On the CI runner it then drew its home screen and closed cleanly on SIGTERM; on Linux the text still renders correctly. |
| `libveldrid-spirv.dylib` (universal, from NuGet) | Tested | Bundled; `ShaderCompilerTests` passes on the runner. |
| `libNavGen.dylib` | Implemented | Built (universal) on the CI runner by `make native-macos`. Upstream code doesn't call it yet. |
| `Smithbox.app`, ad-hoc signed; `.dmg` and `.zip` | Tested (in part) | Built on the CI runner. The app unpacked from the `.zip` passes `codesign --verify --deep --strict`. Gatekeeper's first-start prompt and installing from the `.dmg` haven't been tried on a real Mac. The maintainer reported a very long verification on first start, with over 22,000 files in `Contents/MacOS`, each one signed separately. Smithbox's data folders (`Assets`, `Licenses`, `Res`: about 21,900 files) are now in `Contents/Resources`, sealed once by the bundle signature, with a symbolic link to each left in `Contents/MacOS` so Smithbox finds them unchanged. On Linux the program starts and draws its UI the same with its data folders behind symbolic links (screenshot compared). The CI smoke test reports how long the signature check takes. Not yet timed on a real Mac. |
| Never writing into the app bundle | Tested | Unit test for the bundle check; the app keeps its data in `~/Library/Application Support/Smithbox/v3`. On the CI runner it held `Configuration`, `imgui.ini` and `Projects`. Crash logs go there too. |
| Sound Editor (`brew install vgmstream`) | Implemented | Looks in Homebrew's and MacPorts' folders. Not tried. |
| Oodle | Tested: real Elden Ring files read on a Mac by the maintainer | Reported by the maintainer: with the full Elden Ring folder, every Oodle file failed with "Could not find a supported version of oo2core" (the game has only `oo2core_6_win64.dll`, which can't run on macOS, and the message wrongly said to copy a `.dylib` from the game folder). Smithbox now builds its own `libSmithboxOodleCompat.dylib` (`src/native/OodleCompat`): the open-source ooz decoder (GPL-3.0-or-later), running on Apple Silicon through sse2neon, and a writer that stores blocks uncompressed, as Oodle does for data it can't compress. SoulsFormats loads it when no native `liboo2coremac64.2.9.dylib` is found; that is still used first. ooz decoded seek-chunk-reset streams (what the games and Smithbox use) wrongly from the third 256 KiB block on, and was fixed. Checks: against the real Oodle 2.9 Linux library on x86-64 Linux, 1260 round trips both ways (Kraken, Mermaid, Selkie, Leviathan; levels -2 to 8; with and without seek reset; 1 byte to 4 MB; synthetic data); an arm64 build under qemu decodes the committed real-Oodle vectors (272 checks); `make test-oodle-compat` and three .NET tests run in both CI jobs. Not yet tried with real game files, which Oodle 2.6 wrote, nor on a real Mac by a person. Saved Oodle files are larger than the game's. The error text on macOS now says what is wrong. Second report: most files then opened, but some small ones failed with "Oodle decompression failed (result 0 ...)". ooz compared per-block checksums with a stub that returns 0, so any stream with checksums failed; they are now skipped, as real Oodle does with the `CheckCRC_No` Smithbox passes. A small-size sweep against real Oodle 2.9 also found a GCC -O3 miscompile in Leviathan match copies (misaligned `uint64*` accesses), fixed with unaligned types. The old decoder built for arm64 with Clang fails exactly the checksum vectors, with "result 0". The fixed one passes 290 vector checks (x86-64, and arm64 under qemu with Clang and GCC) and 36,204 cross-checks against real Oodle 2.9. The maintainer then reported the same small files still failing. The first bytes of one (supplied by the maintainer) show Oodle decoder type 2, LZB16, an older LZ4-like format ooz doesn't read. Smithbox now has its own LZB16 decoder (`src/native/OodleCompat/lzb16.cpp`), written from real Oodle 2.9's output for synthetic inputs, as the format isn't published. It passes 54,276 cross-checks against real Oodle 2.9 (LZB16 and None included) and 306 vector checks (x86-64; arm64 under qemu with Clang and GCC), and decodes the supplied excerpt to a well-formed BND4 header. The maintainer confirmed that the files now load. Not yet tested: the game loading a file Smithbox saved (written as uncompressed blocks). |
| Updater | Implemented | As on Linux: upstream's version check, and the button opens this repository. |
| Developer ID signing and notarization | Not started | Needs the maintainer's Apple Developer account; `MACOS_SIGN_IDENTITY` is the hook for it. |
| UI size on Retina displays | Fixed, not yet checked on a Retina screen | Reported by the maintainer: the UI was far too large. SDL reports a Retina screen's physical pixel density (about 220-250 dpi), and "Scale by DPI" divided it by 96 on top of macOS's own point scaling, so the UI came out 2.3-2.6 times too big. On macOS the DPI scale is now 1 (the Interface UI scale preference still applies), and the window no longer asks for a Retina-size OpenGL drawable, which the renderers, working in points, would only have partly filled. Both renderers draw at point resolution and macOS scales the result up, so text is not Retina-sharp; rendering at full pixel density would need the 3D viewports, picking and render targets converted too. Unit tests cover the DPI rule; the CI runner's virtual display is not Retina. |
| Copy, paste and other Cmd shortcuts | Fixed, not yet checked on a Mac | Reported by the maintainer: copy and paste didn't work in text fields. The SDL layer didn't translate the Cmd key at all, the ImGui backends sent the Windows/Cmd key as Shift and never reported Super, and ImGui's macOS mode (which swaps Cmd and Ctrl) was left to the native library's build. Cmd is now reported as Super, macOS mode is set at run time, and Smithbox's own shortcuts (Ctrl+S, row copy and paste, undo) also take Cmd on macOS. Builds and the test suite pass on Linux. |
| Elden Ring params from regulation.bin alone | Tested with synthetic data | Reported by the maintainer: a project from `regulation.bin` and a stand-in `eldenring.exe` (only checked for a warning) loaded with "Failed to set up the primary param bank", and saving stopped with "Can't find the system param files". The system params (`systemparam.parambnd.dcx`, Oodle compressed, so unreadable on macOS) are now optional for ER: missing or unreadable, they are skipped with a warning, and saving writes `regulation.bin` and leaves them alone. A unit test builds a synthetic, encrypted `regulation.bin` (EquipParamGem only, zeroed rows, not game data), edits it, saves and reloads; before the change it failed with "Save reported failure". A missing Shoebox layout is now a one-line warning instead of a stack trace. Not tried with the real game's `regulation.bin`. |
| Intel Macs (`osx-x64`) | Not started | Upstream compiles for it, but no x86-64 vgmstream for macOS is published and it hasn't been built here. |
| Soapstone discovery | Not started | No macOS port table reader; other tools fall back to the default port. |

## Linux on arm64 (Asahi Linux)

Added on request, for Asahi Linux (Arch Linux ARM) on an M1 MacBook. Nobody has run it on an arm64 machine yet.
Everything below was checked in an x86-64 container by cross-compiling with GCC for aarch64 and, where noted,
running arm64 code under qemu-aarch64 user-mode emulation.

| Item | Status | Notes |
|------|--------|-------|
| Build for `linux-arm64` (`make publish`, which targets the build machine; `LINUX_ARCH=arm64` elsewhere) | Tested (cross-built) | `Directory.Build.props` picks `linux-arm64` on an arm64 machine, and the -linux configurations build for it (arm64 `PlatformTarget`). Cross-built with 0 errors: every executable and native library in `./linux-arm64` is AArch64, and every .NET assembly is AnyCPU or arm64. arm64 builds keep their own `bin/linux-arm64` and `obj/linux-arm64` folders, so an x64 and an arm64 build of the same tree don't pick up each other's assemblies. |
| NuGet native libraries (ImGui, SDL2, DirectXTex, zstd, .NET runtime) | Checked | Their packages ship linux-arm64 builds. All have 64 KiB-aligned segments, so they load on Asahi's 16 KiB-page kernel. |
| `libvma.so` (Vulkan Memory Allocator; its package has no arm64 build) | Tested (in part) | Built from `src/native/Vma` with the package's own `vk_mem_alloc.h` (Vortice.Vulkan commit 0b0a2e9c, SHA-256 pinned) and Vulkan-Headers v1.3.283 (the version the C# bindings were generated from). Same exports and same Vulkan functions looked up as the package's linux-x64 library. Running it on arm64 wasn't possible. The same source and settings built for x86-64, swapped in for the package's library, ran the Vulkan app on lavapipe (software Vulkan) and drew the home screen identically. |
| `libnfd.so` (file dialogs; its package has no arm64 build) | Tested (cross-built) | Built from `src/native/NativeFileDialog` with the package's nativefiledialog source (commit 258a8850, GTK 3); same exports as the package's library. No dialog has been opened on arm64. |
| `libNavGen.so` | Tested (cross-built) | Built from `src/native/NavGen`. Upstream code doesn't call it yet. |
| Oodle: `libSmithboxOodleCompat.so` | Tested under emulation | The macOS library's code built for Linux arm64. `Oodle.NeedsCompatLibrary` is true on Linux on anything but x86-64; an x86-64 `liboo2corelinux64.so.9` that can't load is skipped. Under qemu-aarch64: `checkvec` passes its 306 checks against the arm64 `.so`, and a small arm64 .NET program using SoulsFormats found and used the library (with the x86-64 `.so.9` beside it), decoded a stream written by real Oodle 2.9, and round-tripped a DCX_KRAK file (synthetic data). The unit tests that run on macOS (`MacOodleCompatTests`) now also run on Linux arm64. Saving is uncompressed, as on macOS. |
| The whole app on arm64 | Not tested | Under qemu-aarch64 the arm64 app crashes during startup, each time at a different place (localization loading, building the settings list), with a hardware exception inside .NET. A minimal arm64 .NET program with the same LINQ code, and the SoulsFormats program above, run fine under the same qemu. Moving faults point at the emulator rather than at Smithbox, but only a run on an arm64 machine will tell. |
| `libveldrid-spirv.so` | Left out | No arm64 build. Every shader Smithbox loads is precompiled `.spv`; `ShaderCompilerTests` is skipped on Linux arm64. |
| Sound Editor (vgmstream) | Implemented | No arm64 vgmstream release, so it uses a `vgmstream-cli` on `PATH`, as the Linux build already did when none is bundled. Not tried. |
| Packages (`make package-pacman`, `-deb`, `-rpm`, `-appimage`) | Tested (in part) | The architecture comes from the program folder's executable (`aarch64`/`arm64`). An arm64 `.deb` was built here (`Architecture: arm64`). pacman, rpm and AppImage are not tried for arm64; an AppImage must be built on an arm64 machine. |

## Difference from upstream

Files that differ from upstream `eba929576`:

* **Build and release:** `.gitignore`, `Makefile`, `scripts/` (all), `.github/workflows/build.yml` (upstream's
  `dotnet-desktop.yml` and `release.yml` removed), `Directory.Build.props` (Linux arm64 RID and build folders),
  `Smithbox.Release/Smithbox.Release.csproj`, `src/Smithbox.Data/Smithbox.Data.csproj`,
  `src/Smithbox.Tests/Smithbox.Tests.csproj`, and the -linux sections of the `Smithbox.{Program,Vulkan,OpenGL,Updater,Mcp,Developer}`
  project files (arm64 target).
* **Native code:** `src/native/OodleBridge/` (new), `src/native/OodleCompat/` (new, macOS and Linux arm64),
  `src/native/Vma/` and `src/native/NativeFileDialog/` (new, Linux arm64), `src/native/NavGen/` (CMake build and `_WIN32` guards),
  `src/Smithbox.Data/Native/linux-x64/` (README and `liboo2corelinux64.so.9`).
* **Program:** `Platforms/{LinuxPlatform,Path,ProgramFolder}.cs` (new), `Platforms/PlatformServices.cs`, `Smithbox.cs`,
  `Updater/ProgramUpdater.cs`, `Utilities/{AppDataFolder,OodleSetup}.cs`, the two ImGui renderers, `CameraClip.cs`,
  `VgmstreamCli.cs`, `TextData.cs`, `Keybinds/InputManager.cs` (Cmd counts as Ctrl on macOS).
* **Upstream bug fixed here:** `Editors/Param Editor/GUI/ParamFieldWindow.cs`. When a row was set as the compare row,
  the field list's header row had no cell for it, so the Name row began in the header and every field's label sat one
  column to the left of its values. The header now has a cell for the compared row ("Row <ID>", LOC key
  `PARAM_FieldWindow_Col_Compare_Row`). Reported by the maintainer; builds and the test suite pass, not yet looked at
  on screen.
* **Libraries:** `Andre.IO/VFS/{CaseInsensitivePath,RealVirtualFileSystem}.cs`, `SoapstoneLib/{KnownServer,SoapstoneServer}.cs`,
  `SoulsFormats/Util/Oodle.cs`, the two Havok navmesh builders (library name), `Tracy/Tracy.cs`,
  `Veldrid/GraphicsDevice.cs` (macOS: bundled MoltenVK, portability subset), `Veldrid.SDL2/Sdl2Window.cs` (Cmd/Super key).
* **Tests:** `src/Smithbox.Tests/Linux/` (new), `FmgDescriptorRegistryTests.cs`.
* **Documentation:** `README.md`, `MIGRATION.md`, `docs/smithbox.png`, `Licenses/THIRD-PARTY-NOTICES.txt`,
  `Licenses/MoltenVK/` (new).
  `LINOODLE_CHANGES.md` (old fork) was removed; `src/native/OodleBridge/README.md` replaces it.

Most program changes are small and limited to Linux and macOS, so updating to a newer upstream should mostly mean importing it
again and resolving the files above.

## Licensing

* `liboo2corelinux64.so.9` is proprietary Oodle 2.9 from Epic Games Tools. The old fork already shipped it, and
  upstream ships no Oodle at all. The maintainer chose to keep shipping it (2026-12-19).
* MoltenVK (macOS build) is Apache-2.0; its license is in `Licenses/MoltenVK`.
* The macOS Oodle-compatible library contains ooz (GPL-3.0-or-later, the same licence as Smithbox; modified, see
  `src/native/OodleCompat/README.md`) and sse2neon (MIT). Its test vectors are real Oodle 2.9 output of synthetic
  data; they contain no Oodle code and no game data.
* The vgmstream Linux build is statically linked with LGPL libraries (FFmpeg, mpg123). The notices file says so and
  points to their sources.

## Testing still needed

These need things that weren't available here:

* Real game installs: opening and saving each game's files, Oodle with the real `oo2core_6`/`oo2core_8` DLLs (ER, Sekiro,
  AC6) and with the bundled 2.9 library (Nightreign), and the 3D views with real maps and models on a real GPU.
* Sound playback and export through `vgmstream-cli`.
* Show in folder on a desktop with a file manager.
* The pacman and Flatpak packages, and installing the `.rpm`.
* The macOS app on a real Mac: the 3D view through MoltenVK, file dialogs, opening a project, Gatekeeper's first-start
  prompt, and the Sound Editor with Homebrew's vgmstream.
* The game loading a file saved through the macOS Oodle-compatible library (reading real Elden Ring files works,
  confirmed by the maintainer).
* The Linux arm64 build on a real arm64 machine (Asahi Linux): starting at all, the Vulkan and OpenGL builds on the
  Asahi Mesa drivers, file dialogs, and opening an Elden Ring project through the Oodle-compatible library.

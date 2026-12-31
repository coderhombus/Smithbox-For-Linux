<p align="center">
  <img src="docs/smithbox.png" width="256" height="256" alt="Smithbox Logo" />
</p>

<h1 align="center">Smithbox for Linux</h1>

<p align="center">
  A native Linux build of <a href="https://github.com/vawser/Smithbox">Smithbox</a> 3.x, a modding tool for<br>
  Elden Ring, Nightreign, Armored Core VI, Sekiro, Dark Souls 3, Dark Souls 2, Dark Souls 1, Bloodborne and Demon's Souls.
</p>

<p align="center">
  <a href="#getting-smithbox-for-linux"><b>Get it</b></a>
  &nbsp;&bull;&nbsp;
  <a href="#building-from-source"><b>Build</b></a>
  &nbsp;&bull;&nbsp;
  <a href="#oodle-elden-ring-nightreign-sekiro-armored-core-vi"><b>Oodle</b></a>
  &nbsp;&bull;&nbsp;
  <a href="#platform-notes"><b>Platform notes</b></a>
  &nbsp;&bull;&nbsp;
  <a href="https://github.com/vawser/Smithbox"><b>Upstream</b></a>
</p>

---

This fork tracks upstream Smithbox `main` and adds what a Linux build needs: native libraries, Linux path handling and
packaging scripts. It runs natively, not under Wine. It is used from source: this repository publishes no releases,
which are left to the upstream project.

* **Based on:** Smithbox 3.0.0, upstream commit [`eba92957`](https://github.com/vawser/Smithbox/commit/eba929576) (2026-12-17).
* **Version:** see `src/Version.props`. Packages you build add a package release number, for example `3.0.0-1`.
* What changed relative to upstream, and what has and hasn't been tested, is listed in [MIGRATION.md](MIGRATION.md).

## Features
Smithbox reads the game's files directly, so you don't need to unpack the game first. Some editors only work with some games.

- **Map Editor**: move, add and remove enemies, objects, items and lights in a 3D view of the map.
- **Cutscene Editor**: view and adjust cutscenes.
- **Param Editor**: the tables behind most of the game, such as weapon stats, enemy health, item effects and drop rates.
- **Graphics Param Editor**: lighting, fog and colour settings for each area.
- **Text Editor**: in-game text, such as item names, descriptions and dialogue.
- **Model Editor**: view and edit 3D models of characters, weapons and objects.
- **Animation Editor**: adjust existing animations.
- **Time Act Editor**: what happens during an animation, such as when an attack hits or a sound plays. Includes playback.
- **Behavior Editor**: how characters move from one animation to the next.
- **Havok Editor**: the animation and physics files the games use.
- **FX Editor**: visual effects such as fire, magic and sparks.
- **EMEVD Editor**: the event scripts that control what happens in the world, such as boss fights, doors and item pickups.
- **ESD Editor**: how NPCs talk, and how shops and menus behave.
- **Material Editor**: how surfaces look, such as metal, cloth or skin.
- **Texture Editor**: view and export the game's images, or edit GFX files.
- **Sound Editor**: listen to and export the game's sounds.
- **Projectile Editor**: projectiles such as arrows and spells.
- **FaceGen Editor**: character faces.
- **Lua Editor**: the scripts that decide how enemies fight.
- **File Browser**: browse the game's files and your project's files, and export them.

New to Smithbox? The [Guides](Guides/README.md) explain how each editor works, starting with
[Getting Started](Guides/Getting%20Started.md). A few things work differently on Linux: see [Platform notes](#platform-notes).

## Getting Smithbox for Linux

Build it from source (see [Building from source](#building-from-source) for what you need):

```bash
git clone https://github.com/coderhombus/Smithbox-For-Linux.git
```

```bash
cd Smithbox-For-Linux && make publish
```

```bash
./linux-x64/smithbox
```

`make publish` puts a self-contained program folder in `linux-x64/`: it includes .NET, so you can move or copy it
anywhere. To install it system-wide instead, build a package for your distribution and install that:

| Command | Builds | Install with |
|---------|--------|--------------|
| `make package-deb` | `artifacts/package/deb/smithbox_<version>_amd64.deb` | `sudo apt install ./artifacts/package/deb/smithbox_*.deb` |
| `make package-rpm` | `artifacts/package/rpm/smithbox-<version>.x86_64.rpm` | `sudo dnf install ./artifacts/package/rpm/smithbox-*.rpm` |
| `make package-pacman` | a pacman package (on Arch) | `sudo pacman -U` it |
| `make package-appimage` | `artifacts/package/appimage/Smithbox-<version>-x86_64.AppImage` | `chmod +x` it and run it |

Packages install the app to `/opt/smithbox`, a `smithbox` command in `/usr/bin`, a menu entry and an icon.

To update, pull the latest source (`git pull`) and run `make publish` or rebuild your package. The in-app updater
tells you when upstream Smithbox has a new version, and its button opens this repository.

The GitHub Actions workflow also builds the tarball, `.deb`, `.rpm`, AppImage and the macOS app for every push; you
can download them from a run's page under [Actions](https://github.com/coderhombus/Smithbox-For-Linux/actions) (GitHub
sign-in needed). They are test builds, not releases.

Start it with:

```bash
smithbox            # Vulkan build, with the 3D views
```

```bash
smithbox --opengl   # OpenGL build: same editors, no 3D view
```

`SMITHBOX_RENDERER=opengl` does the same as `--opengl`.

Settings, projects, logs and downloaded Oodle files are kept in `~/.local/share/Smithbox/v3`
(or `$XDG_DATA_HOME/Smithbox/v3`). Nothing is written to the install folder, so a read-only `/opt` install works.

### Requirements
* 64-bit Linux (x86-64) with glibc 2.34 or newer (Ubuntu 22.04, Debian 12, Fedora 35 or later).
* For the 3D view: a Vulkan 1.3 driver, for example Mesa RADV for AMD, the NVIDIA proprietary driver, or Mesa ANV for
  recent Intel. `vulkaninfo --summary` should list your GPU. The upstream advice applies: 4 GB of video memory
  (8 GB recommended) for the large maps in Dark Souls 3, Bloodborne, Sekiro and Elden Ring.
* GTK 3 (file dialogs), D-Bus and `xdg-utils` ("show in folder", links). The packages pull these in.
* The games themselves: Smithbox finds Steam in `~/.steam/steam`, `~/.local/share/Steam` or `~/.steam/root` and reads
  its `libraryfolders.vdf`. For other locations, such as Flatpak Steam, pick the game folder by hand.

## Oodle (Elden Ring, Nightreign, Sekiro, Armored Core VI)

Some games compress their files with Oodle. The games are Windows builds, so their folders only have the Windows
`oo2core_*_win64.dll`. Smithbox on Linux handles this as follows:

| Game | Oodle the game uses | What the Linux build uses |
|------|---------------------|---------------------------|
| Elden Ring | 2.6 (`oo2core_6_win64.dll`) | The bundled Oodle 2.9 Linux library, or the bridge `liboo2corelinux64.so.6` with the game's DLL |
| Sekiro | 2.6 | Same as Elden Ring |
| Armored Core VI | 2.8 (`oo2core_8_win64.dll`) | The bridge `liboo2corelinux64.so.8` with the game's DLL |
| Nightreign | 2.9 (`oo2core_9_win64.dll`) | The bundled `liboo2corelinux64.so.9` |
| Dark Souls 3, Dark Souls 2, Dark Souls 1, Bloodborne, Demon's Souls | none | nothing needed |

The **bridge** libraries (`src/native/OodleBridge`) are small native Linux libraries built from
[linoodle](https://github.com/McSimp/linoodle). They load the game's own Windows DLL into memory and call it directly.
There is no Wine involved. They contain no Oodle code: you need the game installed, and Smithbox copies the DLL from
the game folder the first time you open a project, just as on Windows. To copy it ahead of time, or if your game is
somewhere Smithbox doesn't look, run:

```bash
scripts/linoodle-setup.sh                  # searches your Steam libraries
```

```bash
scripts/linoodle-setup.sh -d /path/to/game # or name the game folder
```

Both put the DLLs in `~/.local/share/Smithbox/v3/Oodle`. Set `SMITHBOX_OODLE_DEBUG=1` to have the bridge print why it
couldn't load a DLL.

## macOS (Apple Silicon, experimental)

This fork also builds a macOS app for Apple Silicon Macs (M1 and later) from the same code. It is newer and less
tested than the Linux build. On GitHub's macOS runner both the Vulkan and the OpenGL app start, draw their home screen
and close cleanly, but nobody has used it on a real Mac yet: see [MIGRATION.md](MIGRATION.md) for what has been checked.

* **Build it** on a Mac with the .NET 10 SDK and the .NET 8 runtime installed (Microsoft's
  installers), plus CMake: `make publish-macos && make package-macos` gives `Smithbox.app` as a `.dmg` and a `.zip` in
  `artifacts/package/macos`. Open the `.dmg` and drag Smithbox to Applications. The macOS job of the Actions workflow
  builds the same `.dmg` for every push.
* **First start:** the app is signed ad hoc, not with an Apple Developer ID. An app you built yourself just opens, but
  one downloaded (for example from the Actions page) is blocked the first time. Open it once, then go to System
  Settings → Privacy & Security and choose **Open Anyway**. Or, in Terminal:

  ```bash
  xattr -dr com.apple.quarantine /Applications/Smithbox.app
  ```

* **Requirements:** macOS 14 or later. The 3D view runs on Vulkan through the bundled MoltenVK, which translates it
  to Metal.
* **OpenGL build:** it is in the same app. Start it from Terminal with
  `/Applications/Smithbox.app/Contents/MacOS/Smithbox.OpenGL`.
* **Settings and projects** are kept in `~/Library/Application Support/Smithbox/v3`. Smithbox never writes into the
  app itself.
* **Sound Editor:** install vgmstream with [Homebrew](https://brew.sh): `brew install vgmstream`. The official
  vgmstream macOS build depends on Homebrew's FFmpeg, so it isn't bundled.
* **Oodle (Elden Ring, Nightreign, Sekiro, Armored Core VI):** the games ship Oodle only as a Windows DLL
  (`oo2core_*_win64.dll`), which can't run on a Mac. Smithbox reads these games' files with its own library
  instead (`libSmithboxOodleCompat.dylib`, built on the open-source [ooz](https://github.com/powzix/ooz) decoder;
  see [`src/native/OodleCompat`](src/native/OodleCompat/README.md)). It can't compress, so **a file you save that
  the game keeps Oodle-compressed is written uncompressed**. The game reads it, but it is larger, about the size of
  its contents. A native macOS Oodle (`liboo2coremac64.2.9.dylib`) in
  `~/Library/Application Support/Smithbox/v3/Oodle` is used instead if you have one, and then saves are compressed.
  Dark Souls 1–3, Bloodborne and Demon's Souls don't use Oodle.
* **Elden Ring params:** every game param (EquipParamGem, EquipParamWeapon, SpEffectParam and the rest) is in
  `regulation.bin`, which isn't Oodle compressed and is saved compressed as usual. A game folder holding only
  `regulation.bin` is enough to edit them. In that case the system params
  (`param/systemparam/systemparam.parambnd.dcx`) are skipped with a warning and left unchanged, and rows show
  Smithbox's own row names because the game's item names aren't there.
* The same features as on Linux are unavailable (anything that changes a running game, GPU texture encoding).
  Soapstone discovery by other tools falls back to the default port.

To build it: `make publish-macos` assembles the program folder on Linux or macOS. `make package-macos` turns it into
the signed `.app`, `.dmg` and `.zip`, and needs a Mac. `make test-macos` runs the unit tests on a Mac.
`MACOS_SIGN_IDENTITY="Developer ID Application: ..." make package-macos` signs with a Developer ID instead.

## Linux on arm64 (Asahi Linux on Apple Silicon, experimental)

Smithbox also builds for arm64 Linux, such as [Asahi Linux](https://asahilinux.org) on an M1 or M2 Mac (including
its Arch Linux ARM install). This build is the newest and least tested. It has been cross-built and checked here,
but nobody has run it on an arm64 machine yet: see [MIGRATION.md](MIGRATION.md) for what has been checked.

* **Build it on the arm64 machine.** `make` targets the machine it runs on, so the usual commands give the arm64
  build in `./linux-arm64`:

  ```bash
  make publish && ./linux-arm64/smithbox
  ```

  `make package-pacman` (or `package-deb`, `package-rpm`, `package-appimage`) then packages it for `aarch64`.
  On top of what [Building from source](#building-from-source) lists, you need `pkg-config` and GTK 3's development
  files, for the file dialogs. On Arch Linux ARM:

  ```bash
  sudo pacman -S --needed base-devel cmake git curl unzip pkgconf gtk3
  ```

  Install the .NET 10 SDK and the .NET 8 runtime from your distribution if it has them for arm64, or with Microsoft's
  [dotnet-install script](https://learn.microsoft.com/dotnet/core/tools/dotnet-install-script), which supports arm64.
* **Graphics:** the Vulkan build runs on the Asahi Mesa driver your Asahi install comes with. If it doesn't start,
  try the OpenGL build: `./linux-arm64/smithbox --opengl`.
* **Oodle (Elden Ring, Nightreign, Sekiro, Armored Core VI):** the games' `oo2core_*_win64.dll` and Oodle's own
  Linux library are x86-64 only, so this build reads these games' files with Smithbox's own library, as on macOS
  (`libSmithboxOodleCompat.so`, see [`src/native/OodleCompat`](src/native/OodleCompat/README.md)). The same limit
  applies: **a file you save that the game keeps Oodle-compressed is written uncompressed**. The game reads it, but it
  is larger.
* **Sound Editor:** there is no arm64 vgmstream release, so install `vgmstream-cli` yourself (from your
  distribution if it packages vgmstream, or built from [its source](https://github.com/vgmstream/vgmstream) with
  CMake) and put it on your `PATH`.
* `libveldrid-spirv` (the fallback shader compiler) has no arm64 build and is left out. Every shader Smithbox loads is
  precompiled, so nothing uses it.
* The libraries Smithbox bundles have 64 KiB-aligned segments, so they load on Asahi's 16 KiB-page kernel.
* Otherwise it is the Linux build, with the same [platform notes](#platform-notes).

`make native` on an arm64 machine builds into `src/Smithbox.Data/Native/linux-arm64` instead: `libNavGen.so`,
`libSmithboxOodleCompat.so`, and `libvma.so` and `libnfd.so`, whose NuGet packages have no arm64 build
(`scripts/build-native-arm64-deps.sh` fetches their sources at pinned versions). `LINUX_ARCH=arm64` picks the
arm64 build on another machine; the native libraries then need a cross-compiler, given to CMake with
`SMITHBOX_CMAKE_ARGS="-DCMAKE_TOOLCHAIN_FILE=..."`.

## Building from source

You need the .NET 10 SDK and the .NET 8 runtime (Veldrid builds for .NET 8), plus `cmake`, `g++`, `curl` and `unzip`
for the native libraries.

```bash
make build      # native libraries, then the Vulkan and OpenGL apps (Release-linux)
```

```bash
make run        # run the Vulkan app from source (make run-opengl for OpenGL)
```

```bash
make test       # unit tests
```

```bash
make publish    # self-contained app in ./linux-x64 (./linux-arm64 on arm64), with the smithbox launcher
```

```bash
make tarball    # the release tarball, in artifacts/package/tarball
```

`make native` builds the native Linux libraries into `src/Smithbox.Data/Native/linux-x64`:

* `libNavGen.so` from `src/native/NavGen`.
* The Oodle bridges `liboo2corelinux64.so.6` and `.so.8` (`scripts/build-oodle-bridge.sh`, which fetches linoodle at a
  pinned commit).
* `vgmstream-cli`, downloaded from the vgmstream r2168 release and checked against a pinned SHA-256
  (`scripts/fetch-native-deps.sh`).

Without network access, `make native-offline` builds only `libNavGen.so`. The rest of the build then still works; the
Sound Editor can't play sounds unless `vgmstream-cli` is on your `PATH`, and AC6 and the bridge route for ER/Sekiro need
the bridges.

### Packages

```bash
make package-deb       # artifacts/package/deb
```

```bash
make package-rpm       # artifacts/package/rpm (needs rpmbuild)
```

```bash
make package-appimage  # artifacts/package/appimage (downloads appimagetool)
```

```bash
make package-pacman    # artifacts/package/pacman (needs makepkg, on Arch)
```

```bash
make package-flatpak   # artifacts/package/flatpak (needs flatpak-builder)
```

`make package` builds all of them. `PACKAGE_RELEASE=2 make package-deb` sets the package release number.

The GitHub Actions workflow `.github/workflows/build.yml` runs the tests and builds the tarball, `.deb`, `.rpm` and
AppImage on Linux, and the tests, `.dmg` and `.zip` on a macOS runner, and keeps them as artifacts of the run. It
publishes no releases.

## Platform notes

### Works on Linux
* All the editors, with the Vulkan or OpenGL build.
* Reading and saving game files, including the case of file names: Linux file names are case-sensitive, Windows ones
  aren't, so Smithbox looks a path up without regard to case when the exact one isn't there.
* Native file dialogs (GTK) and message boxes.
* Finding your Steam games, and creating ME3 profiles (Smithbox looks for `me3` on your `PATH`).
* "Show in folder", through your file manager's D-Bus interface, or `xdg-open` on the folder.
* The Soapstone server, which lets other tools such as DarkScript3 talk to Smithbox. (The MCP server is built for Linux
  but hasn't been tried.)
* The in-app updater's version check, against upstream Smithbox's releases. Its download button opens this
  repository instead, as upstream's releases are Windows builds.
* Closing from the window manager, `kill` or logging out: Smithbox asks to save unsaved changes, as when you close the
  window.
* Sound playback and export, through the bundled `vgmstream-cli` (not yet tried on Linux with real game sounds).
* `libNavGen.so`, the native navmesh builder, is built and bundled. Current upstream code doesn't call it, so it has
  no effect yet.

### Not available on Linux
* **Anything that changes a running game**: the param, text, material, FX and graphics param reloaders, Game Link,
  item and SpEffect gib and the Scaleform reloader. They use Windows process APIs. On Linux they behave as if the game
  isn't running. Editing and saving files is not affected.
* **GPU texture encoding** uses Direct3D 11; the CPU encoder is used instead.
* **Native BHD decryption** (a Windows Rust library); the built-in decryptor is used instead, so archives still open.
* **Tracy profiling** is not bundled. To use it, build `libTracyClient.so` from [Tracy](https://github.com/wolfpld/tracy)
  with `-DBUILD_SHARED_LIBS=ON -DTRACY_FIBERS=ON -DTRACY_MANUAL_LIFETIME=ON -DTRACY_DELAYED_INIT=ON` and put it next to
  `smithbox`.

## Troubleshooting

### Smithbox starts and then closes straight away
Your graphics driver probably doesn't support Vulkan 1.3. Check `vulkaninfo --summary`, install your distribution's
Vulkan driver (`mesa-vulkan-drivers` on Debian and Ubuntu), or start `smithbox --opengl`.

### Elden Ring, Sekiro or Armored Core VI files don't open
Smithbox couldn't load Oodle. Run `scripts/linoodle-setup.sh` (or `-d` with your game folder) and start Smithbox again.
`SMITHBOX_OODLE_DEBUG=1 smithbox` prints what the bridge tried.

### The game says my save is corrupted when I launch my mod
This comes from how the mod is launched, not from Smithbox. For most recent games, use
[ME3](https://github.com/garyttierney/me3) to launch mods. Smithbox can create an ME3
profile for you.

### Smithbox shows an error message
Report Linux-specific problems in this repository's [Issues](https://github.com/coderhombus/Smithbox-For-Linux/issues).
If the same thing happens on Windows, report it [upstream](https://github.com/vawser/Smithbox/issues) or on the
[Smithbox Discord](https://discord.gg/5p9bRKkK4J). Smithbox saves a crash log, and the message tells you where.

## Links
Smithbox is a fork of [DSMapStudio](https://github.com/soulsmods/DSMapStudio).
You can find guides for Smithbox at [soulsmodding.com](https://www.soulsmodding.com/doku.php?id=smithbox).

* **Unpacking the game**: Smithbox doesn't need it, but if you want the files on disk, use [Nuxe](https://github.com/JKAnderson/Nuxe/releases).
* **Event scripts**: [DarkScript3](https://github.com/AinTunez/DarkScript3), an alternative to the EMEVD Editor.
* **NPC and menu scripts**: [ESDLang](https://github.com/thefifthmatt/ESDLang) or [ESDStudio](https://github.com/GompDS/ESDStudio), alternatives to the ESD Editor.

## License
Smithbox is licensed under the [GNU General Public License v3.0 or later](LICENSE).

Smithbox is a fork of DSMapStudio, whose code (Copyright (c) 2018 Katalash, Meowmaritus) is used under the MIT License.
Third-party components and their licenses are listed in [Licenses](src/Smithbox.Data/Licenses), which is also included
in each release. Its "Linux build" section lists what the Linux build adds, including the Oodle 2.9 Linux library,
which is proprietary software from Epic Games Tools.

## Support
If you enjoy Smithbox, feel free to support Vawser, its author, via [Ko-fi](https://ko-fi.com/vawser)!

## Credits (Smithbox)
* Vawser
* nex3
* gixxpunk
* Strackeror
* FireWolf700
* GoogleBen
* LordExelot
* Pear0533
* Metito
* WarpZehpyr
* twistedgwazi
* FeeeeK
* colaaaaaa123
* alson041
* gracenotes
* ivi

## Credits (DSMapStudio)
* Katalash
* philiquaz
* george
* thefifthmatt
* TKGP
* Nordgaren
* [Pav](https://github.com/JohrnaJohrna)
* [Meowmaritus](https://github.com/meowmaritus)
* [PredatorCZ](https://github.com/PredatorCZ)
* [Horkrux](https://github.com/horkrux)
* Shadowth117

## Credits (Linux)
* [SrDeTs](https://github.com/SrDeTs), who started the Linux fork
* [linoodle](https://github.com/McSimp/linoodle) by Will Donohoe, which the Oodle bridge is built on
* [ooz](https://github.com/powzix/ooz) by Powzix, the Kraken decoder in the macOS Oodle-compatible library, and
  [sse2neon](https://github.com/DLTcollab/sse2neon), which runs it on Apple Silicon

## Libraries
Smithbox uses the following libraries and projects:
* [SoulsFormats](https://github.com/JKAnderson/SoulsFormats) - Credit to TKGP
* [SoapstoneLib](https://github.com/soulsmods/SoapstoneLib) - Credit to gracenotes
* [HKLib](https://github.com/The12thAvenger/HKLib) - Credit to The12thAvenger
* [Hexa.NET.ImGui](https://github.com/HexaEngine/Hexa.NET.ImGui) - Credit to JunaMeinhold
* [Tracy Profiler](https://github.com/wolfpld/tracy)
* [Veldrid](https://github.com/veldrid/veldrid)
* [vgmstream](https://github.com/vgmstream/vgmstream)
* [Recast & Detour](https://github.com/recastnavigation/recastnavigation) (NavGen)

## AI disclaimer
Upstream Smithbox notes that Claude Code has been used to generate code and metadata within Smithbox. This Linux port
was also prepared with Claude Code.

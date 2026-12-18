Linux x64 native libraries (Smithbox-For-Linux). See ../README.md.

`scripts/build-native.sh` fills this folder:

| File | From | Committed? |
|---|---|---|
| `libNavGen.so` | built from `src/native/NavGen` (CMake) | no |
| `liboo2corelinux64.so.6`, `.so.8` | built from `src/native/OodleBridge` (needs the game's Windows DLL at runtime) | no |
| `liboo2corelinux64.so.9` | native Oodle 2.9 for Linux (Epic Games Tools; proprietary, shipped as in earlier fork releases) | yes |
| `vgmstream/vgmstream-cli` | official vgmstream r2168 Linux release, SHA-256 pinned (`scripts/fetch-native-deps.sh`) | no |

`libveldrid-spirv.so` is not here: Smithbox.Data copies it from the Veldrid.SPIRV NuGet package during the build.

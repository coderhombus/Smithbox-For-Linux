# Oodle bridge for Linux

Sekiro, Elden Ring, Armored Core VI and Nightreign compress their files with Oodle. The games are Windows builds, so
their folders only hold the Windows library (`oo2core_N_win64.dll`). Smithbox never distributes those DLLs.

| Game | DLL in the game folder | What Smithbox on Linux uses |
|---|---|---|
| Sekiro, Elden Ring | `oo2core_6_win64.dll` | bridge `liboo2corelinux64.so.6` + the game's DLL, or the bundled `.so.9` |
| Armored Core VI | `oo2core_8_win64.dll` | bridge `liboo2corelinux64.so.8` + the game's DLL, or the bundled `.so.9` |
| Nightreign | `oo2core_9_win64.dll` | the bundled native `liboo2corelinux64.so.9` |

Oodle's Kraken format is the same across these versions, so the native Oodle 2.9 library reads and writes every game's
files; the bridges let Smithbox use the exact Oodle version the game ships, as it does on Windows.

SoulsFormats (`Util/Oodle.cs`) tries Oodle 2.6, then 2.8, then 2.9. A bridge whose DLL hasn't been found yet reports
itself unusable (`SmithboxOodleBridge_IsReady`), so Smithbox falls through to the next version instead of failing.

## How the bridge works

`oodle_bridge.cpp` is a small native library that exports the five Oodle functions Smithbox calls
(`OodleLZ_Compress`, `OodleLZ_Decompress`, `OodleLZ_GetCompressedBufferSizeNeeded`, `OodleLZ_GetDecodeBufferSize`,
`OodleLZ_CompressOptions_GetDefault`). On first use it loads the game's Windows DLL with the PE loader from
[linoodle](https://github.com/McSimp/linoodle) (MIT) and forwards every call to it, converting from the Linux (System V)
to the Windows (Microsoft x64) calling convention. Every argument is passed through, so nothing is stubbed out.

It looks for the DLL, in order:

1. beside the bridge itself;
2. in `$SMITHBOX_OODLE_DLL_DIR`;
3. in `$XDG_DATA_HOME/Smithbox/v3/Oodle/` (default `~/.local/share/Smithbox/v3/Oodle/`);
4. in the current directory.

Set `SMITHBOX_OODLE_DEBUG=1` to have the bridge report on stderr when it can't find the DLL.

When a project for an Oodle game is loaded, Smithbox copies the DLL from the game folder beside the bridge, or into
the per-user folder when the program folder is read-only (system packages, AppImage, Flatpak).
`scripts/linoodle-setup.sh` does the same ahead of time, from your Steam libraries.

## Building

```bash
scripts/build-oodle-bridge.sh
```

This fetches linoodle at a pinned commit (with its pe-parse submodule), builds both bridges with CMake and writes them
to `src/Smithbox.Data/Native/linux-x64/`, which a `Release-linux` build copies into the program folder. `make build`
runs it when CMake and a C++ compiler are installed.

## Differences from the earlier linoodle recipe

Earlier releases of this fork built linoodle itself with three functions stubbed out:
`OodleLZ_GetDecodeBufferSize` and `OodleLZ_GetCompressedBufferSizeNeeded` returned 0, and
`OodleLZ_CompressOptions_GetDefault` returned a null pointer. SoulsFormats sizes its buffers from the first two and
reads the options from the third, so decompressing through it overran the heap and saving crashed. The bridge forwards
those calls to the DLL instead.

## Testing

The bridge was tested on Linux with a synthetic stand-in DLL (built with MinGW, exporting the Oodle 2.6 signatures,
with a trivial reversible codec; it is not Oodle). The test checked that a DCX_KRAK compress/decompress through
SoulsFormats goes through the stand-in and round-trips, that options and the 14th (stack-passed) argument arrive
intact, and that Smithbox falls back cleanly when the DLL is missing, appears later, or sits in the per-user folder.
It has not been run against a real `oo2core_6_win64.dll` or `oo2core_8_win64.dll`, which need a game install.

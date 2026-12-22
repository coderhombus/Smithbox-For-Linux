# Smithbox Oodle-compatible library (macOS)

Sekiro, Elden Ring, Armored Core VI and Nightreign compress most of their files with Oodle (Kraken). The games ship
Oodle only as a Windows DLL (`oo2core_*_win64.dll`). It can't run on macOS, and there is no macOS Oodle to copy.
On Linux the Oodle bridge (`src/native/OodleBridge`) runs that DLL. On Apple Silicon it can't: the DLL is x86-64
Windows code.

`libSmithboxOodleCompat.dylib` takes the five Oodle calls Smithbox makes
(`Andre/SoulsFormats/SoulsFormats/Util/Oodle29.cs`). SoulsFormats loads it in place of a missing
`liboo2coremac64.2.9.dylib` (`Oodle.FindLibrary`). A real macOS Oodle in the program folder or in
`~/Library/Application Support/Smithbox/v3/Oodle` still takes precedence.

* **Reading:** uses the open-source [ooz](https://github.com/powzix/ooz) decoder, which reads Kraken, Mermaid,
  Selkie, Leviathan, LZNA and BitKnit.
* **Writing:** doesn't compress. Each 256 KiB block is written the way Oodle itself writes data it can't
  compress: the bytes `CC 06` (uncompressed block, decoder restart, Kraken), then the raw data. Any Oodle decoder,
  and so the game, reads it, but the file is about as large as its contents.

ooz isn't hardened against malicious input ("not fuzz safe", in its author's words). Smithbox only feeds it the
files of a game folder you chose.

## Sources

| Folder | What | Version | Licence |
| --- | --- | --- | --- |
| `third_party/ooz` | Kraken, Mermaid, Selkie, Leviathan, LZNA and BitKnit decoder | [powzix/ooz](https://github.com/powzix/ooz) commit `05038060aa68f9187ae9923b2388ca8db40e58d1` | GPL-3.0-or-later (`third_party/ooz/COPYING`) |
| `third_party/sse2neon` | SSE intrinsics on ARM NEON, for the decoder on Apple Silicon | [DLTcollab/sse2neon](https://github.com/DLTcollab/sse2neon) v1.9.1 (`sse2neon.h` SHA-256 `78632498a57bf7e080e84cb8d74c47ce93b204cece77eab79de2908eb8bc92ed`) | MIT (`third_party/sse2neon/LICENSE`) |

Changes to ooz, as the GPL asks:

* `stdafx.h` is replaced. The original was an MSVC precompiled header that included `Windows.h`, `tchar.h` and
  `intrin.h`. The replacement defines the same types and the MSVC built-ins the decoder uses (`_BitScanForward`,
  `_BitScanReverse`, `_rotl`, `_byteswap_*`, `__forceinline`) for Clang and GCC, and includes sse2neon on arm64.
* `kraken.cpp` stops after `Kraken_Decompress`: ooz's command-line tool, which loads Windows DLLs, is left out.
* `kraken.cpp`, `Kraken_DecodeStep`: a block whose header has the restart flag is decoded as a stream of its own.
  Its window, and with it the "first 8 bytes are stored" rule and how far back matches reach, starts at that block.
  Oodle sets the flag on every 256 KiB block when it compresses with `seekChunkReset`, which the FromSoftware games
  use and Smithbox asks for. Upstream ooz decoded such streams wrongly from the third block on.
* `lzna.cpp` and `bitknit.cpp` are unchanged.

## Tests

`make test-oodle-compat` builds the library with its tests:

* `tests/checkvec.cpp` decodes every file in `tests/vectors`. These are made by real Oodle 2.9 (`tests/genvec.c`)
  from **synthetic** content (`tests/synth.h`), never game data. Each result is compared with the content,
  regenerated from the file name, and the stored writer is checked by a round trip. This runs anywhere, including
  the macOS CI job on Apple Silicon.
* `tests/crosscheck.c`, on x86-64 Linux only, cross-checks against the real Oodle 2.9 that ships with the Linux
  build, in both directions. Real Oodle compresses synthetic buffers (Kraken, Mermaid, Selkie, Leviathan; levels
  -2 to 8; with and without seek chunk reset; 1 byte to 4 MB) and this library decodes them. Then real Oodle decodes
  what this library writes.

The games' own files were written by Oodle 2.6, not 2.9. ooz was written for that generation of Oodle, but only real
game files can confirm it reads them.

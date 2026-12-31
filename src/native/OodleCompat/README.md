# Smithbox Oodle-compatible library (macOS and Linux arm64)

Sekiro, Elden Ring, Armored Core VI and Nightreign compress most of their files with Oodle (Kraken). The games ship
Oodle only as a Windows DLL (`oo2core_*_win64.dll`). It can't run on macOS, and there is no macOS Oodle to copy.
On x86-64 Linux the Oodle bridge (`src/native/OodleBridge`) runs that DLL, and Oodle's own Linux library is bundled.
On Apple Silicon neither works, under macOS or under Linux (Asahi Linux): both are x86-64 code.

`libSmithboxOodleCompat.dylib` (macOS) or `libSmithboxOodleCompat.so` (Linux on arm64) takes the five Oodle calls
Smithbox makes (`Andre/SoulsFormats/SoulsFormats/Util/Oodle29.cs`). SoulsFormats loads it in place of a missing
`liboo2coremac64.2.9.dylib` or `liboo2corelinux64.so.9` (`Oodle.FindLibrary`, `Oodle.NeedsCompatLibrary`). A real
Oodle for the platform in the program folder or in Smithbox's `Oodle` settings folder still takes precedence; on Linux
arm64 an x86-64 `liboo2corelinux64.so.9`, which can't load, is skipped.

* **Reading:** uses the open-source [ooz](https://github.com/powzix/ooz) decoder, which reads Kraken, Mermaid,
  Selkie, Leviathan, LZNA and BitKnit, and Smithbox's own LZB16 decoder (`lzb16.cpp`). Some of the games' small files
  are LZB16, an older LZ4-like Oodle format that ooz doesn't read (in Elden Ring, for example, some of
  `asset/aeg/*/*.geombnd.dcx`).
* **Writing:** doesn't compress. Each 256 KiB block is written the way Oodle itself writes data it can't
  compress: the bytes `CC 06` (uncompressed block, decoder restart, Kraken), then the raw data. Any Oodle decoder,
  and so the game, reads it, but the file is about as large as its contents.

ooz isn't hardened against malicious input ("not fuzz safe", in its author's words). Smithbox only feeds it the
files of a game folder you chose.

## LZB16

The format isn't published. `lzb16.cpp` was written from what the real Oodle 2.9 library (the one bundled with the
Linux build) writes for chosen **synthetic** inputs: runs of random literals followed by a copy of a chosen length
from a chosen distance, at the start, middle and end of a stream. The format is described at the top of
`lzb16.cpp`. It is checked against that library by `tests/crosscheck.c` (every size and kind there, as LZB16 and as
"None"), and `tests/vectors` holds LZB16 streams written by it. Elden Ring's files were written by Oodle 2.6. The
start of one of them (`aeg003_304.geombnd.dcx`, supplied by the maintainer) decodes to a well-formed BND4 header.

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
* `kraken.cpp`, `Kraken_ParseHeader` and `Kraken_DecodeStep`: decoder type 2 (LZB16) is accepted and decoded by
  `lzb16.cpp`. Its 16 KiB quanta use ooz's existing quantum header parsing (`LZNA_ParseQuantumHeader`).
* `kraken.cpp`, `Kraken_DecodeStep`: per-block checksums (Oodle's `sendQuantumCRCs`) are no longer checked.
  `Kraken_GetCrc` is an unimplemented stub in ooz that returns 0, so every block with a checksum failed to decode
  (Smithbox reported "Oodle decompression failed (result 0 ...)" for such game files). Smithbox calls Oodle with
  `OodleLZ_CheckCRC_No`, which skips them too.
* `kraken.cpp`, `lzna.cpp`, `bitknit.cpp`: integers are read and written at any byte address through casts such as
  `*(uint64*)p`. Those now use the unaligned, may-alias types `uint64_u`, `uint32_u` and `uint16_u` (`stdafx.h`).
  A `uint64*` is assumed to be 8-byte aligned, so GCC -O3 concluded that two copies 11 bytes apart couldn't overlap
  and vectorized a Leviathan match copy whose source overlaps its destination, leaving bytes unwritten. The machine
  code is otherwise the same.
* `kraken.cpp`, the Leviathan literal modes: the last offset is a signed `intptr_t` rather than `size_t` (it is a
  negative distance; adding a huge unsigned value to a pointer is undefined).

## Tests

`make test-oodle-compat` builds the library with its tests:

* `tests/checkvec.cpp` decodes every file in `tests/vectors`. These are made by real Oodle 2.9 (`tests/genvec.c`)
  from **synthetic** content (`tests/synth.h`), never game data. Each result is compared with the content,
  regenerated from the file name, and the stored writer is checked by a round trip. This runs anywhere, including
  the macOS CI job on Apple Silicon.
* `tests/crosscheck.c`, on x86-64 Linux only, cross-checks against the real Oodle 2.9 that ships with the Linux
  build, in both directions. Real Oodle compresses synthetic buffers (Kraken, Mermaid, Selkie, Leviathan; levels
  -2 to 8; with and without seek chunk reset; 1 byte to 4 MB) and this library decodes them. Then real Oodle decodes
  what this library writes. A second sweep covers small inputs (16 bytes to 4 KB, like many of the games' files) at
  every level from -4 to 9, with and without per-block checksums.
* `OodleLZ_Decompress` fills its decode buffer with a fixed non-zero byte first, so a byte the decoder fails to write
  can't pass as a zero from fresh memory. The vectors whose names have `r2` carry per-block checksums.

The games' own files were written by Oodle 2.6, not 2.9. ooz was written for that generation of Oodle, but only real
game files can confirm it reads them.

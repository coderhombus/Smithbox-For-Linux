// Smithbox Oodle-compatible library for platforms with no Oodle (macOS, and Linux on arm64 such as Asahi Linux).
//
// Exports the five OodleLZ functions SoulsFormats calls (Andre/SoulsFormats/SoulsFormats/Util/Oodle29.cs):
//  * Decompression is the ooz decoder (third_party/ooz, GPL-3.0-or-later), which reads Kraken, Mermaid, Selkie,
//    Leviathan, LZNA and BitKnit streams.
//  * Compression stores the data instead: each 256 KiB block is written as Oodle itself writes data it can't
//    compress, a two-byte block header (0xCC: uncompressed, decoder restart; 0x06: Kraken) and the raw bytes. Any
//    Oodle decoder reads it, but the file is as large as its contents.
// SmithboxOodleCompat_StoresOnly lets Smithbox say so.

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

int Kraken_Decompress(const unsigned char *src, size_t src_len, unsigned char *dst, size_t dst_len);

#if defined(_WIN32)
#  define EXPORT extern "C" __declspec(dllexport)
#else
#  define EXPORT extern "C" __attribute__((visibility("default")))
#endif

static const int64_t BlockSize = 0x40000;
static const int64_t DecoderOverrun = 64; // ooz writes up to this far past the end of its output

// OodleLZ_CompressOptions as SoulsFormats marshals it (Oodle.OodleLZ_CompressOptions): read, never used here.
struct CompressOptions {
  uint32_t verbosity; int32_t minMatchLen; int32_t seekChunkReset; int32_t seekChunkLen; int32_t profile;
  int32_t dictionarySize; int32_t spaceSpeedTradeoffBytes; int32_t maxHuffmansPerChunk; int32_t sendQuantumCRCs;
  int32_t maxLocalDictionarySize; int32_t makeLongRangeMatcher; int32_t matchTableSizeLog2;
};
static CompressOptions DefaultOptions = { 0, 0, 0, (int32_t)BlockSize, 0, 0, 256, 1, 0, 0, 0, 0 };

EXPORT int32_t SmithboxOodleCompat_StoresOnly() { return 1; }

EXPORT void *OodleLZ_CompressOptions_GetDefault() { return &DefaultOptions; }

EXPORT int64_t OodleLZ_GetCompressedBufferSizeNeeded(uint8_t, int64_t rawSize) {
  if (rawSize < 0) return 0;
  return rawSize + 2 * ((rawSize + BlockSize - 1) / BlockSize + 1) + 16;
}

EXPORT int64_t OodleLZ_GetDecodeBufferSize(uint8_t, int64_t rawSize, int32_t) {
  return rawSize < 0 ? 0 : rawSize + DecoderOverrun;
}

EXPORT int64_t OodleLZ_Compress(int32_t /*compressor*/, const uint8_t *raw, int64_t rawLen, uint8_t *comp,
                                int32_t /*level*/, const void *, const void *, const void *, void *, int64_t) {
  if (!raw || !comp || rawLen < 0) return 0;
  int64_t written = 0;
  for (int64_t offset = 0; offset < rawLen; offset += BlockSize) {
    int64_t n = rawLen - offset < BlockSize ? rawLen - offset : BlockSize;
    comp[written++] = 0xCC;
    comp[written++] = 0x06;
    memcpy(comp + written, raw + offset, (size_t)n);
    written += n;
  }
  return written;
}

EXPORT int64_t OodleLZ_Decompress(const uint8_t *comp, int64_t compLen, uint8_t *raw, int64_t rawLen,
                                  int32_t, int32_t, int32_t, void *, int64_t, void *, void *, void *, int64_t, int32_t) {
  if (!comp || !raw || compLen <= 0 || rawLen <= 0) return 0;
  // Decoded into a padded buffer: the caller's may be exactly rawLen long
  uint8_t *buffer = (uint8_t *)malloc((size_t)(rawLen + DecoderOverrun));
  if (!buffer) return 0;
  // A fixed non-zero fill: a byte the decoder failed to write is then always wrong, never a lucky zero from fresh
  // memory (this hid a decoder bug from the tests, whose data is mostly zeros)
  memset(buffer, 0xA5, (size_t)(rawLen + DecoderOverrun));
  int result = Kraken_Decompress(comp, (size_t)compLen, buffer, (size_t)rawLen);
  if (result != rawLen) {
    free(buffer);
    return 0;
  }
  memcpy(raw, buffer, (size_t)rawLen);
  free(buffer);
  return rawLen;
}

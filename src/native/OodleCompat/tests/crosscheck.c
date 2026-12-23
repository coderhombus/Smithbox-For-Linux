/*
 * Cross-check of the Smithbox Oodle-compatible library against a real Oodle library (2.9), with SYNTHETIC data only
 * (generated buffers below, no game files):
 *   1. real Oodle compresses (Kraken, Mermaid, Selkie, Leviathan, LZB16, None; several levels) -> compat library decompresses
 *      (and small inputs at every level, with and without per-block checksums)
 *   2. compat library "compresses" (stored blocks) -> real Oodle decompresses
 * Usage: crosscheck <real liboo2core> <compat library>. Exits non-zero on any mismatch.
 */
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int64_t (*compress_t)(int, const void *, int64_t, void *, int, const void *, void *, void *, void *, int64_t);
typedef int64_t (*decompress_t)(const void *, int64_t, void *, int64_t, int, int, int, void *, int64_t, void *, void *,
                                void *, int64_t, int);
typedef void *(*getdefault_t)(void);
typedef int64_t (*bufsize_t)(uint8_t, int64_t);

struct Lib { compress_t compress; decompress_t decompress; getdefault_t opts; bufsize_t compbuf; };

static struct Lib load(const char *path) {
  void *h = dlopen(path, RTLD_NOW | RTLD_LOCAL);
  if (!h) { fprintf(stderr, "dlopen %s: %s\n", path, dlerror()); exit(2); }
  struct Lib l = { (compress_t)dlsym(h, "OodleLZ_Compress"), (decompress_t)dlsym(h, "OodleLZ_Decompress"),
                   (getdefault_t)dlsym(h, "OodleLZ_CompressOptions_GetDefault"),
                   (bufsize_t)dlsym(h, "OodleLZ_GetCompressedBufferSizeNeeded") };
  if (!l.compress || !l.decompress || !l.opts || !l.compbuf) { fprintf(stderr, "missing export in %s\n", path); exit(2); }
  return l;
}

#include "synth.h"
#define fill synth_fill

int main(int argc, char **argv) {
  if (argc != 3) { fprintf(stderr, "usage: crosscheck <real oodle> <compat>\n"); return 2; }
  struct Lib real = load(argv[1]), compat = load(argv[2]);
  const int64_t sizes[] = { 1, 7, 100, 4096, 65535, 0x3FFFF, 0x40000, 0x40001, 300000, 0x80000, 1500000, 4200000 };
  const int compressors[] = { 8, 9, 11, 13, 4, 3 };     /* Kraken, Mermaid, Selkie, Leviathan, LZB16, None */
  const int ncompressors = (int)(sizeof compressors / sizeof *compressors);
  const char *names[] = { "Kraken", "Mermaid", "Selkie", "Leviathan", "LZB16", "None" };
  const int levels[] = { -2, 1, 4, 6, 8 };
  int checks = 0, failures = 0;

  /* Smithbox's options (Oodle29.cs): seekChunkReset on, 256 KiB seek chunks */
  uint8_t options[64];
  memcpy(options, real.opts(), 48);
  int32_t one = 1, seek = 0x40000;
  memcpy(options + 8, &one, 4);
  memcpy(options + 12, &seek, 4);

  for (size_t s = 0; s < sizeof sizes / sizeof *sizes; s++) {
    int64_t n = sizes[s];
    uint8_t *raw = malloc(n), *comp = malloc(real.compbuf(0, n) + compat.compbuf(0, n)), *out = malloc(n + 64);
    for (int kind = 0; kind < 5; kind++) {
      fill(raw, n, kind);

      for (int c = 0; c < ncompressors; c++) for (int l = 0; l < 5; l++) {
        int64_t clen = real.compress(compressors[c], raw, n, comp, levels[l], options, 0, 0, 0, 0);
        if (clen <= 0) { printf("real Oodle failed: %s level %d size %lld\n", names[c], levels[l], (long long)n); failures++; continue; }
        memset(out, 0xAB, n);
        int64_t r = compat.decompress(comp, clen, out, n, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3);
        checks++;
        if (r != n || memcmp(out, raw, n)) {
          failures++;
          printf("FAIL decode %s level %d kind %d size %lld (%lld -> %lld)\n", names[c], levels[l], kind, (long long)n,
                 (long long)clen, (long long)r);
        }
      }

      int64_t slen = compat.compress(8, raw, n, comp, 6, 0, 0, 0, 0, 0);
      memset(out, 0xAB, n);
      int64_t r = real.decompress(comp, slen, out, n, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3);
      checks++;
      if (r != n || memcmp(out, raw, n)) {
        failures++;
        printf("FAIL stored -> real Oodle kind %d size %lld (%lld -> %lld)\n", kind, (long long)n, (long long)slen, (long long)r);
      }
    }
    free(raw); free(comp); free(out);
  }

  /* Small inputs (the games have many files of a few hundred bytes) at every level, with and without per-block
     checksums (sendQuantumCRCs, options offset 32): this sweep found two decoder bugs that the larger sizes missed */
  {
    uint8_t raw[4096], comp[16384], out[4096 + 64], crcopts[64];
    memcpy(crcopts, options, 64);
    for (int crc = 0; crc < 2; crc++) {
      memcpy(crcopts + 32, &crc, 4);
      for (int64_t n = 16; n <= 4096; n += 80) for (int kind = 0; kind < 6; kind++) {
        fill(raw, n, kind);
        for (int c = 0; c < ncompressors; c++) for (int level = -4; level <= 9; level++) {
          int64_t clen = real.compress(compressors[c], raw, n, comp, level, crcopts, 0, 0, 0, 0);
          if (clen <= 0) continue;
          memset(out, 0xAB, n);
          int64_t r = compat.decompress(comp, clen, out, n, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3);
          checks++;
          if (r != n || memcmp(out, raw, n)) {
            if (failures++ < 20)
              printf("FAIL small decode %s level %d kind %d size %lld crc %d (%lld -> %lld)\n", names[c], level, kind,
                     (long long)n, crc, (long long)clen, (long long)r);
          }
        }
      }
    }
  }
  printf("%d checks, %d failures\n", checks, failures);
  return failures != 0;
}

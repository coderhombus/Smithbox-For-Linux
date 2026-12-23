/*
 * Writes the test vectors in vectors/: SYNTHETIC content (synth.h) compressed by a real Oodle library, as Smithbox
 * calls it (seekChunkReset on, 256 KiB chunks) and without options. The file name holds everything needed to
 * regenerate the input: c<compressor>_l<level>_r<reset>_k<kind>_n<size>.oodle, where reset is 0 (no options),
 * 1 (Smithbox's options) or 2 (Smithbox's options plus per-block checksums, sendQuantumCRCs). Needs real Oodle
 * (x86-64 Linux):
 *   genvec <liboo2corelinux64.so.9> <output folder>
 */
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "synth.h"
typedef int64_t (*compress_t)(int, const void *, int64_t, void *, int, const void *, void *, void *, void *, int64_t);
typedef void *(*getdefault_t)(void);
int main(int argc, char **argv) {
  if (argc != 3) return 2;
  void *h = dlopen(argv[1], RTLD_NOW);
  if (!h) { fprintf(stderr, "%s\n", dlerror()); return 2; }
  compress_t c = (compress_t)dlsym(h, "OodleLZ_Compress");
  getdefault_t g = (getdefault_t)dlsym(h, "OodleLZ_CompressOptions_GetDefault");
  uint8_t opt[64]; memcpy(opt, g(), 48);
  int32_t one = 1, seek = 0x40000; memcpy(opt + 8, &one, 4); memcpy(opt + 12, &seek, 4);
  const struct { int kind; int64_t size; } inputs[] = { { 0, 4096 }, { 1, 100 }, { 1, 30000 }, { 2, 0x40001 },
                                                        { 2, 700000 }, { 4, 60000 }, { 4, 0x80001 } };
  const int comps[] = { 8, 9, 11, 13 }, levels[] = { -2, 4, 8 };
  int count = 0;
  for (size_t in = 0; in < sizeof inputs / sizeof *inputs; in++) {
    int64_t n = inputs[in].size; uint8_t *raw = malloc(n), *out = malloc(n * 2 + 65536);
    synth_fill(raw, n, inputs[in].kind);
    for (int ci = 0; ci < 4; ci++) for (int li = 0; li < 3; li++) for (int reset = 0; reset < 2; reset++) {
      // Inputs of three or more blocks only as Smithbox and the games compress (seek chunk reset), at levels 4 and 8,
      // to keep the committed set small; crosscheck.c covers the rest against real Oodle
      if (n > 0x40001 && (!reset || levels[li] < 4)) continue;
      int64_t len = c(comps[ci], raw, n, out, levels[li], reset ? opt : NULL, 0, 0, 0, 0);
      char p[512];
      snprintf(p, sizeof p, "%s/c%d_l%d_r%d_k%d_n%lld.oodle", argv[2], comps[ci], levels[li], reset, inputs[in].kind, (long long)n);
      FILE *f = fopen(p, "wb"); fwrite(out, 1, len, f); fclose(f); count++;
    }
    free(raw); free(out);
  }

  // Small inputs that once failed (or, for LZB16, weren't supported): Leviathan on a small binder-like buffer (ooz's misaligned 64-bit copies let GCC -O3
  // vectorize an overlapping match copy), and streams with per-block checksums (ooz compared them with a stub)
  uint8_t crcopt[64]; memcpy(crcopt, opt, 64);
  memcpy(crcopt + 32, &one, 4);
  const struct { int comp, level, reset, kind; int64_t size; } extra[] = {
    { 13, 9, 1, 5, 1664 }, { 13, 5, 1, 5, 2528 }, { 13, 5, 2, 5, 2528 }, { 8, 9, 1, 5, 1664 },
    { 8, 4, 2, 1, 272 }, { 8, 8, 2, 1, 30000 }, { 9, 4, 2, 5, 1664 }, { 11, 4, 2, 5, 1664 }, { 13, 8, 2, 4, 60000  },
    // LZB16 (compressor 4), which some of the games' small files use, and None (3): small, several quanta, two blocks
    { 4, 4, 1, 5, 784 }, { 4, 8, 1, 5, 1664 }, { 4, 4, 1, 2, 500 }, { 4, 8, 1, 4, 4096 }, { 4, 4, 1, 1, 30000 },
    { 4, 8, 1, 2, 0x40001 }, { 4, 4, 0, 4, 20000 }, { 3, 4, 1, 0, 100 } };
  for (size_t e = 0; e < sizeof extra / sizeof *extra; e++) {
    int64_t n = extra[e].size; uint8_t *raw = malloc(n), *out = malloc(n * 2 + 65536);
    synth_fill(raw, n, extra[e].kind);
    int64_t len = c(extra[e].comp, raw, n, out, extra[e].level, extra[e].reset == 2 ? crcopt : opt, 0, 0, 0, 0);
    char p[512];
    snprintf(p, sizeof p, "%s/c%d_l%d_r%d_k%d_n%lld.oodle", argv[2], extra[e].comp, extra[e].level, extra[e].reset,
             extra[e].kind, (long long)n);
    FILE *f = fopen(p, "wb"); fwrite(out, 1, len, f); fclose(f); count++;
    free(raw); free(out);
  }
  printf("%d vectors\n", count);
  return 0;
}

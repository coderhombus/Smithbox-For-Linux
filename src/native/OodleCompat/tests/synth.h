/* SYNTHETIC test content for the Oodle compatibility tests: generated, never game data.
   kind 0: pseudo-random bytes, 1: text-like, 2: repeating 16 KiB pattern, 3: zeros, 4: struct-like records,
   5: small-binder-like (a short header, mostly zeros, a made-up path string every 96 bytes) */
#pragma once
#include <stdint.h>
#include <string.h>
static void synth_fill(uint8_t *p, int64_t n, int kind) {
  static const char *words[] = { "param", "row", "equip", "gem", "weapon", "0x", "flag", " ", "\n", "id=", "value" };
  uint32_t rng = 12345u + (uint32_t)kind;
#define SYNTH_NEXT() (rng = rng * 1103515245u + 12345u, rng >> 8)
  if (kind == 5) {
    static const char path[] = "N:\\SYNTH\\data\\test\\asset\\abc\\abc000\\abc000_000\\sib\\abc000_000.synthfile";
    for (int64_t i = 0; i < n; i++) p[i] = (i < 64 && i % 4 == 0) ? (uint8_t)(SYNTH_NEXT() & 0x1F) : 0;
    for (int64_t i = 64; i + 80 < n; i += 96) {
      memcpy(p + i, path, sizeof path - 1);
      p[i + 40] = (uint8_t)('0' + SYNTH_NEXT() % 10);
      p[i + 41] = (uint8_t)('0' + SYNTH_NEXT() % 10);
    }
    return;
  }
  for (int64_t i = 0; i < n; i++) {
    switch (kind) {
      case 0: p[i] = (uint8_t)SYNTH_NEXT(); break;
      case 1: { const char *w = words[SYNTH_NEXT() % 11]; while (*w && i < n) p[i++] = (uint8_t)*w++; i--; } break;
      case 2: p[i] = (uint8_t)((i % 64 < 16) ? i / 64 : 0); break;
      case 3: p[i] = 0; break;
      default: p[i] = (i % 64 < 16) ? (uint8_t)(i / 64) : (i % 64 < 20 ? (uint8_t)SYNTH_NEXT() : 0); break;
    }
  }
#undef SYNTH_NEXT
}

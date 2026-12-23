// Smithbox: decoder for Oodle's LZB16 format (stream decoder type 2), which ooz doesn't support.
// Copyright (C) Smithbox contributors. GPL-3.0-or-later, like the rest of Smithbox.
//
// Some small files in the FromSoftware games are LZB16 (for example Elden Ring's asset/aeg/*.geombnd.dcx). The format
// isn't published. This was worked out from the output of the real Oodle 2.9 library given chosen SYNTHETIC inputs,
// and is checked against it (tests/crosscheck.c); see README.md. Blocks and 16 KiB quantum headers are ooz's
// (Kraken_DecodeStep, LZNA_ParseQuantumHeader); this decodes the body of one quantum:
//
//   token          low nibble: literal count, 15 = more (a var follows)
//                  high nibble: match length - 4; 15 = long or short form (below)
//   literals
//   match          high nibble < 15: offset, 16-bit little-endian, length = nibble + 4
//                  high nibble 15, then a byte b:
//                    b >= 0x80: short form, offset b & 7 (1 to 7), length ((b >> 3) & 15) + 4, 15 = 19 + var
//                    b <  0x80: length 19 + b, then the offset (16-bit LE); b == 0x7F adds a var after the offset
//   var            one byte below 0xC0, else ((b & 0x3F) << 8) | next byte
//
// The quantum ends when its output is full, after a token's literals or after a match. It ends with at least 8 literals,
// whose token may give one more than there are (9 for 8): the last literal run is what is left of the output.
#include <stddef.h>
#include <stdint.h>
#include <string.h>

static bool Lzb16_ReadVar(const uint8_t *&src, const uint8_t *src_end, size_t &value) {
  if (src >= src_end) return false;
  uint32_t b = *src++;
  if (b < 0xC0) { value = b; return true; }
  if (src >= src_end) return false;
  value = ((size_t)(b & 0x3F) << 8) | *src++;
  return true;
}

// Decodes one quantum into [dst, dst_end); matches may reach back to window_start. Returns the number of source bytes
// used, or -1 if the data is invalid.
int Lzb16_DecodeQuantum(uint8_t *dst, uint8_t *dst_end, uint8_t *window_start, const uint8_t *src,
                        const uint8_t *src_end) {
  const uint8_t *src_in = src;
  while (dst < dst_end) {
    if (src >= src_end) return -1;
    uint32_t token = *src++;

    size_t lits = token & 15, extra;
    if (lits == 15) {
      if (!Lzb16_ReadVar(src, src_end, extra)) return -1;
      lits += extra;
    }
    // A quantum always ends with at least 8 literals, and Oodle writes 9 in the token for 8 of them too: the last
    // literal run is what's left of the output
    if (lits > (size_t)(dst_end - dst)) lits = (size_t)(dst_end - dst);
    if (lits > (size_t)(src_end - src)) return -1;
    memcpy(dst, src, lits);
    dst += lits, src += lits;
    if (dst == dst_end) break;

    size_t len = token >> 4, offs;
    if (len < 15) {
      if (src_end - src < 2) return -1;
      offs = src[0] | (size_t)src[1] << 8;
      src += 2;
      len += 4;
    } else {
      if (src >= src_end) return -1;
      uint32_t b = *src++;
      if (b & 0x80) {
        offs = b & 7;
        len = (b >> 3) & 15;
        if (len == 15) {
          if (!Lzb16_ReadVar(src, src_end, extra)) return -1;
          len = 19 + extra;
        } else {
          len += 4;
        }
      } else {
        len = 19 + b;
        if (src_end - src < 2) return -1;
        offs = src[0] | (size_t)src[1] << 8;
        src += 2;
        if (b == 0x7F) {
          if (!Lzb16_ReadVar(src, src_end, extra)) return -1;
          len += extra;
        }
      }
    }
    if (offs == 0 || offs > (size_t)(dst - window_start) || len > (size_t)(dst_end - dst)) return -1;
    // Byte by byte: the source may overlap what this match writes (offsets 1 to 7 repeat a short pattern)
    const uint8_t *from = dst - offs;
    for (size_t i = 0; i < len; i++) dst[i] = from[i];
    dst += len;
  }
  return (int)(src - src_in);
}

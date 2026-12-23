// Smithbox: replaces ooz's MSVC precompiled header (stdafx.h, which included Windows.h, tchar.h and intrin.h) so the
// decoder builds with Clang and GCC on macOS and Linux, on arm64 (through sse2neon) and x86-64. The decoder sources
// themselves have a few changes, listed in README.md (the larger ones are marked "Smithbox:").
#pragma once

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
#include <assert.h>

#if defined(__aarch64__) || defined(_M_ARM64)
#  include "../sse2neon/sse2neon.h"
#else
#  include <immintrin.h>
#endif

typedef unsigned char byte;
typedef unsigned char uint8;
typedef unsigned int uint32;
typedef unsigned long long uint64;
typedef signed long long int64;
typedef signed int int32;
typedef unsigned short uint16;
typedef signed short int16;
typedef unsigned int uint;

// Smithbox: ooz reads and writes integers through casts such as *(uint64*)p at any byte address. A uint64* is assumed
// to be 8-byte aligned, so the optimizer may conclude that two such accesses 11 bytes apart can't overlap. GCC -O3
// then vectorized a match copy whose source overlaps its destination and dropped bytes. The sources use these
// unaligned, may-alias types instead (same machine code: x86-64 and arm64 load and store unaligned).
typedef uint64 __attribute__((aligned(1), may_alias)) uint64_u;
typedef uint32 __attribute__((aligned(1), may_alias)) uint32_u;
typedef uint16 __attribute__((aligned(1), may_alias)) uint16_u;

#ifndef __forceinline
#  define __forceinline inline __attribute__((always_inline))
#endif

// MSVC leaves *index unchanged and returns 0 for a zero input. ooz passes unsigned long and uint32 indexes.
template <typename T> static inline unsigned char _BitScanReverse(T *index, uint32 mask) {
  if (mask == 0) return 0;
  *index = (T)(31 - __builtin_clz(mask));
  return 1;
}
template <typename T> static inline unsigned char _BitScanForward(T *index, uint32 mask) {
  if (mask == 0) return 0;
  *index = (T)__builtin_ctz(mask);
  return 1;
}

// x86 compilers provide _rotl (as a macro, in ia32intrin.h); arm64 ones don't
#ifndef _rotl
static inline uint32 smithbox_rotl(uint32 value, int shift) {
  shift &= 31;
  return shift == 0 ? value : (value << shift) | (value >> (32 - shift));
}
#  define _rotl smithbox_rotl
#endif

#define _byteswap_ushort(x) __builtin_bswap16((uint16)(x))
#define _byteswap_ulong(x) __builtin_bswap32((uint32)(x))
#define _byteswap_uint64(x) __builtin_bswap64((uint64)(x))

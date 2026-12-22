/*
 * Runs anywhere the library builds (the macOS CI job included): decodes every vectors/*.oodle with the library's
 * OodleLZ_Decompress and compares it with the SYNTHETIC input regenerated from the file name (see genvec.c), then
 * checks the stored writer round trip. Exits non-zero on any mismatch.
 */
#include <dirent.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string>
#include <vector>
#include "synth.h"
extern "C" int64_t OodleLZ_Decompress(const uint8_t *, int64_t, uint8_t *, int64_t, int32_t, int32_t, int32_t, void *,
                                      int64_t, void *, void *, void *, int64_t, int32_t);
extern "C" int64_t OodleLZ_Compress(int32_t, const uint8_t *, int64_t, uint8_t *, int32_t, const void *, const void *,
                                    const void *, void *, int64_t);
extern "C" int64_t OodleLZ_GetCompressedBufferSizeNeeded(uint8_t, int64_t);

static std::vector<uint8_t> readFile(const std::string &path) {
  std::vector<uint8_t> data;
  FILE *f = fopen(path.c_str(), "rb");
  if (!f) return data;
  fseek(f, 0, SEEK_END); data.resize((size_t)ftell(f)); fseek(f, 0, SEEK_SET);
  if (!data.empty() && fread(data.data(), 1, data.size(), f) != data.size()) data.clear();
  fclose(f);
  return data;
}

int main(int argc, char **argv) {
  if (argc != 2) { fprintf(stderr, "usage: checkvec <vectors folder>\n"); return 2; }
  DIR *dir = opendir(argv[1]);
  if (!dir) { fprintf(stderr, "no folder %s\n", argv[1]); return 2; }
  int checks = 0, failures = 0;
  for (dirent *e; (e = readdir(dir)) != nullptr;) {
    std::string name = e->d_name;
    int comp, level, reset, kind; long long size;
    if (sscanf(name.c_str(), "c%d_l%d_r%d_k%d_n%lld.oodle", &comp, &level, &reset, &kind, &size) != 5) continue;
    std::vector<uint8_t> raw((size_t)size), out((size_t)size), compressed = readFile(std::string(argv[1]) + "/" + name);
    synth_fill(raw.data(), size, kind);

    int64_t r = OodleLZ_Decompress(compressed.data(), (int64_t)compressed.size(), out.data(), size, 1, 0, 0, nullptr, 0,
                                   nullptr, nullptr, nullptr, 0, 3);
    checks++;
    if (r != size || out != raw) { failures++; printf("FAIL decode %s (result %lld)\n", name.c_str(), (long long)r); }

    std::vector<uint8_t> stored((size_t)OodleLZ_GetCompressedBufferSizeNeeded(0, size)), back((size_t)size);
    int64_t s = OodleLZ_Compress(8, raw.data(), size, stored.data(), 6, nullptr, nullptr, nullptr, nullptr, 0);
    r = OodleLZ_Decompress(stored.data(), s, back.data(), size, 1, 0, 0, nullptr, 0, nullptr, nullptr, nullptr, 0, 3);
    checks++;
    if (r != size || back != raw) { failures++; printf("FAIL stored round trip %s\n", name.c_str()); }
  }
  closedir(dir);
  printf("%d checks, %d failures\n", checks, failures);
  return (failures != 0 || checks == 0) ? 1 : 0;
}

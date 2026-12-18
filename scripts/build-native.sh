#!/usr/bin/env bash
# Builds or fetches every native piece of the Linux build that has no NuGet package, into
# src/Smithbox.Data/Native/linux-x64 (copied into the program folder by a Release-linux build):
#
#   libNavGen.so                   src/native/NavGen (navmesh generation)
#   liboo2corelinux64.so.6 / .8    src/native/OodleBridge (runs the games' Windows Oodle DLLs), needs git + network
#   vgmstream/vgmstream-cli        official r2168 release (Sound Editor decoding), needs network
#
# liboo2corelinux64.so.9 is committed. libveldrid-spirv.so comes from NuGet during restore.
# Usage: scripts/build-native.sh [--offline]   (--offline builds NavGen only)

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/src/Smithbox.Data/Native/linux-x64"
OFFLINE=0
[[ "${1:-}" == "--offline" ]] && OFFLINE=1

for tool in cmake c++; do
    command -v "$tool" >/dev/null 2>&1 || { echo "build-native: '$tool' is required (cmake and a C++ compiler)" >&2; exit 1; }
done

echo "build-native: NavGen"
cmake -S "$ROOT/src/native/NavGen" -B "$ROOT/build/navgen" -DCMAKE_BUILD_TYPE=Release >/dev/null
cmake --build "$ROOT/build/navgen" --parallel "$(nproc 2>/dev/null || echo 2)"
install -m 0755 "$ROOT/build/navgen/libNavGen.so" "$OUT/libNavGen.so"

if [[ $OFFLINE -eq 0 ]]; then
    echo "build-native: Oodle bridges"
    "$ROOT/scripts/build-oodle-bridge.sh" "$OUT"
    "$ROOT/scripts/fetch-native-deps.sh" "$OUT"
fi

echo "build-native: done"
ls -l "$OUT"

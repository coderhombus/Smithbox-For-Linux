#!/usr/bin/env bash
# Builds or fetches every native piece of the Linux build that has no NuGet package, into
# src/Smithbox.Data/Native/linux-x64 (copied into the program folder by a Release-linux build):
#
#   libNavGen.so                   src/native/NavGen (navmesh generation)
#   liboo2corelinux64.so.6 / .8    src/native/OodleBridge (runs the games' Windows Oodle DLLs), needs git + network
#   vgmstream/vgmstream-cli        official r2168 release (Sound Editor decoding), needs network
#
# liboo2corelinux64.so.9 is committed. libveldrid-spirv.so comes from NuGet during restore.
#
# Linux arm64 port (e.g. Asahi Linux on Apple Silicon): on an arm64 machine the pieces go to
# src/Smithbox.Data/Native/linux-arm64 instead, and differ, since the games' Oodle DLLs and Oodle's own Linux
# library are x86-64 only:
#
#   libNavGen.so                   src/native/NavGen
#   libSmithboxOodleCompat.so      src/native/OodleCompat (reads Oodle-compressed files with the open-source ooz)
#   libvma.so, libnfd.so           scripts/build-native-arm64-deps.sh (their NuGet packages have no arm64 build),
#                                  needs git + network and GTK 3's development files
#
# There is no arm64 vgmstream-cli release, so the Sound Editor uses one installed on the system (on PATH).
# Usage: scripts/build-native.sh [--offline]   (--offline builds only what needs no download)
#   SMITHBOX_LINUX_ARCH=arm64 (or x64) picks the target instead of the machine's; SMITHBOX_CMAKE_ARGS adds CMake
#   arguments, such as a toolchain file for cross-compiling.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OFFLINE=0
[[ "${1:-}" == "--offline" ]] && OFFLINE=1
JOBS="$(nproc 2>/dev/null || echo 2)"
read -r -a EXTRA_CMAKE_ARGS <<< "${SMITHBOX_CMAKE_ARGS:-}"

ARCH="${SMITHBOX_LINUX_ARCH:-$(uname -m)}"
case "$ARCH" in
    x86_64|amd64|x64) ARCH=x64 ;;
    aarch64|arm64) ARCH=arm64 ;;
    *) echo "build-native: unsupported architecture '$ARCH' (x86-64 and arm64 are)" >&2; exit 1 ;;
esac
OUT="$ROOT/src/Smithbox.Data/Native/linux-$ARCH"
BUILD="$ROOT/build"
[[ $ARCH == arm64 ]] && BUILD="$ROOT/build/linux-arm64"

case "$(uname -m)" in aarch64|arm64) HOST_ARCH=arm64 ;; *) HOST_ARCH=x64 ;; esac
if [[ $ARCH != "$HOST_ARCH" && -z "${SMITHBOX_CMAKE_ARGS:-}" ]]; then
    echo "build-native: building for $ARCH on an $HOST_ARCH machine needs a cross-compiling toolchain:" \
        "SMITHBOX_CMAKE_ARGS=-DCMAKE_TOOLCHAIN_FILE=... (or build on an $ARCH machine)" >&2
    exit 1
fi

# Every library must be for the target, so a host build never lands in the target's folder
check_arch() {
    local want machine
    [[ $ARCH == arm64 ]] && want="AArch64" || want="X86-64"
    machine="$(readelf -h "$1" 2>/dev/null | sed -n 's/^ *Machine: *//p')" || true
    if [[ -n "$machine" && "$machine" != *"$want"* ]]; then
        echo "build-native: $1 was built for $machine, not $ARCH" >&2
        exit 1
    fi
}

for tool in cmake c++; do
    command -v "$tool" >/dev/null 2>&1 || { echo "build-native: '$tool' is required (cmake and a C++ compiler)" >&2; exit 1; }
done
mkdir -p "$OUT"

echo "build-native: NavGen ($ARCH)"
cmake -S "$ROOT/src/native/NavGen" -B "$BUILD/navgen" -DCMAKE_BUILD_TYPE=Release "${EXTRA_CMAKE_ARGS[@]}" >/dev/null
cmake --build "$BUILD/navgen" --parallel "$JOBS"
install -m 0755 "$BUILD/navgen/libNavGen.so" "$OUT/libNavGen.so"

if [[ $ARCH == arm64 ]]; then
    echo "build-native: Oodle-compatible library"
    cmake -S "$ROOT/src/native/OodleCompat" -B "$BUILD/oodle-compat" -DCMAKE_BUILD_TYPE=Release \
        "${EXTRA_CMAKE_ARGS[@]}" >/dev/null
    cmake --build "$BUILD/oodle-compat" --parallel "$JOBS"
    install -m 0755 "$BUILD/oodle-compat/libSmithboxOodleCompat.so" "$OUT/libSmithboxOodleCompat.so"

    if [[ $OFFLINE -eq 0 ]]; then
        ARM64_DEPS_WORK="$BUILD/arm64-deps" "$ROOT/scripts/build-native-arm64-deps.sh" "$OUT"
    fi
elif [[ $OFFLINE -eq 0 ]]; then
    echo "build-native: Oodle bridges"
    "$ROOT/scripts/build-oodle-bridge.sh" "$OUT"
    "$ROOT/scripts/fetch-native-deps.sh" "$OUT"
fi

for lib in "$OUT"/*.so; do
    check_arch "$lib"
done

echo "build-native: done"
ls -l "$OUT"

#!/usr/bin/env bash
# macOS port: fetches or builds the native pieces of the macOS build that have no NuGet package, into
# src/Smithbox.Data/Native/osx (copied into the program folder by a Release-osx build):
#
#   libMoltenVK.dylib   official MoltenVK v1.4.2 release (Apache-2.0; Vulkan on Metal), universal, pinned by SHA-256.
#                       Fetched on any host, so a Linux machine can cross-build the macOS app.
#   libNavGen.dylib     src/native/NavGen (navmesh generation). Built only on macOS (it needs Apple's compiler).
#   libSmithboxOodleCompat.dylib
#                       src/native/OodleCompat: reads Oodle-compressed game files with the open-source ooz decoder,
#                       since the games' Oodle is Windows-only. Built only on macOS.
#
# libveldrid-spirv.dylib comes from NuGet during restore. vgmstream-cli isn't bundled on macOS: the official macOS
# build links Homebrew's FFmpeg, so Smithbox uses an installed one (brew install vgmstream).
# Usage: scripts/build-native-macos.sh [output folder]

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:-$ROOT/src/Smithbox.Data/Native/osx}"

MOLTENVK_VERSION="v1.4.2"
MOLTENVK_URL="https://github.com/KhronosGroup/MoltenVK/releases/download/${MOLTENVK_VERSION}/MoltenVK-macos.tar"
MOLTENVK_SHA256="f95765a6229cb7b915990a2890ce12ebe36a730b021545d3d52ae69ce4c4024e"

sha256_check() {
    # sha256sum on Linux, shasum on macOS
    if command -v sha256sum >/dev/null 2>&1; then
        echo "$1  $2" | sha256sum -c --quiet -
    else
        echo "$1  $2" | shasum -a 256 -c --quiet -
    fi
}

fetch_moltenvk() {
    local target="$OUT/libMoltenVK.dylib"
    local stamp="$OUT/.moltenvk-version"

    if [[ -f "$target" && -f "$stamp" && "$(cat "$stamp")" == "$MOLTENVK_VERSION" ]]; then
        echo "build-native-macos: MoltenVK $MOLTENVK_VERSION already present"
        return
    fi

    local tmp
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' RETURN

    echo "build-native-macos: downloading MoltenVK $MOLTENVK_VERSION"
    curl -fsSL --retry 3 -o "$tmp/MoltenVK-macos.tar" "$MOLTENVK_URL"
    sha256_check "$MOLTENVK_SHA256" "$tmp/MoltenVK-macos.tar" \
        || { echo "build-native-macos: MoltenVK download does not match the pinned SHA-256" >&2; exit 1; }

    tar -xf "$tmp/MoltenVK-macos.tar" -C "$tmp" MoltenVK/MoltenVK/dynamic/dylib/macOS/libMoltenVK.dylib
    mkdir -p "$OUT"
    install -m 0755 "$tmp/MoltenVK/MoltenVK/dynamic/dylib/macOS/libMoltenVK.dylib" "$target"
    echo "$MOLTENVK_VERSION" > "$stamp"
    echo "build-native-macos: MoltenVK written to $target"
}

build_navgen() {
    if [[ "$(uname -s)" != "Darwin" ]]; then
        echo "build-native-macos: skipping NavGen (it can only be built on macOS)"
        return
    fi

    command -v cmake >/dev/null 2>&1 || { echo "build-native-macos: cmake is required (brew install cmake)" >&2; exit 1; }

    echo "build-native-macos: NavGen"
    cmake -S "$ROOT/src/native/NavGen" -B "$ROOT/build/navgen-macos" -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_OSX_ARCHITECTURES="arm64;x86_64" -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0 >/dev/null
    cmake --build "$ROOT/build/navgen-macos" --parallel "$(sysctl -n hw.ncpu 2>/dev/null || echo 2)"
    mkdir -p "$OUT"
    install -m 0755 "$ROOT/build/navgen-macos/libNavGen.dylib" "$OUT/libNavGen.dylib"
}

build_oodle_compat() {
    if [[ "$(uname -s)" != "Darwin" ]]; then
        echo "build-native-macos: skipping the Oodle-compatible library (it can only be built on macOS)"
        return
    fi

    echo "build-native-macos: Oodle-compatible library"
    cmake -S "$ROOT/src/native/OodleCompat" -B "$ROOT/build/oodle-compat-macos" -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_OSX_ARCHITECTURES="arm64;x86_64" -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0 >/dev/null
    cmake --build "$ROOT/build/oodle-compat-macos" --parallel "$(sysctl -n hw.ncpu 2>/dev/null || echo 2)"
    mkdir -p "$OUT"
    install -m 0755 "$ROOT/build/oodle-compat-macos/libSmithboxOodleCompat.dylib" "$OUT/libSmithboxOodleCompat.dylib"
}

fetch_moltenvk
build_navgen
build_oodle_compat
echo "build-native-macos: done"
ls -l "$OUT"

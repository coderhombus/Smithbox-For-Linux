#!/usr/bin/env bash
# Linux arm64 port: builds the two native libraries whose NuGet packages have no linux-arm64 build, from the same
# sources those packages use, into the given folder (scripts/build-native.sh passes src/Smithbox.Data/Native/linux-arm64):
#
#   libvma.so   Vulkan Memory Allocator (MIT), for Vortice.VulkanMemoryAllocator 1.4.6 (src/native/Vma)
#               vk_mem_alloc.h from Vortice.Vulkan commit 0b0a2e9c (pinned by SHA-256) and Vulkan-Headers v1.3.283
#               (pinned by commit), the versions the package's C# bindings were generated from
#   libnfd.so   nativefiledialog (zlib), GTK 3 back end, for NativeFileDialogSharp 0.6.0-alpha (src/native/NativeFileDialog)
#               milleniumbug/nativefiledialog commit 258a8850, the package's submodule (pinned by commit)
#
# Needs: git, curl, cmake, a C/C++ compiler, pkg-config and GTK 3's development files (Arch Linux ARM: pacman -S gtk3).
# Usage: scripts/build-native-arm64-deps.sh <output folder>
# Extra CMake arguments (e.g. a cross-compiling toolchain file) can be given in SMITHBOX_CMAKE_ARGS.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: build-native-arm64-deps.sh <output folder>}"
WORK="${ARM64_DEPS_WORK:-$ROOT/build/arm64-deps}"
JOBS="$(nproc 2>/dev/null || echo 2)"
read -r -a EXTRA_CMAKE_ARGS <<< "${SMITHBOX_CMAKE_ARGS:-}"

VMA_HEADER_URL="https://raw.githubusercontent.com/amerkoleci/Vortice.Vulkan/0b0a2e9cc0002119ed8c7c5a06b441a2e4a41217/src/Generator/headers/vk_mem_alloc.h"
VMA_HEADER_SHA256="fb0a951a40f9e8209906b8b7e4f5891c0af3e9f0074ac79c1ce17268d8e27284"
VULKAN_HEADERS_REPO="https://github.com/KhronosGroup/Vulkan-Headers.git"
VULKAN_HEADERS_COMMIT="eaa319dade959cb61ed2229c8ea42e307cc8f8b3" # v1.3.283
NFD_REPO="https://github.com/milleniumbug/nativefiledialog.git"
NFD_COMMIT="258a8850230f74ffdcf1c78d9bb012ea540e1bc5"

for tool in git curl cmake c++ cc; do
    command -v "$tool" >/dev/null 2>&1 || { echo "build-native-arm64-deps: '$tool' is required" >&2; exit 1; }
done

sha256_check() {
    echo "$1  $2" | sha256sum -c --quiet - \
        || { echo "build-native-arm64-deps: $2 does not match the pinned SHA-256" >&2; exit 1; }
}

# A shallow checkout of one commit; git checks the commit id, so the content is pinned
fetch_commit() {
    local repo="$1" commit="$2" dir="$3"
    if [[ "$(git -C "$dir" rev-parse HEAD 2>/dev/null)" == "$commit" ]]; then
        return
    fi
    echo "build-native-arm64-deps: fetching $(basename "$repo" .git) ${commit:0:8}"
    rm -rf "$dir"
    git init --quiet "$dir"
    git -C "$dir" fetch --quiet --depth 1 "$repo" "$commit"
    git -C "$dir" checkout --quiet FETCH_HEAD
}

mkdir -p "$WORK" "$OUT"

# libvma.so
mkdir -p "$WORK/vma-header"
if [[ ! -f "$WORK/vma-header/vk_mem_alloc.h" ]]; then
    echo "build-native-arm64-deps: downloading vk_mem_alloc.h"
    curl -fsSL --retry 3 -o "$WORK/vma-header/vk_mem_alloc.h.part" "$VMA_HEADER_URL"
    mv "$WORK/vma-header/vk_mem_alloc.h.part" "$WORK/vma-header/vk_mem_alloc.h"
fi
sha256_check "$VMA_HEADER_SHA256" "$WORK/vma-header/vk_mem_alloc.h"
fetch_commit "$VULKAN_HEADERS_REPO" "$VULKAN_HEADERS_COMMIT" "$WORK/Vulkan-Headers"

echo "build-native-arm64-deps: libvma.so"
cmake -S "$ROOT/src/native/Vma" -B "$WORK/build-vma" -DCMAKE_BUILD_TYPE=Release \
    -DVMA_HEADER_DIR="$WORK/vma-header" -DVULKAN_HEADERS_DIR="$WORK/Vulkan-Headers/include" \
    "${EXTRA_CMAKE_ARGS[@]}" >/dev/null
cmake --build "$WORK/build-vma" --parallel "$JOBS"
install -m 0755 "$WORK/build-vma/libvma.so" "$OUT/libvma.so"

# libnfd.so
fetch_commit "$NFD_REPO" "$NFD_COMMIT" "$WORK/nativefiledialog"
if ! pkg-config --exists gtk+-3.0 2>/dev/null; then
    echo "build-native-arm64-deps: GTK 3's development files are missing (Arch Linux ARM: sudo pacman -S gtk3 pkgconf;" \
        "Debian/Ubuntu: sudo apt install libgtk-3-dev), so libnfd.so isn't built and file dialogs won't open" >&2
    exit 1
fi

echo "build-native-arm64-deps: libnfd.so"
cmake -S "$ROOT/src/native/NativeFileDialog" -B "$WORK/build-nfd" -DCMAKE_BUILD_TYPE=Release \
    -DNFD_SOURCE_DIR="$WORK/nativefiledialog" "${EXTRA_CMAKE_ARGS[@]}" >/dev/null
cmake --build "$WORK/build-nfd" --parallel "$JOBS"
install -m 0755 "$WORK/build-nfd/libnfd.so" "$OUT/libnfd.so"

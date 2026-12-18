#!/usr/bin/env bash
# Builds the Smithbox Oodle bridges for Linux: liboo2corelinux64.so.6 and liboo2corelinux64.so.8.
#
# Sekiro, Elden Ring, Armored Core VI and Nightreign compress their files with Oodle and only ship the Windows
# library. Oodle 2.9 (Nightreign's version) has a native Linux build, which this fork bundles; Oodle 2.6
# (oo2core_6_win64.dll: Sekiro, Elden Ring) and 2.8 (oo2core_8_win64.dll: Armored Core VI) don't. Each bridge is a native Linux library with the Oodle
# exports Smithbox calls; it loads the game's Windows DLL with linoodle's PE loader and forwards every call to it
# (see src/native/OodleBridge/oodle_bridge.cpp). No Oodle code is part of the bridge: the DLL still comes from the
# user's own game folder, and Smithbox copies it next to the bridge when a project for that game is loaded.
#
# Usage: scripts/build-oodle-bridge.sh [output folder]
#   output folder defaults to src/Smithbox.Data/Native/linux-x64, which a Release-linux build copies into the
#   program folder.
#
# Needs: git, cmake (3.16+), make or ninja, a C++17 compiler. Downloads linoodle (MIT) and its pe-parse submodule
# (MIT) from GitHub at the pinned commit below, unless LINOODLE_DIR points at a checkout already.

set -euo pipefail

LINOODLE_REPO="https://github.com/McSimp/linoodle.git"
LINOODLE_COMMIT="90b8d825f7f89272f03f52b5d1db4708e07eb83f"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:-$ROOT/src/Smithbox.Data/Native/linux-x64}"
WORK="${OODLE_BRIDGE_WORK:-$ROOT/build/oodle-bridge}"

for tool in git cmake c++; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "build-oodle-bridge: '$tool' is required (install git, cmake and a C++ compiler, e.g. build-essential)." >&2
        exit 1
    fi
done

if [[ -z "${LINOODLE_DIR:-}" ]]; then
    LINOODLE_DIR="$WORK/linoodle"
    if [[ ! -d "$LINOODLE_DIR/.git" ]]; then
        echo "build-oodle-bridge: fetching linoodle ${LINOODLE_COMMIT:0:7}"
        rm -rf "$LINOODLE_DIR"
        git clone --quiet "$LINOODLE_REPO" "$LINOODLE_DIR"
    fi
    git -C "$LINOODLE_DIR" fetch --quiet origin "$LINOODLE_COMMIT" 2>/dev/null || true
    git -C "$LINOODLE_DIR" checkout --quiet "$LINOODLE_COMMIT"
    git -C "$LINOODLE_DIR" submodule update --init --recursive --quiet
fi

if [[ ! -f "$LINOODLE_DIR/windows_library.cpp" || ! -f "$LINOODLE_DIR/pe-parse/CMakeLists.txt" ]]; then
    echo "build-oodle-bridge: $LINOODLE_DIR is not a linoodle checkout with its pe-parse submodule." >&2
    exit 1
fi

cmake -S "$ROOT/src/native/OodleBridge" -B "$WORK/build" \
    -DCMAKE_BUILD_TYPE=Release \
    -DLINOODLE_DIR="$LINOODLE_DIR" >/dev/null
cmake --build "$WORK/build" --parallel "$(nproc 2>/dev/null || echo 2)"

mkdir -p "$OUT"
for version in 6 8; do
    install -m 0755 "$WORK/build/liboo2corelinux64.so.$version" "$OUT/liboo2corelinux64.so.$version"
done

echo "build-oodle-bridge: liboo2corelinux64.so.6 and .so.8 written to $OUT"

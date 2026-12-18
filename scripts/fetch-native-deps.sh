#!/usr/bin/env bash
# Downloads the native programs the Linux build ships that have no NuGet package, into
# src/Smithbox.Data/Native/linux-x64 (copied into the program folder by a Release-linux build). Each download is the
# official upstream release, pinned by version and SHA-256. Nothing is downloaded when the file is already there.
#
#   vgmstream-cli r2168 (ISC; Sound Editor decoding), the same release upstream Smithbox ships for Windows.
#
# Usage: scripts/fetch-native-deps.sh [output folder]

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:-$ROOT/src/Smithbox.Data/Native/linux-x64}"

VGMSTREAM_VERSION="r2168"
VGMSTREAM_URL="https://github.com/vgmstream/vgmstream/releases/download/${VGMSTREAM_VERSION}/vgmstream-linux.zip"
VGMSTREAM_SHA256="2dfdfddda68e0e36e62f20dc050a4e45f4bc3318c7efeadf8a063df646d57c84"

fetch_vgmstream() {
    local target="$OUT/vgmstream/vgmstream-cli"
    local stamp="$OUT/vgmstream/.version"

    if [[ -x "$target" && -f "$stamp" && "$(cat "$stamp")" == "$VGMSTREAM_VERSION" ]]; then
        echo "fetch-native-deps: vgmstream-cli $VGMSTREAM_VERSION already present"
        return
    fi

    for tool in curl unzip sha256sum; do
        command -v "$tool" >/dev/null 2>&1 || { echo "fetch-native-deps: '$tool' is required" >&2; exit 1; }
    done

    local tmp
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' RETURN

    echo "fetch-native-deps: downloading vgmstream-cli $VGMSTREAM_VERSION"
    curl -fsSL --retry 3 -o "$tmp/vgmstream-linux.zip" "$VGMSTREAM_URL"
    echo "$VGMSTREAM_SHA256  $tmp/vgmstream-linux.zip" | sha256sum -c --quiet - \
        || { echo "fetch-native-deps: vgmstream download does not match the pinned SHA-256" >&2; exit 1; }

    unzip -q -o "$tmp/vgmstream-linux.zip" vgmstream-cli -d "$tmp"
    mkdir -p "$OUT/vgmstream"
    install -m 0755 "$tmp/vgmstream-cli" "$target"
    echo "$VGMSTREAM_VERSION" > "$stamp"
    echo "fetch-native-deps: vgmstream-cli written to $target"
}

fetch_vgmstream

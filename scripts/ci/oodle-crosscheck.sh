#!/usr/bin/env bash
# Cross-checks the Oodle-compatible library against the real Oodle 2.9 that ships with the Linux build, both ways
# (src/native/OodleCompat/tests/crosscheck.c), with synthetic data only. Real Oodle here is an x86-64 Linux library,
# so elsewhere this only says it was skipped.
# Usage: scripts/ci/oodle-crosscheck.sh <cmake build folder of src/native/OodleCompat with tests on>
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BUILD="$1"

if [[ "$(uname -s)" != "Linux" || "$(uname -m)" != "x86_64" ]]; then
    echo "oodle-crosscheck: skipped (real Oodle is only available here for x86-64 Linux)"
    exit 0
fi

"$BUILD/crosscheck" "$ROOT/src/Smithbox.Data/Native/linux-x64/liboo2corelinux64.so.9" \
    "$BUILD/libSmithboxOodleCompat.so"

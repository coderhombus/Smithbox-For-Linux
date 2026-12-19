#!/usr/bin/env bash
# CI helper: runs a command, and if it fails, reports the end of its output (and any failed tests) as an error
# annotation, so the cause shows on the check run without opening the log.
#   scripts/ci/run-step.sh "Step name" command args...
set -uo pipefail

name="$1"; shift
log="$(mktemp)"

"$@" 2>&1 | tee "$log"
status=${PIPESTATUS[0]}

if [ "$status" -ne 0 ]; then
    # Annotations are one line: GitHub turns %0A back into line breaks
    encode() { sed -e 's/%/%25/g' -e 's/\r//g' | awk '{printf "%s%%0A", $0}'; }
    failed="$(grep -E '^\s*(Failed |Failed!|Passed!|error |.*: error )' "$log" | sort -u | head -n 40 | encode)"
    tail_text="$(tail -n 60 "$log" | encode)"
    echo "::error title=${name} failed (status ${status})::${failed}--- last lines ---%0A${tail_text}"
fi

rm -f "$log"
exit "$status"

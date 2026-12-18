#!/usr/bin/env bash
# linoodle-setup.sh: make a game's Oodle library usable by Smithbox on Linux, without opening a project first.
#
# Smithbox does this by itself: when a project for an Oodle game is loaded it copies oo2core_N_win64.dll from the
# game folder next to the Oodle bridge (or into ~/.local/share/Smithbox/v3/Oodle when the program folder is
# read-only). Use this script to do it ahead of time, or for a game installed somewhere Smithbox isn't pointed at.
#
# Usage: scripts/linoodle-setup.sh [-d path/to/oo2core_N_win64.dll] [-t timeout-seconds]
#
# Which games need it:
#   Sekiro, Elden Ring   oo2core_6_win64.dll  (bridge liboo2corelinux64.so.6)
#   Armored Core VI      oo2core_8_win64.dll  (bridge liboo2corelinux64.so.8)
#   Nightreign           oo2core_9_win64.dll  (not needed: the native liboo2corelinux64.so.9 ships with Smithbox)
# The bundled liboo2corelinux64.so.9 also reads and writes the older games' files (Kraken), so this is only needed
# when you want the game's own Oodle version.

set -euo pipefail

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
TARGET="$DATA_HOME/Smithbox/v3/Oodle"
DLLS=()
TIMEOUT=20

usage() {
    sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -d|--dll) DLLS+=("$2"); shift 2 ;;
        -t|--timeout) TIMEOUT="$2"; shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "Unknown option: $1" >&2; usage; exit 1 ;;
    esac
done

steam_libraries() {
    local vdf
    for vdf in "$HOME/.steam/steam/steamapps/libraryfolders.vdf" \
               "$HOME/.local/share/Steam/steamapps/libraryfolders.vdf" \
               "$HOME/.var/app/com.valvesoftware.Steam/data/Steam/steamapps/libraryfolders.vdf"; do
        [[ -f "$vdf" ]] || continue
        grep -oP '"path"\s+"\K[^"]+' "$vdf" 2>/dev/null || true
    done
    for dir in "$HOME/.steam/steam" "$HOME/.local/share/Steam" "$HOME/.var/app/com.valvesoftware.Steam/data/Steam"; do
        [[ -d "$dir" ]] && echo "$dir"
    done
}

if [[ ${#DLLS[@]} -eq 0 ]]; then
    echo "Searching Steam libraries for Oodle DLLs..."
    while IFS= read -r lib; do
        [[ -d "$lib/steamapps/common" ]] || continue
        for game in "Sekiro" "ELDEN RING" "ARMORED CORE VI FIRES OF RUBICON"; do
            while IFS= read -r dll; do
                DLLS+=("$dll")
            done < <(timeout "$TIMEOUT" find "$lib/steamapps/common" -maxdepth 3 -ipath "*/$game*/oo2core_[68]_win64.dll" -type f 2>/dev/null || true)
        done
    done < <(steam_libraries | sort -u)
fi

if [[ ${#DLLS[@]} -eq 0 ]]; then
    echo "No oo2core_6_win64.dll or oo2core_8_win64.dll found. Pass one with -d path/to/oo2core_6_win64.dll." >&2
    exit 1
fi

mkdir -p "$TARGET"
declare -A copied=()
for dll in "${DLLS[@]}"; do
    name="$(basename "$dll")"
    case "$name" in
        oo2core_6_win64.dll|oo2core_8_win64.dll) ;;
        *) echo "Skipping $dll: expected oo2core_6_win64.dll or oo2core_8_win64.dll" >&2; continue ;;
    esac
    [[ -n "${copied[$name]:-}" ]] && continue
    install -m 0644 "$dll" "$TARGET/$name"
    copied[$name]=1
    echo "Copied $dll -> $TARGET/$name"
done

echo "Done. Smithbox's Oodle bridges look for the DLLs in $TARGET."

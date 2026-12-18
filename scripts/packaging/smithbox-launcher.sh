#!/usr/bin/env bash
# Smithbox launcher (Smithbox-For-Linux). Starts the Vulkan build; the OpenGL build with --opengl or
# SMITHBOX_RENDERER=opengl (for GPUs or drivers without Vulkan support).
HERE="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"

app="Smithbox.Vulkan"
[[ "${SMITHBOX_RENDERER:-}" == "opengl" ]] && app="Smithbox.OpenGL"

args=()
for arg in "$@"; do
    case "$arg" in
        --opengl) app="Smithbox.OpenGL" ;;
        --vulkan) app="Smithbox.Vulkan" ;;
        *) args+=("$arg") ;;
    esac
done

exec "$HERE/$app" "${args[@]}"

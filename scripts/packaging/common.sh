#!/usr/bin/env bash
# Shared helpers for Smithbox Linux packaging scripts.
# Expects these env vars to be set by the caller:
#   PUBLISH_CONFIGURATION  (e.g. Release-linux)
#   ARTIFACT_ROOT          (e.g. artifacts/package)
set -euo pipefail

SMITHBOX_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
PUBLISH_DIR="${PUBLISH_DIR:-${SMITHBOX_ROOT}/${LINUX_RID:-linux-x64}}"

# Linux arm64 port: the packages' architecture is the program folder's, read from its main executable
# (x86_64/amd64, or aarch64/arm64 for a linux-arm64 build such as one made on Asahi Linux)
PKG_ARCH="x86_64"
DEB_ARCH="amd64"
if [ -f "${PUBLISH_DIR}/Smithbox.Vulkan" ] && command -v readelf >/dev/null 2>&1; then
    case "$(readelf -h "${PUBLISH_DIR}/Smithbox.Vulkan" | sed -n 's/^ *Machine: *//p')" in
        *AArch64*) PKG_ARCH="aarch64"; DEB_ARCH="arm64" ;;
    esac
elif [ "${LINUX_RID:-}" = "linux-arm64" ]; then
    PKG_ARCH="aarch64"; DEB_ARCH="arm64"
fi
# The Smithbox version (src/Version.props); PACKAGE_RELEASE numbers Linux releases of the same version
VERSION="$(sed -n 's/.*<Version>\([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p' "${SMITHBOX_ROOT}/src/Version.props" | head -n1)"
[ -z "${VERSION}" ] && VERSION="0.0.0"
APP_NAME="smithbox"
APP_TITLE="Smithbox"
APP_DESC="A mod editor for FromSoftware games."
APP_URL="https://github.com/coderhombus/Smithbox-For-Linux"
APP_LICENSE="GPL-3.0-or-later"
VENDOR="Smithbox"
MAINTAINER="Smithbox-For-Linux <https://github.com/coderhombus/Smithbox-For-Linux/issues>"
PACKAGE_RELEASE="${PACKAGE_RELEASE:-1}"
ICON_SRC="${SMITHBOX_ROOT}/src/Smithbox.Vulkan/icon.ico"

# Output layout:
#   $ARTIFACT_ROOT/<distro>/         -> per-distro build artifacts
#   $ARTIFACT_ROOT/staging/          -> shared payload staging tree
STAGING_ROOT="${ARTIFACT_ROOT}/staging"
PAYLOAD_ROOT="${STAGING_ROOT}/opt/${APP_NAME}"
PKG_ID="${APP_NAME}"

log()  { printf '[pack] %s\n' "$*" >&2; }
die()  { printf '[pack][error] %s\n' "$*" >&2; exit 1; }

require_cmd() {
    if ! command -v "$1" >/dev/null 2>&1; then
        local pkg_hint=""
        case "$1" in
            dpkg-deb)    pkg_hint="dpkg-deb (Arch: yay -S dpkg-deb | Debian/Ubuntu: apt install dpkg-dev)" ;;
            rpmbuild)    pkg_hint="rpmbuild (Arch: pacman -S rpm-tools | Fedora: dnf install rpm-build)" ;;
            makepkg)     pkg_hint="makepkg (Arch: pacman -S pacman)" ;;
            appimagetool) pkg_hint="appimagetool (Arch: yay -S appimagetool-git)" ;;
            flatpak)      pkg_hint="flatpak (Arch: pacman -S flatpak)" ;;
            flatpak-builder) pkg_hint="flatpak-builder (Arch: pacman -S flatpak-builder)" ;;
            wget)        pkg_hint="wget (Arch: pacman -S wget | Debian: apt install wget)" ;;
            magick|convert) pkg_hint="ImageMagick (Arch: pacman -S imagemagick | Debian: apt install imagemagick)" ;;
            *)           pkg_hint="install '$1' via your package manager" ;;
        esac
        die "required command not found: $1
Install: $pkg_hint"
    fi
}

ensure_publish() {
    [ -d "${PUBLISH_DIR}" ] || die "publish dir not found: ${PUBLISH_DIR}
Run 'make publish' (CONFIG=${PUBLISH_CONFIGURATION:-Release-linux}) before packaging."
    [ -x "${PUBLISH_DIR}/smithbox" ] || die "smithbox launcher not found in ${PUBLISH_DIR} (run 'make publish')"
    [ -x "${PUBLISH_DIR}/Smithbox.Vulkan" ] || die "Smithbox.Vulkan not found in ${PUBLISH_DIR} (run 'make publish')"
}

reset_staging() {
    rm -rf "${STAGING_ROOT}"
    mkdir -p "${PAYLOAD_ROOT}"
}

copy_payload() {
    ensure_publish
    reset_staging
    log "copying payload from ${PUBLISH_DIR} -> ${PAYLOAD_ROOT}"
    cp -a "${PUBLISH_DIR}/." "${PAYLOAD_ROOT}/"
    # Everyone can read everything, and run what the owner can run (the build leaves e.g. createdump as 0744,
    # which breaks crash dumps for anyone but root)
    chmod -R u+rwX,go+rX,go-w "${PAYLOAD_ROOT}"
    chmod 0755 "${PAYLOAD_ROOT}/smithbox"
    # Write version marker
    printf '%s\n' "${VERSION}" > "${PAYLOAD_ROOT}/VERSION"
}

install_icon() {
    local icon_src="${ICON_SRC}"
    local icon_dir="${STAGING_ROOT}/usr/share/icons/hicolor/256x256/apps"
    mkdir -p "${icon_dir}"
    if [ -f "${icon_src}" ]; then
        if command -v magick >/dev/null 2>&1; then
            magick "${icon_src}[0]" -resize 256x256 "${icon_dir}/${APP_NAME}.png"
        elif command -v convert >/dev/null 2>&1; then
            convert "${icon_src}[0]" -resize 256x256 "${icon_dir}/${APP_NAME}.png"
        else
            cp "${icon_src}" "${icon_dir}/${APP_NAME}.ico"
        fi
    fi
}

install_desktop_entry() {
    local apps_dir="${STAGING_ROOT}/usr/share/applications"
    mkdir -p "${apps_dir}"
    cat > "${apps_dir}/${APP_NAME}.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=${APP_TITLE}
GenericName=FromSoftware Mod Editor
Comment=${APP_DESC}
Exec=/opt/${APP_NAME}/${APP_NAME} %f
Icon=${APP_NAME}
Terminal=false
Categories=Game;Utility;
EOF
}

install_bin_symlink() {
    local bin_dir="${STAGING_ROOT}/usr/bin"
    mkdir -p "${bin_dir}"
    ln -sf "/opt/${APP_NAME}/${APP_NAME}" "${bin_dir}/${APP_NAME}"
}

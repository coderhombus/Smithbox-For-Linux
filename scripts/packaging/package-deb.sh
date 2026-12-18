#!/usr/bin/env bash
# Build a .deb package from the published linux-x64 tree.
set -euo pipefail
PUBLISH_CONFIGURATION="${PUBLISH_CONFIGURATION:-Release-linux}"
ARTIFACT_ROOT="${ARTIFACT_ROOT:-artifacts/package}"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
. "${SCRIPT_DIR}/common.sh"

require_cmd dpkg-deb

copy_payload
install_icon
install_desktop_entry
install_bin_symlink

DEB_ROOT="${STAGING_ROOT}/DEBIAN"
mkdir -p "${DEB_ROOT}"
INSTALLED_SIZE="$(du -sk "${PAYLOAD_ROOT}" | cut -f1)"
DEPS="libc6, libstdc++6, libgcc-s1, zlib1g, libssl3 | libssl3t64 | libssl1.1, libicu76 | libicu74 | libicu72 | libicu70 | libicu67, libvulkan1, libgl1, libegl1, libgtk-3-0 | libgtk-3-0t64, libx11-6, libxext6, libxrandr2, libxinerama1, libxcursor1, libxi6, libasound2 | libasound2t64, dbus, xdg-utils"
cat > "${DEB_ROOT}/control" <<EOF
Package: ${PKG_ID}
Version: ${VERSION}-${PACKAGE_RELEASE}
Architecture: amd64
Maintainer: ${MAINTAINER}
Installed-Size: ${INSTALLED_SIZE}
Depends: ${DEPS}
Section: games
Priority: optional
Homepage: ${APP_URL}
Recommends: mesa-vulkan-drivers
Description: ${APP_DESC}
 Smithbox is a mod editor for FromSoftware games (Elden Ring, Dark Souls III,
 Sekiro, Armored Core VI, Nightreign and more). This is the native Linux
 build from the Smithbox-For-Linux project.
EOF

OUT_DIR="${ARTIFACT_ROOT}/deb"
mkdir -p "${OUT_DIR}"
DEB_FILE="${OUT_DIR}/${APP_NAME}_${VERSION}-${PACKAGE_RELEASE}_amd64.deb"

# Fix ownership inside the staging tree so dpkg-deb is happy.
if [ "$(id -u)" -eq 0 ]; then
    chown -R root:root "${STAGING_ROOT}"
else
    fakeroot dpkg-deb --build "${STAGING_ROOT}" "${DEB_FILE}" 2>/dev/null \
        && { log "built ${DEB_FILE}"; exit 0; } || true
    # Fallback: build without fakeroot (may warn about ownership)
    dpkg-deb --build "${STAGING_ROOT}" "${DEB_FILE}"
fi
if [ ! -f "${DEB_FILE}" ]; then
    dpkg-deb --build "${STAGING_ROOT}" "${DEB_FILE}"
fi
log "built ${DEB_FILE}"

#!/usr/bin/env bash
# macOS port: builds Smithbox.app from the published osx-arm64 folder (make publish-macos), signs it ad hoc, and makes
#   $ARTIFACT_ROOT/macos/Smithbox-<version>-<release>-macos-arm64.dmg   drag to Applications
#   $ARTIFACT_ROOT/macos/Smithbox-<version>-<release>-macos-arm64.zip   the same app, as a zip (made with ditto, which
#                                                                         keeps the signatures stored in file attributes)
#
# Runs on macOS only: it needs codesign, hdiutil, sips and iconutil. Apple Silicon refuses to run unsigned code, so
# every executable and library is signed ad hoc ("-"), which needs no Apple account. That isn't a Developer ID
# signature: Gatekeeper still asks the user to allow the app once (see README.md). Set MACOS_SIGN_IDENTITY to a
# "Developer ID Application: ..." identity in the keychain to sign with it instead.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
PUBLISH_DIR="${MACOS_PUBLISH_DIR:-${ROOT}/osx-arm64}"
ARTIFACT_ROOT="${ARTIFACT_ROOT:-${ROOT}/artifacts/package}"
PACKAGE_RELEASE="${PACKAGE_RELEASE:-1}"
SIGN_IDENTITY="${MACOS_SIGN_IDENTITY:--}"
VERSION="$(sed -n 's/.*<Version>\([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p' "${ROOT}/src/Version.props" | head -n1)"
[ -z "${VERSION}" ] && VERSION="0.0.0"

log() { printf '[pack-macos] %s\n' "$*" >&2; }
die() { printf '[pack-macos][error] %s\n' "$*" >&2; exit 1; }

[ "$(uname -s)" = "Darwin" ] || die "Run this on macOS (it needs codesign and hdiutil). 'make publish-macos' works anywhere."
for tool in codesign hdiutil sips iconutil ditto; do
    command -v "$tool" >/dev/null 2>&1 || die "'$tool' is required"
done
[ -x "${PUBLISH_DIR}/Smithbox.Vulkan" ] || die "No macOS build in ${PUBLISH_DIR}: run 'make publish-macos' first"
# Without it no Sekiro, Elden Ring, Armored Core VI or Nightreign file can be read (the games' Oodle is Windows-only)
[ -f "${PUBLISH_DIR}/libSmithboxOodleCompat.dylib" ] \
    || die "libSmithboxOodleCompat.dylib is missing from ${PUBLISH_DIR}: run 'make publish-macos' on a Mac"

OUT_DIR="${ARTIFACT_ROOT}/macos"
WORK="${OUT_DIR}/work"
BASENAME="Smithbox-${VERSION}-${PACKAGE_RELEASE}-macos-arm64"
APP="${WORK}/Smithbox/Smithbox.app"

rm -rf "${WORK}"
mkdir -p "${APP}/Contents/MacOS" "${APP}/Contents/Resources"

log "Copying the program into ${APP}"
# ditto keeps modes and symbolic links. The games' Windows Oodle DLLs are never shipped.
ditto --norsrc --noextattr "${PUBLISH_DIR}" "${APP}/Contents/MacOS"
find "${APP}/Contents/MacOS" -name 'oo2core_*' -delete
chmod -R u+rwX,go+rX,go-w "${APP}"

# Smithbox's data folders (over 21,000 files) go in Contents/Resources, with a symbolic link to each left in
# Contents/MacOS, where Smithbox looks for them (beside the program, AppContext.BaseDirectory). codesign treats each
# file in Contents/MacOS as code with a signature of its own, which macOS checks one by one on the first start of a
# downloaded app. The files in Resources are covered by the bundle's single seal instead.
for data in Assets Licenses Res; do
    [ -d "${APP}/Contents/MacOS/${data}" ] || continue
    mv "${APP}/Contents/MacOS/${data}" "${APP}/Contents/Resources/${data}"
    ln -s "../Resources/${data}" "${APP}/Contents/MacOS/${data}"
done
log "Contents/MacOS: $(find "${APP}/Contents/MacOS" -type f | wc -l | tr -d ' ') files; Contents/Resources: $(find "${APP}/Contents/Resources" -type f | wc -l | tr -d ' ')"

log "Making the icon"
ICONSET="${WORK}/Smithbox.iconset"
mkdir -p "${ICONSET}"
SQUARE="${WORK}/icon-square.png"
# The logo isn't square: pad it to a square with transparency, then scale to each size
sips --padToHeightWidth 1925 1925 "${ROOT}/docs/smithbox.png" --out "${SQUARE}" >/dev/null
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "${SQUARE}" --out "${ICONSET}/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) "${SQUARE}" --out "${ICONSET}/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "${ICONSET}" -o "${APP}/Contents/Resources/Smithbox.icns"

log "Writing Info.plist"
cat > "${APP}/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Smithbox</string>
    <key>CFBundleDisplayName</key>
    <string>Smithbox</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.coderhombus.smithbox</string>
    <key>CFBundleExecutable</key>
    <string>Smithbox.Vulkan</string>
    <key>CFBundleIconFile</key>
    <string>Smithbox</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}.${PACKAGE_RELEASE}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>LSMinimumSystemVersion</key>
    <string>14.0</string>
    <key>LSArchitecturePriority</key>
    <array>
        <string>arm64</string>
    </array>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.developer-tools</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>GPL-3.0-or-later. See Licenses in the app.</string>
</dict>
</plist>
PLIST
plutil -lint "${APP}/Contents/Info.plist" >/dev/null

log "Signing (identity: ${SIGN_IDENTITY})"
# codesign treats every file in Contents/MacOS as code, and .NET keeps its .dll files beside the executable, so
# every file there is signed: Mach-O files in place, the others in extended attributes. (The data folders are in
# Resources by now, behind symbolic links that find doesn't follow.)
# - Mach-O files that already have a valid signature (the .NET runtime's, signed by Microsoft) are kept as they are.
#   The others (the apphosts the SDK builds, NuGet and downloaded libraries without one) are signed.
# - Every other file (the .NET .dll files, a few hundred) is signed, in batches.
# The main executable is left for last: signing the bundle signs it and seals Info.plist and Resources.
MACOS_DIR="${APP}/Contents/MacOS"
MAIN="${MACOS_DIR}/Smithbox.Vulkan"
LISTS="${WORK}/sign-lists"
mkdir -p "${LISTS}"
: > "${LISTS}/macho"; : > "${LISTS}/other"
while IFS= read -r -d '' file; do
    [ "$file" = "$MAIN" ] && continue
    case "$(file -b "$file")" in
        *Mach-O*) printf '%s\0' "$file" >> "${LISTS}/macho" ;;
        *)        printf '%s\0' "$file" >> "${LISTS}/other" ;;
    esac
done < <(find "${MACOS_DIR}" -type f \( -name '*.dylib' -o -perm -u+x \) -print0)
find "${MACOS_DIR}" -type f ! -name '*.dylib' ! -perm -u+x -print0 >> "${LISTS}/other"

kept=0; resigned=0
while IFS= read -r -d '' file; do
    if [ "${SIGN_IDENTITY}" = "-" ] && codesign --verify --strict "$file" 2>/dev/null; then
        kept=$((kept + 1))
    else
        codesign --force --timestamp=none --sign "${SIGN_IDENTITY}" "$file" \
            || die "codesign failed on $file"
        resigned=$((resigned + 1))
    fi
done < "${LISTS}/macho"
log "Mach-O files: ${resigned} signed, ${kept} already signed and kept"

others=$(tr -cd '\0' < "${LISTS}/other" | wc -c | tr -d ' ')
xargs -0 -n 400 codesign --force --timestamp=none --sign "${SIGN_IDENTITY}" < "${LISTS}/other" 2> "${LISTS}/other.err" \
    || { tail -n 20 "${LISTS}/other.err" >&2; die "codesign failed on the program's other files"; }
log "Other files: ${others} signed"

codesign --force --timestamp=none --sign "${SIGN_IDENTITY}" "${APP}" || die "codesign failed on the bundle"
verify_start=$(date +%s)
codesign --verify --deep --strict "${APP}"
log "Signature verified in $(( $(date +%s) - verify_start )) s"

log "Making ${BASENAME}.zip"
rm -f "${OUT_DIR}/${BASENAME}.zip"
ditto -c -k --keepParent "${APP}" "${OUT_DIR}/${BASENAME}.zip"

log "Making ${BASENAME}.dmg"
DMG_ROOT="${WORK}/dmg"
mkdir -p "${DMG_ROOT}"
ditto "${APP}" "${DMG_ROOT}/Smithbox.app"
ln -s /Applications "${DMG_ROOT}/Applications"
rm -f "${OUT_DIR}/${BASENAME}.dmg"
# hdiutil sometimes fails with "Resource busy" right after the files are written; try a few times
for attempt in 1 2 3 4; do
    if hdiutil create -quiet -volname "Smithbox ${VERSION}" -srcfolder "${DMG_ROOT}" -fs HFS+ -format UDZO \
        "${OUT_DIR}/${BASENAME}.dmg"; then
        break
    fi
    [ "$attempt" -eq 4 ] && die "hdiutil create failed"
    log "hdiutil create failed; retrying"
    rm -f "${OUT_DIR}/${BASENAME}.dmg"
    sleep $((attempt * 5))
done

rm -rf "${WORK}"
log "Done:"
ls -l "${OUT_DIR}"

#!/bin/sh
# Builds the Windows release (and the Linux program) and packs them into dist/.
set -eu
cd "$(dirname "$0")"
target=x86_64-pc-windows-gnu
cargo build --release --workspace --target "$target"
cargo build --release -p er-weapon-dummy

rm -rf dist
mkdir dist
cp -r dist-template dist/er-weapon-dummy
out=dist/er-weapon-dummy/er-weapon-dummy
cp "target/$target/release/er_weapon_dummy.dll" "target/$target/release/er-weapon-dummy.exe" "$out/"
cp target/release/er-weapon-dummy "$out/er-weapon-dummy-linux"
cp -r README.md docs "$out/"
cd dist/er-weapon-dummy
zip -qr ../er-weapon-dummy.zip .

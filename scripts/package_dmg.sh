#!/usr/bin/env bash
# Package dist/RenaBar.app into a compressed standalone macOS arm64 DMG installer.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="${1:-0.1.0}"
DMG_NAME="RenaBar-${VERSION}-arm64.dmg"
DMG_PATH="dist/${DMG_NAME}"
STAGE_DIR="target/dmg-stage"

./scripts/bundle_macos.sh

rm -rf "${STAGE_DIR}" "${DMG_PATH}"
mkdir -p "${STAGE_DIR}"
cp -R "dist/RenaBar.app" "${STAGE_DIR}/RenaBar.app"
ln -s /Applications "${STAGE_DIR}/Applications"

hdiutil create \
    -volname "RenaBar" \
    -srcfolder "${STAGE_DIR}" \
    -ov \
    -format UDZO \
    "${DMG_PATH}"

rm -rf "${STAGE_DIR}"
echo "Built ${DMG_PATH}"

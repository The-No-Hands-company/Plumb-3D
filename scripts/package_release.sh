#!/usr/bin/env bash
set -euo pipefail

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' crates/plumb-hub/Cargo.toml | head -n 1)"
APP_NAME="plumb3d"
DIST_DIR="dist"
ARCH="$(uname -m)"
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
PACKAGE_NAME="${APP_NAME}-studio-hub-v${VERSION}-${OS}-${ARCH}"

echo "=========================================================="
echo " Packaging Plumb Studio Suite (Hub v${VERSION}) for ${OS}-${ARCH}"
echo "=========================================================="

cargo build --release --workspace

CARGO_TARGET=$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')

rm -rf "${DIST_DIR}"
mkdir -p "${DIST_DIR}/${PACKAGE_NAME}"

# Official TNHC entry point after install: clicking Plumb 3D launches Plumb Hub,
# with sibling studio apps placed alongside it for 1-click launch and handoff.
cp "${CARGO_TARGET}/release/plumb-hub" "${DIST_DIR}/${PACKAGE_NAME}/${APP_NAME}"
cp "${CARGO_TARGET}/release/plumb-modeler" "${DIST_DIR}/${PACKAGE_NAME}/plumb-modeler"
cp "${CARGO_TARGET}/release/plumb-sculptor" "${DIST_DIR}/${PACKAGE_NAME}/plumb-sculptor"
chmod +x "${DIST_DIR}/${PACKAGE_NAME}/${APP_NAME}" \
    "${DIST_DIR}/${PACKAGE_NAME}/plumb-modeler" \
    "${DIST_DIR}/${PACKAGE_NAME}/plumb-sculptor"

cp README.md "${DIST_DIR}/${PACKAGE_NAME}/"
cp -r docs "${DIST_DIR}/${PACKAGE_NAME}/"
if [ -d "assets" ]; then
    cp -r assets "${DIST_DIR}/${PACKAGE_NAME}/"
fi

cd "${DIST_DIR}"
tar -czf "${PACKAGE_NAME}.tar.gz" "${PACKAGE_NAME}"
sha256sum "${PACKAGE_NAME}.tar.gz" > "${PACKAGE_NAME}.tar.gz.sha256"

echo ""
echo "Release package created:"
echo "  Archive:  ${DIST_DIR}/${PACKAGE_NAME}.tar.gz"
echo "  Checksum: $(cat "${PACKAGE_NAME}.tar.gz.sha256")"

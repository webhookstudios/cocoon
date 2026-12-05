#!/bin/sh
# Builds dist/cocoon_<version>_<arch>.deb from a release build. Needs cargo and dpkg-deb.
#
#   /usr/bin/cocoon                           the program (one file; fonts and icons built in)
#   /usr/share/applications/                  the menu entry
#   /usr/share/icons/hicolor/                 the app icon
#   /usr/share/nautilus-python/extensions/    the Files "Convert To" menu
#
# FFmpeg comes from the system (Depends). LibreOffice is recommended, for office files.
set -e

ROOT="$(cd "$(dirname "$0")" && pwd)"
PKG=cocoon
APP_ID=io.github.webhookstudios.Cocoon
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1 | sed 's/-/~/')"
ARCH="$(dpkg --print-architecture)"

cargo build --release -p cocoon --manifest-path "$ROOT/Cargo.toml"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
install -d "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/share/applications" \
    "$STAGE/usr/share/icons/hicolor/scalable/apps" "$STAGE/usr/share/icons/hicolor/256x256/apps" \
    "$STAGE/usr/share/nautilus-python/extensions" "$STAGE/usr/share/doc/$PKG"
install -m 755 "$ROOT/target/release/cocoon" "$STAGE/usr/bin/cocoon"
install -m 644 "$ROOT/packaging/linux/$APP_ID.desktop" "$STAGE/usr/share/applications/"
install -m 644 "$ROOT/packaging/linux/$APP_ID.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/"
install -m 644 "$ROOT/app/assets/cocoon-256.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"
install -m 644 "$ROOT/packaging/linux/cocoon_nautilus.py" "$STAGE/usr/share/nautilus-python/extensions/"

cat > "$STAGE/usr/share/doc/$PKG/copyright" <<EOT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Cocoon
Source: https://github.com/webhookstudios/cocoon

Files: *
Copyright: $(date +%Y) webhookstudios
License: GPL-2+
 On Debian systems, the full text of the GNU General Public License
 version 2 can be found in /usr/share/common-licenses/GPL-2.

Files: fonts (built into the program)
Copyright: 2023 The Young Serif Project Authors; 2015 The Public Sans Project Authors
License: OFL-1.1

Files: libraries (built into the program)
Copyright: their authors
License: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause
 Cocoon's Legal & Privacy window (Credits) lists them.
EOT
chmod 644 "$STAGE/usr/share/doc/$PKG/copyright"

# The glibc floor is whatever this build machine linked against, so official builds are
# made on an older system (see .github/workflows/installers.yml).
GLIBC="$(objdump -T "$STAGE/usr/bin/cocoon" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -Vu | tail -1)"
cat > "$STAGE/DEBIAN/control" <<EOT
Package: $PKG
Version: $VERSION
Architecture: $ARCH
Maintainer: webhookstudios <354619278+webhookstudios@users.noreply.github.com>
Installed-Size: $(du -sk "$STAGE/usr" | cut -f1)
Depends: libc6 (>= $GLIBC), libgcc-s1, ffmpeg, libegl1, libxkbcommon0, libwayland-client0 | libx11-xcb1
Recommends: libreoffice-writer, libreoffice-calc, libreoffice-impress, python3-nautilus, xdg-desktop-portal
Section: utils
Priority: optional
Homepage: https://webhookstudioapps.netlify.app
Description: File converter for media, pictures, documents and PDFs
 Cocoon turns files into other formats, all on your computer: videos
 (MP4, WebM, MKV, MOV, animated GIF), music and audio (MP3, M4A, OGG,
 Opus, FLAC, WAV), pictures (PNG, JPEG, WebP, AVIF, GIF, TIFF, ICO, PDF),
 documents, slides and spreadsheets (PDF, DOCX, ODT, PPTX, XLSX, CSV and
 more) and PDFs (pages as pictures, text, smaller PDFs, merging). Drop in
 a mix of files, pick a format for each kind, and convert them together.
 Files gets a "Convert To" right-click menu.
 .
 Most documents, slides and spreadsheets need LibreOffice.
 .
 Part of the Sedge family of webhookstudios apps.
EOT

mkdir -p "$ROOT/dist"
OUT="$ROOT/dist/${PKG}_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT" >/dev/null
echo "Built $OUT"

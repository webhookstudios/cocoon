#!/bin/sh
# Builds dist/cocoon_<version>_all.deb. Needs only dpkg-deb.
#
#   /usr/lib/cocoon/                          the program (Python)
#   /usr/bin/cocoon                           the launcher
#   /usr/share/nautilus-python/extensions/    the Files "Convert To" menu
#   /usr/share/icons/hicolor/                 the app icon
set -e

ROOT="$(cd "$(dirname "$0")" && pwd)"
APP_ID=io.github.webhookstudios.Cocoon
VERSION="$(sed -n 's/^__version__ = "\(.*\)"/\1/p' "$ROOT/cocoon/__init__.py")"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

LIB="$STAGE/usr/lib/cocoon"
install -d "$LIB/cocoon/ui" "$LIB/cocoon/engines" "$STAGE/DEBIAN" "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" "$STAGE/usr/share/icons/hicolor/scalable/apps" \
    "$STAGE/usr/share/nautilus-python/extensions" "$STAGE/usr/share/doc/cocoon"

install -m 644 "$ROOT"/cocoon/*.py "$LIB/cocoon/"
install -m 644 "$ROOT"/cocoon/ui/*.py "$LIB/cocoon/ui/"
install -m 644 "$ROOT"/cocoon/engines/*.py "$LIB/cocoon/engines/"
cp -r "$ROOT/cocoon/sedge" "$LIB/cocoon/"
find "$LIB/cocoon/sedge" -name __pycache__ -prune -exec rm -rf {} +
find "$LIB/cocoon/sedge" -type f -exec chmod 644 {} +
install -m 755 "$ROOT/data/cocoon" "$STAGE/usr/bin/cocoon"
install -m 644 "$ROOT/data/$APP_ID.desktop" "$STAGE/usr/share/applications/"
install -m 644 "$ROOT/data/$APP_ID.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/"
install -m 644 "$ROOT/nautilus/cocoon_nautilus.py" "$STAGE/usr/share/nautilus-python/extensions/"

cat > "$STAGE/usr/share/doc/cocoon/copyright" <<EOT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Cocoon
Source: https://github.com/webhookstudios/cocoon

Files: *
Copyright: $(date +%Y) webhookstudios
License: GPL-2+
 On Debian systems, the full text of the GNU General Public License
 version 2 can be found in /usr/share/common-licenses/GPL-2.

Files: */sedge/fonts/*
Copyright: 2023 The Young Serif Project Authors; 2015 The Public Sans Project Authors
License: OFL-1.1
 The full license texts are in the sedge/fonts/ folder.
EOT
chmod 644 "$STAGE/usr/share/doc/cocoon/copyright"

cat > "$STAGE/DEBIAN/control" <<EOT
Package: cocoon
Version: $VERSION
Architecture: all
Maintainer: webhookstudios <354619278+webhookstudios@users.noreply.github.com>
Installed-Size: $(du -sk "$STAGE/usr" | cut -f1)
Depends: python3 (>= 3.10), python3-gi, gir1.2-gtk-4.0, gir1.2-adw-1 (>= 1.8), python3-pil, gir1.2-gdkpixbuf-2.0, gir1.2-gstreamer-1.0, gir1.2-gst-plugins-base-1.0, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, poppler-utils
Recommends: libreoffice-writer, libreoffice-calc, libreoffice-impress, ghostscript, gstreamer1.0-plugins-ugly, gstreamer1.0-plugins-bad, gstreamer1.0-libav, python3-nautilus, librsvg2-common, heif-gdk-pixbuf, libheif-plugin-aomenc, libjxl-gdk-pixbuf, webp-pixbuf-loader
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
 Documents, slides and spreadsheets need LibreOffice; H.264 video needs
 gstreamer1.0-plugins-ugly or -bad.
 .
 Part of the Sedge family of webhookstudios apps.
EOT

mkdir -p "$ROOT/dist"
OUT="$ROOT/dist/cocoon_${VERSION}_all.deb"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT" >/dev/null
echo "Built $OUT"

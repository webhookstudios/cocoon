#!/bin/sh
# Installs Cocoon for you only, running straight from this folder: a "cocoon" command in
# ~/.local/bin, an apps-menu entry (with "Open with" file types) and the Files "Convert To"
# menu. For the proper install, use the deb package. ./uninstall.sh removes it.
set -e
APP_ID=io.github.webhookstudios.Cocoon
ROOT="$(cd "$(dirname "$0")" && pwd)"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN="$HOME/.local/bin/cocoon"
EXT="$DATA/nautilus-python/extensions/cocoon_nautilus.py"

if ! python3 -c "import gi; gi.require_version('Gtk', '4.0'); gi.require_version('Adw', '1'); gi.require_version('Gst', '1.0'); import PIL" 2>/dev/null; then
    cat >&2 <<EOM
Cocoon needs Python 3 with GTK 4, libadwaita, GStreamer and Pillow. Install them, then run this again:

  sudo apt install python3-gi gir1.2-gtk-4.0 gir1.2-adw-1 gir1.2-gstreamer-1.0 python3-pil poppler-utils
EOM
    exit 1
fi

mkdir -p "$DATA/applications" "$DATA/icons/hicolor/scalable/apps" "$(dirname "$EXT")" "$(dirname "$BIN")"
cat > "$BIN" <<EOT
#!/bin/sh
PYTHONPATH="$ROOT" exec python3 -m cocoon "\$@"
EOT
chmod 755 "$BIN"
cp "$ROOT/data/$APP_ID.svg" "$DATA/icons/hicolor/scalable/apps/"
sed -e "s|^Exec=.*|Exec=$BIN %F|" "$ROOT/data/$APP_ID.desktop" > "$DATA/applications/$APP_ID.desktop"
cp "$ROOT/nautilus/cocoon_nautilus.py" "$EXT"
update-desktop-database "$DATA/applications" 2>/dev/null || true
# A user icon folder can carry an old icon list that hides new icons, so rebuild it.
[ -f "$DATA/icons/hicolor/icon-theme.cache" ] && gtk-update-icon-cache -f -q --ignore-theme-index "$DATA/icons/hicolor" 2>/dev/null || true

echo "Cocoon is in your apps menu, and \"cocoon FILE...\" works in a terminal."
if python3 -c "import gi; gi.require_version('Nautilus', '4.1')" 2>/dev/null || \
   python3 -c "import gi; gi.require_version('Nautilus', '4.0')" 2>/dev/null; then
    echo "Run \"nautilus -q\" once (this closes open Files windows) to get Convert To in the right-click menu."
else
    echo "For Convert To in the Files right-click menu, also run \"sudo apt install python3-nautilus\", then \"nautilus -q\"."
fi
command -v soffice >/dev/null || echo "Documents, slides and spreadsheets need LibreOffice: sudo apt install libreoffice-writer libreoffice-calc libreoffice-impress"

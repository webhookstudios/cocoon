#!/bin/sh
# Removes what install.sh added. Your settings stay in ~/.config/cocoon.
APP_ID=io.github.webhookstudios.Cocoon
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/cocoon" "$DATA/applications/$APP_ID.desktop" \
      "$DATA/icons/hicolor/scalable/apps/$APP_ID.svg" \
      "$DATA/nautilus-python/extensions/cocoon_nautilus.py"
rm -rf "${XDG_CACHE_HOME:-$HOME/.cache}/cocoon"
update-desktop-database "$DATA/applications" 2>/dev/null || true
[ -f "$DATA/icons/hicolor/icon-theme.cache" ] && gtk-update-icon-cache -f -q --ignore-theme-index "$DATA/icons/hicolor" 2>/dev/null || true
echo "Cocoon is removed. Run \"nautilus -q\" to drop Convert To from Files."

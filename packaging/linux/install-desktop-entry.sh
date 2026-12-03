#!/bin/sh
# Installs the desktop entry and icon for the current user, so Wayland
# compositors (KDE, GNOME) show the Amunduh logo for app id dev.maharianto.Amunduh.
set -eu
here=$(dirname "$0")
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 "$here/dev.maharianto.Amunduh.desktop" "$data/applications/dev.maharianto.Amunduh.desktop"
install -Dm644 "$here/icons/hicolor/256x256/apps/dev.maharianto.Amunduh.png" "$data/icons/hicolor/256x256/apps/dev.maharianto.Amunduh.png"
echo "Installed to $data. Exec=amunduh-app must be on PATH to launch from the menu."

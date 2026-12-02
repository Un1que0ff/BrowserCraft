#!/bin/sh
# Installs BrowserCraft for your Linux user (no root needed):
#   ~/.local/share/browsercraft/   the program and its scripts folder
#   ~/.local/bin/browsercraft      command to start it
#   menu entry + icon              (BrowserCraft in your app menu)
# BrowserCraft was called Suppa Browser before 0.15: an old installation is
# replaced (your settings, tabs and passwords are kept and moved over).
# Run it from the unpacked download folder:   sh install.sh
# Remove it again with:                       sh install.sh --uninstall
set -e
here=$(cd "$(dirname "$0")" && pwd)
dest="${XDG_DATA_HOME:-$HOME/.local/share}/browsercraft"
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"

if [ "$1" = "--uninstall" ]; then
  rm -rf "$dest" "$bin/browsercraft" "$apps/browsercraft.desktop"
  command -v update-desktop-database >/dev/null && update-desktop-database "$apps" 2>/dev/null || true
  echo "BrowserCraft removed. Your settings and tabs stay in ~/.local/share/BrowserCraft (delete that folder to remove them too)."
  exit 0
fi

# Suppa Browser (the old name): its program files go; its data is moved by
# BrowserCraft itself on the first start.
old="${XDG_DATA_HOME:-$HOME/.local/share}/suppa-browser"
rm -rf "$old" "$bin/suppa" "$apps/suppa.desktop"

if [ ! -x "$here/browsercraft" ]; then
  echo "browsercraft not found next to install.sh - unpack the whole download first."
  exit 1
fi
mkdir -p "$dest" "$bin"
cp "$here/browsercraft" "$dest/browsercraft"
# Interface files are updated; your own filter rules and user scripts are kept.
mkdir -p "$dest/scripts"
for f in "$here"/scripts/*; do
  name=$(basename "$f")
  case "$name" in
    filters|userscripts) mkdir -p "$dest/scripts/$name"; cp -n "$f"/* "$dest/scripts/$name/" 2>/dev/null || true ;;
    *) cp -r "$f" "$dest/scripts/" ;;
  esac
done
ln -sf "$dest/browsercraft" "$bin/browsercraft"
"$dest/browsercraft" --install-desktop
echo "BrowserCraft is installed. Start it from your app menu or with: browsercraft"
case ":$PATH:" in *":$bin:"*) ;; *) echo "(Add $bin to your PATH to start it by typing 'browsercraft'.)" ;; esac

# The web engine (WebKitGTK) comes from your system.
if ! ldd "$dest/browsercraft" | grep -q "not found"; then exit 0; fi
echo
echo "Missing system libraries. Install WebKitGTK 4.1, for example:"
echo "  Ubuntu / Debian:  sudo apt install libwebkit2gtk-4.1-0"
echo "  Fedora:           sudo dnf install webkit2gtk4.1"
echo "  Arch:             sudo pacman -S webkit2gtk-4.1"

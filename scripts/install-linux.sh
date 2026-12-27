#!/usr/bin/env bash
# Install Whaler for the current Linux user: binary, desktop entry, AppStream metadata, and icon theme.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_ID="me.whynbnb.whaler"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_SRC="${1:-$ROOT/target/release/whaler}"
BIN_DIR="$HOME/.local/bin"
BIN_DST="$BIN_DIR/whaler"

if [[ ! -x "$BIN_SRC" ]]; then
    echo "Whaler binary not found at $BIN_SRC" >&2
    echo "Build it first with: cargo build --release" >&2
    exit 1
fi

install -Dm755 "$BIN_SRC" "$BIN_DST"
install -d "$DATA_HOME/applications" "$DATA_HOME/icons/hicolor" "$DATA_HOME/metainfo"
cp -R "$ROOT/assets/linux/icons/hicolor/." "$DATA_HOME/icons/hicolor/"
install -Dm644 "$ROOT/assets/linux/$APP_ID.metainfo.xml" "$DATA_HOME/metainfo/$APP_ID.metainfo.xml"

DESKTOP_DST="$DATA_HOME/applications/$APP_ID.desktop"
sed "s|^Exec=.*|Exec=\"$BIN_DST\"|" "$ROOT/assets/linux/$APP_ID.desktop" > "$DESKTOP_DST"
chmod 644 "$DESKTOP_DST"

# Remove launchers/icons from the pre-app-id layout (2019-2026) if they exist.
rm -f "$DATA_HOME/applications/whaler.desktop"
for old_icon in "$DATA_HOME"/icons/hicolor/*/apps/whaler.png; do
    [[ -e "$old_icon" ]] && rm -f "$old_icon"
done

if command -v appstreamcli >/dev/null 2>&1; then
    appstreamcli refresh-cache --force >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$DATA_HOME/applications" >/dev/null 2>&1 || true
fi
for sycoca in kbuildsycoca6 kbuildsycoca5; do
    if command -v "$sycoca" >/dev/null 2>&1; then
        "$sycoca" >/dev/null 2>&1 || true
        break
    fi
done

echo "Installed $BIN_DST"
echo "Installed $DESKTOP_DST"
echo "Installed $DATA_HOME/metainfo/$APP_ID.metainfo.xml"
echo "Installed icons under $DATA_HOME/icons/hicolor"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "Note: $BIN_DIR is not in PATH; the desktop launcher still works, or add it to run 'whaler' from a terminal." ;;
esac

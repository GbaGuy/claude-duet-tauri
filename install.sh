#!/usr/bin/env bash
# Build Claude Duet and install it for the current user (no root needed).
#   ./install.sh            build + install into ~/.local
#   ./install.sh uninstall  remove it again
set -euo pipefail
cd "$(dirname "$0")"

APP_ID=io.github.gbaguy.claudeduet
BIN_DIR="$HOME/.local/bin"
APPS_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/512x512/apps"

if [[ "${1:-}" == "uninstall" ]]; then
  rm -f "$BIN_DIR/claude-duet" "$APPS_DIR/$APP_ID.desktop" "$ICON_DIR/$APP_ID.png"
  update-desktop-database "$APPS_DIR" 2>/dev/null || true
  echo "Removed Claude Duet."
  exit 0
fi

cargo build --release --features custom-protocol

install -Dm755 target/release/claude-duet "$BIN_DIR/claude-duet"
install -Dm644 icons/icon.png "$ICON_DIR/$APP_ID.png"
install -d "$APPS_DIR"
sed "s|^Exec=.*|Exec=$BIN_DIR/claude-duet|" "$APP_ID.desktop" > "$APPS_DIR/$APP_ID.desktop"
update-desktop-database "$APPS_DIR" 2>/dev/null || true
gtk-update-icon-cache -q "$HOME/.local/share/icons/hicolor" 2>/dev/null || true

echo "Installed. Run 'claude-duet' or pick Claude Duet in your launcher."

#!/usr/bin/env bash
# Compila e instala só para o usuário atual: binário, ícone e atalho no menu.
set -euo pipefail
cd "$(dirname "$0")/.."
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 src-tauri/target/release/legendario "$HOME/.local/bin/legendario"
install -Dm644 src-tauri/icons/icon.png "$data/icons/hicolor/512x512/apps/legendario.png"
mkdir -p "$data/applications"
cat > "$data/applications/legendario.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Legendário
Comment=Baixa e sincroniza legendas em português
Exec="$HOME/.local/bin/legendario"
Icon=legendario
Categories=AudioVideo;Video;
StartupWMClass=legendario
DESKTOP
echo "Instalado. Procure por Legendário no menu."

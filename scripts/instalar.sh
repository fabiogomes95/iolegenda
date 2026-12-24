#!/usr/bin/env bash
# Compila e instala só para o usuário atual: binário, ícone e atalho no menu.
set -euo pipefail
cd "$(dirname "$0")/.."
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 src-tauri/target/release/iolegenda "$HOME/.local/bin/iolegenda"
install -Dm644 src-tauri/icons/icon.png "$data/icons/hicolor/512x512/apps/iolegenda.png"
mkdir -p "$data/applications"
cat > "$data/applications/iolegenda.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=io.legenda
Comment=Baixa e sincroniza legendas em português
Exec="$HOME/.local/bin/iolegenda"
Icon=iolegenda
Categories=AudioVideo;Video;
StartupWMClass=iolegenda
DESKTOP
# Restos de quando o app se chamava Legendário.
rm -f "$HOME/.local/bin/legendario" "$data/applications/legendario.desktop" "$data/icons/hicolor/512x512/apps/legendario.png"
echo "Instalado. Procure por io.legenda no menu."

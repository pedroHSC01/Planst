#!/usr/bin/env bash
# Installs what Planst needs to build and run on Zorin OS / Ubuntu 22.04+ / Debian 12+.
# It does not install Claude Code: see the README (optional, only to use the Pro/Max subscription).
set -euo pipefail

if ! command -v apt-get >/dev/null 2>&1; then
  echo "This script uses apt (Debian/Ubuntu/Zorin). On another distro, install the equivalents of:"
  echo "  webkit2gtk-4.1, gtk3, librsvg, ayatana-appindicator, openssl, build tools, curl, poppler"
  exit 1
fi

echo "==> System packages (asks for the sudo password)"
sudo apt-get update
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev \
  libssl-dev build-essential pkg-config curl file poppler-utils

if command -v cargo >/dev/null 2>&1; then
  echo "==> Rust is already installed: $(rustc --version)"
else
  echo "==> Installing Rust with rustup"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

echo
echo "Done. To run:  cd src-tauri && cargo run --release"
if ! command -v claude >/dev/null 2>&1; then
  echo "Tip: to use the Pro/Max subscription, install Claude Code (npm install -g @anthropic-ai/claude-code)"
  echo "     and log in with 'claude'. Or use an API key in Settings › AI provider."
fi

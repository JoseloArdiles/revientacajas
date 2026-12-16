#!/usr/bin/env bash
# =====================================================================
#  Actualiza el juego publicado con la última versión de GitHub.
#
#  Uso (en el servidor):   sudo bash /opt/revientacajas/deploy/actualizar.sh
# =====================================================================
set -euo pipefail

DIR_CODIGO="/opt/revientacajas"
export RUSTUP_HOME="/opt/rust/rustup"
export CARGO_HOME="/opt/rust/cargo"
export PATH="$CARGO_HOME/bin:$PATH"

git -C "$DIR_CODIGO" pull --ff-only
cargo build --release --manifest-path "$DIR_CODIGO/Cargo.toml"
install -m 755 "$DIR_CODIGO/target/release/revientacajas" /usr/local/bin/revientacajas
install -m 644 "$DIR_CODIGO/deploy/revientacajas-web.service" /etc/systemd/system/
systemctl daemon-reload
systemctl restart revientacajas-web
echo "Juego actualizado: $(git -C "$DIR_CODIGO" log -1 --format='%h %s')"

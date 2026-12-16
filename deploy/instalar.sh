#!/usr/bin/env bash
# =====================================================================
#  Instala Revientacajas como juego web en un servidor Ubuntu.
#
#  Qué hace:
#    1. Instala lo necesario para compilar (y una memoria swap si hace falta).
#    2. Instala Rust en /opt/rust.
#    3. Descarga el repositorio, compila el juego y lo deja en
#       /usr/local/bin/revientacajas.
#    4. Instala ttyd (terminal web) como servicio, escuchando SOLO en la
#       propia máquina (127.0.0.1:7681). Cloudflare Tunnel lo publica.
#
#  Uso (en el servidor):   sudo bash instalar.sh
# =====================================================================
set -euo pipefail

REPO="https://github.com/JoseloArdiles/revientacajas.git"
DIR_CODIGO="/opt/revientacajas"
export RUSTUP_HOME="/opt/rust/rustup"
export CARGO_HOME="/opt/rust/cargo"
export PATH="$CARGO_HOME/bin:$PATH"

echo "==> Paquetes del sistema"
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q build-essential git curl ca-certificates ttyd

echo "==> Memoria swap (las máquinas de 1 GB la necesitan para compilar)"
if ! swapon --show | grep -q .; then
    fallocate -l 2G /swapfile
    chmod 600 /swapfile
    mkswap /swapfile
    swapon /swapfile
    echo '/swapfile none swap sw 0 0' >> /etc/fstab
fi

echo "==> Rust"
if [ ! -x "$CARGO_HOME/bin/cargo" ]; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --profile minimal --default-toolchain stable --no-modify-path
fi

echo "==> Usuario sin privilegios para el juego"
if ! id juego >/dev/null 2>&1; then
    useradd --system --no-create-home --shell /usr/sbin/nologin juego
fi

echo "==> Código y compilación"
if [ -d "$DIR_CODIGO/.git" ]; then
    git -C "$DIR_CODIGO" pull --ff-only
else
    git clone "$REPO" "$DIR_CODIGO"
fi
cargo build --release --manifest-path "$DIR_CODIGO/Cargo.toml"
install -m 755 "$DIR_CODIGO/target/release/revientacajas" /usr/local/bin/revientacajas

echo "==> Servicio de terminal web (ttyd)"
# El paquete ttyd de Ubuntu trae su propio servicio, que ofrece una
# pantalla de inicio de sesión del sistema en el puerto 7681. Lo apagamos
# y bloqueamos: nunca debe quedar expuesto, y además ocupa nuestro puerto.
systemctl disable --now ttyd 2>/dev/null || true
systemctl mask ttyd
install -m 644 "$DIR_CODIGO/deploy/revientacajas-web.service" /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now revientacajas-web
systemctl restart revientacajas-web

echo "==> Comprobación"
sleep 2
systemctl is-active revientacajas-web
sudo -u juego /usr/local/bin/revientacajas < /dev/null | grep -q "R E V I E N T A C A J A S" \
    && echo "El juego arranca correctamente con el usuario 'juego'."
echo "Listo. Falta publicarlo con Cloudflare Tunnel (ver deploy/README.md)."

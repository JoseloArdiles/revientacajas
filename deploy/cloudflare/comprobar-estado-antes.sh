#!/usr/bin/env bash
# Comprueba que deploy/cloudflare/wrangler.jsonc sigue en el estado «antes del cambio» (plan
# maestro 6.11.1): sin rutas, sin dominio personalizado, sin workers.dev y con las URL de versión
# apagadas. Lo ejecutan los trabajos con token de web-vista-previa.yml y de web.yml antes de llamar
# a wrangler, para que ningún despliegue de S7 a H1 pueda tocar revientacajas.joseardiles.online.
#
# La PR (a) de la fase 3 de 6.11.5 (el día del cambio) cambia web.yml para que no lo ejecute; en
# web-vista-previa.yml se queda siempre, porque su token no debe tocar rutas nunca.
#
# Uso: bash deploy/cloudflare/comprobar-estado-antes.sh [ruta/a/wrangler.jsonc]
set -euo pipefail
CONFIG="${1:-$(dirname "$0")/wrangler.jsonc}"
fallos=0
falla() { printf 'FALLA  %s\n' "$1"; fallos=$((fallos + 1)); }

# Sin comentarios de línea, para no confundir el texto de un comentario con un ajuste.
sin_comentarios="$(sed -E 's#(^|[[:space:]])//.*$##' "$CONFIG")"

grep -Eq '"(routes|route)"[[:space:]]*:' <<<"$sin_comentarios" && falla "declara rutas (routes/route)"
grep -Eq '"custom_domain"' <<<"$sin_comentarios" && falla "declara un dominio personalizado"
grep -Eq 'joseardiles\.online' <<<"$sin_comentarios" && falla "nombra un dominio de joseardiles.online"
grep -Eq '"workers_dev"[[:space:]]*:[[:space:]]*false' <<<"$sin_comentarios" || falla "falta \"workers_dev\": false"
grep -Eq '"preview_urls"[[:space:]]*:[[:space:]]*false' <<<"$sin_comentarios" || falla "falta \"preview_urls\": false"
grep -Eq '"main"[[:space:]]*:' <<<"$sin_comentarios" && falla "declara código de Worker (main): este Worker es solo de archivos estáticos"
grep -Eq '"build"[[:space:]]*:' <<<"$sin_comentarios" && falla "declara una orden de compilación (build): wrangler la ejecutaría con el token"

if [ "$fallos" -gt 0 ]; then
    echo "$CONFIG no está en el estado «antes del cambio» (6.11.1)."
    exit 1
fi
echo "OK     $CONFIG está en el estado «antes del cambio»: sin rutas, sin dominio, sin direcciones."

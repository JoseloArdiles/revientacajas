#!/usr/bin/env bash
# Comprueba deploy/cloudflare/datos/wrangler.jsonc antes de usar un token (plan maestro 6.11.6 y spike
# S12). Lo ejecuta el trabajo con token de `datos.yml` (fase desplegada de S12 y WE06) antes de llamar
# a wrangler. Falla si:
#
# - el `database_id` sigue siendo el marcador (la base de S12 todavía no existe);
# - la ruta no es SOLO `revientacajas-ensayo.joseardiles.online/datos/*` (regla 2 de «Las versiones
#   internas», 6.11.5: ningún otro nombre de joseardiles.online), o hay un dominio personalizado;
# - `workers_dev` o `preview_urls` no están en `false` (sería otro origen);
# - los registros no están apagados (`observability.enabled` e `invocation_logs` en `false`);
# - `main` no es el Worker compilado (build/index.js): el espía de las pruebas nunca se despliega;
# - falta el interruptor `RECOGIDA`.
#
# Cuando WE06 pase la ruta al nombre del juego, esta comprobación cambia en esa misma PR.
#
# Uso: bash deploy/cloudflare/datos/comprobar-datos.sh [ruta/a/wrangler.jsonc]
set -euo pipefail
CONFIG="${1:-$(dirname "$0")/wrangler.jsonc}"
fallos=0
falla() { printf 'FALLA  %s\n' "$1"; fallos=$((fallos + 1)); }

# Sin comentarios de línea, para no confundir el texto de un comentario con un ajuste.
sin_comentarios="$(sed -E 's/\r$//; s#(^|[[:space:]])//.*$##' "$CONFIG")"

grep -Eq '"database_id"[[:space:]]*:[[:space:]]*"00000000-0000-0000-0000-000000000000"' <<<"$sin_comentarios" \
    && falla "el database_id es el marcador: crea la base (jurisdicción eu) y pega su id"
grep -Eq '"database_id"' <<<"$sin_comentarios" || falla "falta el database_id"

# Todos los nombres de joseardiles.online que aparecen, salvo la zona, deben ser el del ensayo.
nombres="$(grep -Eo '[a-z0-9.-]*joseardiles\.online' <<<"$sin_comentarios" | sort -u)"
while IFS= read -r nombre; do
    case "$nombre" in
        ''|joseardiles.online|revientacajas-ensayo.joseardiles.online) ;;
        *) falla "nombra $nombre: en S12 solo vale revientacajas-ensayo.joseardiles.online" ;;
    esac
done <<<"$nombres"
patrones="$(grep -Eo '"pattern"[[:space:]]*:[[:space:]]*"[^"]*"' <<<"$sin_comentarios" | sed -E 's/.*"([^"]*)"$/\1/')"
[ "$patrones" = "revientacajas-ensayo.joseardiles.online/datos/*" ] \
    || falla "la única ruta debe ser revientacajas-ensayo.joseardiles.online/datos/* (hay: ${patrones:-ninguna})"
grep -Eq '"custom_domain"' <<<"$sin_comentarios" && falla "declara un dominio personalizado"

grep -Eq '"workers_dev"[[:space:]]*:[[:space:]]*false' <<<"$sin_comentarios" || falla "falta \"workers_dev\": false"
grep -Eq '"preview_urls"[[:space:]]*:[[:space:]]*false' <<<"$sin_comentarios" || falla "falta \"preview_urls\": false"
grep -Eq '"observability"[[:space:]]*:[[:space:]]*\{[[:space:]]*"enabled"[[:space:]]*:[[:space:]]*false' <<<"$sin_comentarios" \
    || falla "falta \"observability\": { \"enabled\": false"
grep -Eq '"invocation_logs"[[:space:]]*:[[:space:]]*false' <<<"$sin_comentarios" || falla "falta \"invocation_logs\": false"
grep -Eq '"main"[[:space:]]*:[[:space:]]*"\.\./\.\./\.\./servicios/datos/build/index\.js"' <<<"$sin_comentarios" \
    || falla "main no es ../../../servicios/datos/build/index.js"
grep -Eq '"RECOGIDA"[[:space:]]*:[[:space:]]*"(abierta|cerrada)"' <<<"$sin_comentarios" || falla "falta la variable RECOGIDA"

if [ "$fallos" -gt 0 ]; then
    echo "$CONFIG no se puede desplegar."
    exit 1
fi
echo "OK     $CONFIG: base creada, solo la ruta del ensayo, sin workers.dev y sin registros."

#!/usr/bin/env bash
# Comprueba que el artefacto `web` (app/build) que llega a un trabajo con token solo trae archivos
# estáticos para servir (plan maestro 6.11.5, «wrangler.jsonc y los flujos»): el trabajo con el
# token no ejecuta nada de lo descargado, y wrangler tampoco debe encontrar nada que ejecutar.
#
# Uso: bash deploy/cloudflare/comprobar-artefacto.sh app/build
set -euo pipefail
DIR="${1:?Uso: comprobar-artefacto.sh <carpeta>}"
fallos=0
falla() { printf 'FALLA  %s\n' "$1"; fallos=$((fallos + 1)); }

[ -f "$DIR/index.html" ] || falla "no hay index.html"
[ -f "$DIR/_headers" ] || falla "no hay _headers"
grep -q "sha256-" "$DIR/_headers" || falla "_headers sin sellar (falta scripts/sellar-cabeceras.mjs)"
# Un _worker.js convertiría los archivos en código; _redirects y .assetsignore no los genera la web.
for prohibido in _worker.js _routes.json _redirects .assetsignore; do
    [ -e "$DIR/$prohibido" ] && falla "trae $prohibido"
done
# Nada de enlaces simbólicos que apunten fuera.
[ -z "$(find "$DIR" -type l -print -quit)" ] || falla "trae enlaces simbólicos"

if [ "$fallos" -gt 0 ]; then
    echo "El artefacto de $DIR no se sube."
    exit 1
fi
echo "OK     $DIR: $(find "$DIR" -type f | wc -l) archivos estáticos, _headers sellado."

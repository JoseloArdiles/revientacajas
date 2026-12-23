#!/usr/bin/env bash
# Comprueba qué sirve cada nombre del proyecto (plan 6.11.5). Solo mira: no cambia nada.
#
#   bash deploy/comprobar-dominios.sh antes      el principal sigue con el juego de terminal
#   bash deploy/comprobar-dominios.sh despues    el principal ya tiene la web nueva
#
# Termina con el número de comprobaciones que fallan: 0 es que todo está bien.
set -u
case "${1:-}" in
antes | despues) FASE="$1" ;;
*)
    echo "Uso: bash deploy/comprobar-dominios.sh antes|despues" >&2
    exit 64
    ;;
esac
PRINCIPAL="revientacajas.joseardiles.online"
TERMINAL="revientacajas-terminal.joseardiles.online"
fallos=0

# comprobar "lo que tiene que pasar" orden [argumentos]
comprobar() {
    local texto="$1"
    shift
    if "$@"; then
        printf 'OK     %s\n' "$texto"
    else
        printf 'FALLA  %s\n' "$texto"
        fallos=$((fallos + 1))
    fi
}

pagina() { curl -fsS --max-time 10 "https://$1$2" 2>/dev/null; }

# ttyd, la terminal web, contesta {"token": ""} en /token. La web nueva, no.
es_terminal() { pagina "$1" /token | grep '"token"' >/dev/null; }
# El título de la portada (app/src/app.html) está en todas las páginas de la web nueva.
es_web() { pagina "$1" "$2" | grep '<title>Revientacajas: el golpe del siglo</title>' >/dev/null; }
con_csp() { curl -fsSI --max-time 10 "https://$1/" 2>/dev/null | grep -i '^content-security-policy:' >/dev/null; }
redirige() {
    local respuesta
    respuesta="$(curl -sS -o /dev/null --max-time 10 -w '%{http_code} %{redirect_url}' "http://$1/" 2>/dev/null)"
    [ "$respuesta" = "301 https://$1/" ] || [ "$respuesta" = "308 https://$1/" ]
}

comprobar "El juego de terminal responde en $TERMINAL" es_terminal "$TERMINAL"
comprobar "http://$TERMINAL lleva a HTTPS" redirige "$TERMINAL"
comprobar "http://$PRINCIPAL lleva a HTTPS" redirige "$PRINCIPAL"

if [ "$FASE" = antes ]; then
    comprobar "$PRINCIPAL sigue con el juego de terminal" es_terminal "$PRINCIPAL"
else
    comprobar "La web nueva responde en $PRINCIPAL" es_web "$PRINCIPAL" /
    comprobar "Un enlace profundo (/plano) también da la web" es_web "$PRINCIPAL" /plano
    comprobar "La web nueva lleva su cabecera de seguridad (CSP)" con_csp "$PRINCIPAL"
fi
exit "$fallos"

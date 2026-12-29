#!/bin/sh
# Enseña el aviso del modo clásico, si hay uno puesto, y abre el juego de terminal (plan 6.11.5).
#
# El juego (src/) no cambia: el aviso vive fuera, en deploy/aviso.txt. Si ese archivo no existe, la
# partida empieza directamente, como siempre. Los textos preparados están en deploy/avisos/.
#
# El servicio lo ejecuta desde el propio repositorio (/opt/revientacajas), sin instalarlo en otro sitio:
# así, un `git pull` trae a la vez el servicio y lo que necesita.
AVISO="${REVIENTACAJAS_AVISO:-/opt/revientacajas/deploy/aviso.txt}"
JUEGO="${REVIENTACAJAS_JUEGO:-/usr/local/bin/revientacajas}"

if [ -r "$AVISO" ]; then
    printf '\n'
    cat "$AVISO"
    # Sin esta espera, el juego limpiaría la pantalla y nadie llegaría a leerlo. Si se cierra la pestaña,
    # `read` falla y no se abre ninguna partida.
    printf '\n  Pulsa Intro para empezar la noche. '
    read -r _tecla || exit 0
    printf '\n'
fi
exec "$JUEGO"

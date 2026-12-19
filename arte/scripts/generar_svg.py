# -*- coding: utf-8 -*-
"""
Genera el dial de la caja (ART-U05) en SVG a partir de datos (plan maestro 5.11).

Va encima de la capa frontal sin dial, en el anclaje que calcula Blender, así que su geometría
copia la del dial 3D de `construir_caja_fuerte.py` (el dial del render y el SVG tienen que
coincidir en el fotograma 01: mismo cero arriba, mismo sentido de numeración y mismo radio):

  3D (metros)                 SVG (viewBox 0 0 200 200; el anillo fijo mide 95)
  anillo fijo   r 0,188       r 95
  esfera        r 0,156       r 78
  marcas        hasta r 0,141 hasta r 72,5   (100 marcas: larga cada 10, media cada 5)
  números       en r 0,104    en r 52        (0 a 90, en sentido antihorario visto de frente)
  pomo          r 0,064       r 33

Convenciones (5.11.2): colores LITERALES de los tokens (Inkscape y los rasterizadores los
entienden) y una clase por material; el componente los sustituye por variables CSS con el tinte de
luz de cada modo. Nunca `var()` en un atributo. Ningún comentario con dos guiones seguidos.

Uso:  python arte/scripts/generar_svg.py
Escribe `arte/svg/generados/dial.svg` (la fuente, que no se edita a mano) y su copia para la
interfaz, `app/src/lib/caja/dial.svg`, que el componente incrusta en la página.
"""
import math
import os
import sys

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from herrumbre import ARTE, RAIZ_REPO  # noqa: E402
from herrumbre.tokens import Tokens  # noqa: E402

DESTINOS = [
    os.path.join(ARTE, "svg", "generados", "dial.svg"),
    os.path.join(RAIZ_REPO, "app", "src", "lib", "caja", "dial.svg"),
]
# Luz y sombra del latón: no son tokens (el componente las tiñe por modo).
LUZ, SOMBRA_LATON, SOMBRA = "#FFF3C4", "#8A6A1E", "#04100D"


def f(x):
    """Dos decimales sin ceros sobrantes: SVG compacto y diferencias legibles."""
    s = f"{x:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def dial(tok):
    laton = tok.color("placa")
    marfil = tok.color("marfil-esfera")
    tinta = tok.color("tinta-esfera")
    granate = tok.color("granate", "noche")

    grupos = {}
    for i in range(100):
        a = 2 * math.pi * i / 100  # antihorario visto de frente, 0 arriba
        largo, ancho = (11, 1.6) if i % 10 == 0 else ((7.5, 1.25) if i % 5 == 0 else (4.5, 1.0))
        r1, r0 = 72.5, 72.5 - largo
        ux, uy = -math.sin(a), -math.cos(a)  # en SVG la y crece hacia abajo
        grupos.setdefault(ancho, []).append(
            f"M{f(100 + ux * r0)} {f(100 + uy * r0)}L{f(100 + ux * r1)} {f(100 + uy * r1)}")
    trazos = "\n      ".join(
        f'<path stroke-width="{f(w)}" d="{"".join(ds)}"/>' for w, ds in sorted(grupos.items(), reverse=True))

    numeros = []
    for n in range(0, 100, 10):
        a = 2 * math.pi * n / 100
        x, y = 100 - math.sin(a) * 52, 100 - math.cos(a) * 52
        numeros.append(f'<text x="{f(x)}" y="{f(y)}" transform="rotate({f(-n * 3.6)} {f(x)} {f(y)})">{n}</text>')
    numeros_svg = "\n      ".join(numeros)

    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200" class="dial" aria-hidden="true" focusable="false">
  <!-- Dial de Ferrán y Cía. (ART-U05). Generado por arte/scripts/generar_svg.py: no se edita a mano.
       Decorativo: la respuesta real del jugador es un grupo de opciones, no el dibujo.
       Colores literales de los tokens y una clase por material; el componente los cambia por el
       tinte de luz de cada modo. El giro se aplica con CSS sobre el grupo esfera. -->
  <defs>
    <radialGradient id="dial-laton" cx="38%" cy="32%" r="75%">
      <stop offset="0" stop-color="{LUZ}" class="dial-luz"/>
      <stop offset=".45" stop-color="{laton}" class="dial-laton"/>
      <stop offset="1" stop-color="{SOMBRA_LATON}" class="dial-laton-sombra"/>
    </radialGradient>
    <radialGradient id="dial-pomo" cx="40%" cy="35%" r="70%">
      <stop offset="0" stop-color="{LUZ}" class="dial-luz"/>
      <stop offset=".5" stop-color="{laton}" class="dial-laton"/>
      <stop offset="1" stop-color="{SOMBRA_LATON}" class="dial-laton-sombra"/>
    </radialGradient>
  </defs>
  <g id="dial-sombra"><circle cx="102" cy="104" r="96" fill="{SOMBRA}" fill-opacity=".45" class="dial-sombra"/></g>
  <g id="dial-anillo-fijo">
    <circle cx="100" cy="100" r="95" fill="url(#dial-laton)" stroke="{tinta}" stroke-width="1.5" class="dial-trazo"/>
    <circle cx="100" cy="100" r="81" fill="none" stroke="{tinta}" stroke-opacity=".55" stroke-width="1" class="dial-trazo"/>
    <path id="dial-indice" d="M94 6.5h12L100 16.5z" fill="{granate}" stroke="{tinta}" stroke-width=".75" class="dial-granate dial-trazo"/>
  </g>
  <g id="dial-esfera" class="dial-giro">
    <circle cx="100" cy="100" r="78" fill="{marfil}" stroke="{tinta}" stroke-width="1.25" class="dial-esfera dial-trazo"/>
    <g id="dial-marcas" stroke="{tinta}" stroke-linecap="butt" fill="none" class="dial-trazo">
      {trazos}
    </g>
    <g id="dial-numeros" fill="{tinta}" class="dial-tinta" font-family="Besley, Georgia, serif"
       font-size="11" font-weight="700" text-anchor="middle" dominant-baseline="central">
      {numeros_svg}
    </g>
    <g id="dial-pomo-grupo">
      <circle cx="100" cy="100" r="33" fill="url(#dial-pomo)" stroke="{tinta}" stroke-width="1.25" class="dial-trazo"/>
      <circle cx="100" cy="100" r="30.5" fill="none" stroke="{tinta}" stroke-opacity=".5"
              stroke-width="2.5" stroke-dasharray="1 2.2" class="dial-trazo"/>
      <circle cx="100" cy="100" r="22" fill="url(#dial-pomo)" stroke="{tinta}" stroke-opacity=".6" stroke-width="1" class="dial-trazo"/>
    </g>
  </g>
</svg>
'''


def main():
    svg = dial(Tokens.leer())
    assert "--" not in svg.split("<!--", 1)[1].split("-->", 1)[0], "un comentario XML no admite dos guiones"
    for ruta in DESTINOS:
        os.makedirs(os.path.dirname(ruta), exist_ok=True)
        with open(ruta, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(svg)
        print(f"{os.path.relpath(ruta, RAIZ_REPO)}: {len(svg.encode('utf-8'))} bytes")


if __name__ == "__main__":
    main()

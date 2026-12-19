# -*- coding: utf-8 -*-
"""
Prueba del pipeline 2D: genera el dial de la interfaz y un juego de iconos de muestra
con las convenciones de la sección «Pipeline 2D» (viewBox, currentColor, tokens CSS,
texto real), más una página de prueba que los compone sobre la capa 3D frontal.

Uso:  python generar_svg.py            (escribe en ../svg/)
"""
import math
import os

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SVG = os.path.join(RAIZ, "svg")
os.makedirs(os.path.join(SVG, "iconos"), exist_ok=True)
os.makedirs(os.path.join(SVG, "interfaz"), exist_ok=True)


def f(x):
    """Redondeo a 2 decimales sin ceros sobrantes (SVG compacto y diff legible)."""
    s = f"{x:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


# ---------------------------------------------------------------------------
# Dial (componente firmado). viewBox 0 0 200 200, centro (100, 100).
# Colores de MATERIAL (no cambian con el tema: el latón es latón con cualquier luz)
# con respaldo; el sombreado sí cambia con el tema mediante --dial-luz y --dial-sombra.
# ---------------------------------------------------------------------------
marcas = []
for i in range(100):
    a = 2 * math.pi * i / 100              # antihorario visto de frente, 0 arriba
    largo, ancho = (11, 1.6) if i % 10 == 0 else ((7.5, 1.25) if i % 5 == 0 else (4.5, 1.0))
    r1, r0 = 72.5, 72.5 - largo
    ux, uy = -math.sin(a), -math.cos(a)    # en SVG la y crece hacia abajo
    marcas.append((f(100 + ux * r0), f(100 + uy * r0), f(100 + ux * r1), f(100 + uy * r1), ancho))

grupos = {}
for x0, y0, x1, y1, w in marcas:
    grupos.setdefault(w, []).append(f"M{x0} {y0}L{x1} {y1}")
trazos = "\n      ".join(
    f'<path stroke-width="{f(w)}" d="{"".join(ds)}"/>' for w, ds in sorted(grupos.items(), reverse=True)
)

numeros = []
for n in range(0, 100, 10):
    a = 2 * math.pi * n / 100
    r = 52
    x, y = 100 - math.sin(a) * r, 100 - math.cos(a) * r
    rot = -n * 3.6
    numeros.append(f'<text x="{f(x)}" y="{f(y)}" transform="rotate({f(rot)} {f(x)} {f(y)})">{n}</text>')
numeros_svg = "\n      ".join(numeros)

dial = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200" class="dial" aria-hidden="true" focusable="false">
  <!-- Dial de Ferrán y Cía. Decorativo: la respuesta real es el grupo de opciones (role="radiogroup").
       Convención: colores LITERALES de los tokens (Inkscape y los rasterizadores los entienden)
       + una clase por material; la hoja de estilos del juego los sustituye por variables CSS.
       El giro lo aplica el componente con CSS sobre #esfera (variable dial-angulo).
       Ojo: un comentario XML no puede contener dos guiones seguidos. -->
  <defs>
    <radialGradient id="dial-laton" cx="38%" cy="32%" r="75%">
      <stop offset="0" stop-color="#FFF3C4" class="dial-luz"/>
      <stop offset=".45" stop-color="#E2BC5E" class="dial-laton"/>
      <stop offset="1" stop-color="#8A6A1E" class="dial-laton-sombra"/>
    </radialGradient>
    <radialGradient id="dial-pomo" cx="40%" cy="35%" r="70%">
      <stop offset="0" stop-color="#FFF3C4" class="dial-luz"/>
      <stop offset=".5" stop-color="#E2BC5E" class="dial-laton"/>
      <stop offset="1" stop-color="#8A6A1E" class="dial-laton-sombra"/>
    </radialGradient>
  </defs>
  <g id="sombra"><circle cx="102" cy="104" r="96" fill="#04100D" fill-opacity=".45" class="dial-sombra"/></g>
  <g id="anillo-fijo">
    <circle cx="100" cy="100" r="95" fill="url(#dial-laton)" stroke="#13281F" stroke-width="1.5" class="dial-trazo"/>
    <circle cx="100" cy="100" r="81" fill="none" stroke="#13281F" stroke-opacity=".55" stroke-width="1" class="dial-trazo"/>
    <path id="indice" d="M94 6.5h12L100 16.5z" fill="#7A1F2B" stroke="#13281F" stroke-width=".75" class="dial-granate dial-trazo"/>
  </g>
  <g id="esfera">
    <circle cx="100" cy="100" r="78" fill="#F1E8CF" stroke="#13281F" stroke-width="1.25" class="dial-esfera dial-trazo"/>
    <g id="marcas" stroke="#13281F" stroke-linecap="butt" fill="none" class="dial-trazo">
      {trazos}
    </g>
    <g id="numeros" fill="#13281F" class="dial-tinta" font-family="Besley, Georgia, serif"
       font-size="11" font-weight="700" text-anchor="middle" dominant-baseline="central">
      {numeros_svg}
    </g>
    <g id="pomo">
      <circle cx="100" cy="100" r="33" fill="url(#dial-pomo)" stroke="#13281F" stroke-width="1.25" class="dial-trazo"/>
      <circle cx="100" cy="100" r="30.5" fill="none" stroke="#13281F" stroke-opacity=".5"
              stroke-width="2.5" stroke-dasharray="1 2.2" class="dial-trazo"/>
      <circle cx="100" cy="100" r="22" fill="url(#dial-pomo)" stroke="#13281F" stroke-opacity=".6" stroke-width="1" class="dial-trazo"/>
    </g>
  </g>
</svg>
'''
with open(os.path.join(SVG, "interfaz", "dial.svg"), "w", encoding="utf-8", newline="\n") as fh:
    fh.write(dial)

# ---------------------------------------------------------------------------
# Iconos «grabado en latón»: rejilla 24, trazo 1,75, terminaciones rectas,
# uniones redondeadas, currentColor; rayado interior de dos líneas para «rellenos».
# ---------------------------------------------------------------------------
CAB = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" '
       'stroke="currentColor" stroke-width="1.75" stroke-linecap="butt" stroke-linejoin="round" '
       'aria-hidden="true" focusable="false">')
ICONOS = {
    # llave patentada (dueño): ojo de la llave con rayado, caña y dos dientes
    "llave-patentada": '<circle cx="7" cy="12" r="4.25"/><path d="M5.25 11h3.5M5.25 13h3.5" stroke-width="1"/>'
                       '<path d="M11.25 12H21.5M17.5 12v3.25M20.5 12v4.5"/>',
    # pase de visita (&): ojo
    "pase-visita": '<path d="M2.5 12c2.6-4.2 5.8-6.25 9.5-6.25s6.9 2.05 9.5 6.25c-2.6 4.2-5.8 6.25-9.5 6.25S5.1 16.2 2.5 12z"/>'
                   '<circle cx="12" cy="12" r="2.75"/>',
    # pase de obra (&mut): llave inglesa
    "pase-obra": '<path d="M14.75 3.75a4.75 4.75 0 0 0-4.5 6.25L3.6 16.65a1.9 1.9 0 0 0 0 2.7l1.05 1.05a1.9 1.9 0 0 0 2.7 0L14 13.75'
                 'a4.75 4.75 0 0 0 6.25-4.5l-2.9 2.9-2.85-.6-.6-2.85z"/>',
    # gancho vacío (movido): barra del casillero y gancho sin llave
    "gancho-vacio": '<path d="M4.5 4.25h15M12 4.25v4.5"/><path d="M12 8.75a3.75 3.75 0 1 1-3.75 3.75"/>'
                    '<path d="M6 19.75h12" stroke-dasharray="2 2"/>',
    # dial
    "dial": '<circle cx="12" cy="12" r="8.75"/><circle cx="12" cy="12" r="3.25"/>'
            '<path d="M12 3.25v2.5M20.75 12h-2.5M12 20.75v-2.5M3.25 12h2.5"/>',
    # manivela de tres radios (Girar la manivela)
    "manivela": '<circle cx="12" cy="12" r="2.5"/><path d="M12 9.5V4.75M14.17 13.25l4.1 2.37M9.83 13.25l-4.1 2.37"/>'
                '<circle cx="12" cy="3.5" r="1.5"/><circle cx="19.35" cy="16.25" r="1.5"/><circle cx="4.65" cy="16.25" r="1.5"/>',
    # luna (modo noche)
    "luna": '<path d="M19.75 14.75A8.25 8.25 0 0 1 9.25 4.25a8.25 8.25 0 1 0 10.5 10.5z"/>',
    # sol (modo día)
    "sol": '<circle cx="12" cy="12" r="4"/><path d="M12 2.75v2.5M12 18.75v2.5M2.75 12h2.5M18.75 12h2.5'
           'M5.46 5.46l1.77 1.77M16.77 16.77l1.77 1.77M5.46 18.54l1.77-1.77M16.77 7.23l1.77-1.77"/>',
}
for nombre, cuerpo in ICONOS.items():
    with open(os.path.join(SVG, "iconos", f"{nombre}.svg"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"{CAB}{cuerpo}</svg>\n")

# Sprite con <symbol> (un solo archivo cacheable; se usa con <svg><use href="iconos.svg#luna"/></svg>)
simbolos = "\n".join(
    f'  <symbol id="{n}" viewBox="0 0 24 24">{c}</symbol>' for n, c in ICONOS.items()
)
with open(os.path.join(SVG, "iconos", "iconos.svg"), "w", encoding="utf-8", newline="\n") as fh:
    fh.write('<svg xmlns="http://www.w3.org/2000/svg" fill="none" stroke="currentColor" stroke-width="1.75" '
             'stroke-linecap="butt" stroke-linejoin="round">\n' + simbolos + "\n</svg>\n")

# ---------------------------------------------------------------------------
# Página de prueba: capa 3D frontal (sin dial) + dial SVG encima, noche y día.
# Centro del dial en el render frontal de 960x1200: (527,2 ; 478,7) px; radio del anillo 126,7 px.
# A 1x (480x600 px CSS): centro (263,6 ; 239,3), radio 63,4 -> caja del SVG de 133,4 px (anillo = 95/100).
# ---------------------------------------------------------------------------
cx, cy, r_anillo = 263.6, 239.3, 63.35
lado = r_anillo * 200 / 95 / 2 * 2  # el anillo ocupa r=95 de un viewBox de 200
izq, arr = cx - lado / 2, cy - lado / 2
iconos_html = "".join(
    f'<li><svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" '
    f'stroke-linecap="butt" stroke-linejoin="round" aria-hidden="true">{c}</svg><span>{n.replace("-", " ")}</span></li>'
    for n, c in ICONOS.items()
)
dial_inline = dial.replace('<svg xmlns="http://www.w3.org/2000/svg" ', '<svg ')


def panel(modo, angulo, titulo):
    ids = dial_inline.replace('id="dial-laton"', f'id="dial-laton-{modo}"').replace("url(#dial-laton)", f"url(#dial-laton-{modo})")
    ids = ids.replace('id="dial-pomo"', f'id="dial-pomo-{modo}"').replace("url(#dial-pomo)", f"url(#dial-pomo-{modo})")
    return f'''
  <section class="tema" data-modo="{modo}" aria-label="{titulo}">
    <h2>{titulo}</h2>
    <div class="puerta">
      <div class="escena">
        <picture>
          <source type="image/avif" srcset="../web/fijas/caja-fuerte_frontal-sin-dial_{modo}_1x.avif 1x, ../web/fijas/caja-fuerte_frontal-sin-dial_{modo}_2x.avif 2x">
          <img src="../web/fijas/caja-fuerte_frontal-sin-dial_{modo}_1x.webp" width="480" height="600" alt="">
        </picture>
        <div class="dial-capa" style="--dial-angulo: {angulo}deg">{ids}</div>
      </div>
      <div class="lateral">
        <fieldset>
          <legend>¿Compila este código?</legend>
          <label><input type="radio" name="r-{modo}"> Sí, imprime «oro»</label>
          <label><input type="radio" name="r-{modo}" checked> No: botin ya entregó la llave</label>
          <label><input type="radio" name="r-{modo}"> No: falta mut</label>
        </fieldset>
        <ul class="iconos">{iconos_html}</ul>
      </div>
    </div>
  </section>'''


html = f'''<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<title>Prueba 2D sobre capa 3D: dial SVG y iconos</title>
<style>
  :root {{ --fuente-titulos: Besley, Georgia, serif; --fuente-texto: Archivo, "Segoe UI", system-ui, sans-serif; }}
  [data-modo="noche"] {{
    --esmalte: #16332C; --esmalte-alto: #1F433A; --texto: #F1E8CF; --texto-tenue: #BCC2AC; --laton: #E2BC5E;
    --sombra-color: 4 16 13; --dial-sombra: rgb(4 16 13 / .55); --dial-luz: #FFE9A8; --dial-laton-sombra: #6E5216;
  }}
  [data-modo="dia"] {{
    --esmalte: #D8E4DC; --esmalte-alto: #EEF4EF; --texto: #13281F; --texto-tenue: #3D584D; --laton: #7A5A10;
    --sombra-color: 19 40 31; --dial-sombra: rgb(19 40 31 / .28); --dial-luz: #FFF6D6; --dial-laton-sombra: #8A6A1E;
  }}
  /* Tokens de MATERIAL (iguales en los dos modos) y TINTE DE LA LUZ de la escena (cambia por modo):
     el dial está dentro del render, así que recibe la misma luz que el latón de la puerta. */
  .dial {{ --dial-laton: #E2BC5E; --dial-esfera: #F1E8CF; --dial-tinta: #13281F; --dial-granate: #7A1F2B; }}
  [data-modo="noche"] .dial {{ --dial-laton: #D9A24A; --dial-esfera: #EFE0BF; --dial-luz: #FFE1A0; --dial-laton-sombra: #6E4A12; }}
  .dial .dial-esfera {{ fill: var(--dial-esfera); }}
  .dial .dial-tinta {{ fill: var(--dial-tinta); }}
  .dial .dial-trazo {{ stroke: var(--dial-tinta); }}
  .dial .dial-granate {{ fill: var(--dial-granate); }}
  .dial .dial-sombra {{ fill: var(--dial-sombra); fill-opacity: 1; }}
  .dial .dial-luz {{ stop-color: var(--dial-luz); }}
  .dial .dial-laton {{ stop-color: var(--dial-laton); }}
  .dial .dial-laton-sombra {{ stop-color: var(--dial-laton-sombra); }}
  .dial #esfera {{ transform-origin: 100px 100px; transform: rotate(var(--dial-angulo, 0deg)); }}
  body {{ margin: 0; display: flex; font-family: var(--fuente-texto); }}
  .tema {{ flex: 1; background: var(--esmalte); color: var(--texto); padding: 24px 32px; }}
  h2 {{ font-family: var(--fuente-titulos); font-weight: 700; font-size: 24px; margin: 0 0 16px; }}
  .puerta {{ display: flex; gap: 24px; align-items: flex-start; }}
  .escena {{ position: relative; width: 480px; height: 600px; flex: none; }}
  .escena img {{ display: block; }}
  .dial-capa {{ position: absolute; left: {f(izq)}px; top: {f(arr)}px; width: {f(lado)}px; height: {f(lado)}px; }}
  .dial-capa svg {{ width: 100%; height: 100%; overflow: visible; }}
  .dial #esfera {{ transition: transform 150ms steps(3, end); }}
  @media (prefers-reduced-motion: reduce) {{ .dial #esfera {{ transition: none; }} }}
  .lateral {{ width: 260px; }}
  fieldset {{ border: 0; padding: 0; margin: 0 0 24px; }}
  legend {{ font-size: 18px; font-weight: 600; margin-bottom: 8px; }}
  label {{ display: block; padding: 10px 12px; margin-bottom: 8px; border-radius: 8px; font-size: 16px;
           border: 2px solid transparent; }}
  label:has(input:checked) {{ background: var(--esmalte-alto); border-color: var(--laton); }}
  input {{ accent-color: var(--laton); }}
  .iconos {{ list-style: none; padding: 0; margin: 0; display: grid; grid-template-columns: 1fr 1fr; gap: 12px 16px; }}
  .iconos li {{ display: flex; align-items: center; gap: 8px; font-size: 14px; color: var(--texto-tenue); }}
  .iconos svg {{ color: var(--texto); flex: none; }}
</style>
</head>
<body>
{panel("noche", -36, "Noche: esmalte de noche")}
{panel("dia", -36, "Día: esmalte de oficina")}
</body>
</html>
'''
with open(os.path.join(SVG, "prueba-2d.html"), "w", encoding="utf-8", newline="\n") as fh:
    fh.write(html)
print("dial.svg, iconos y prueba-2d.html escritos en", SVG)

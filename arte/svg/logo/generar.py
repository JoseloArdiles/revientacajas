"""El logo «Revientacajas» (ART-A01, plan 5.6.2), con las letras de Besley pasadas a trazos.

La letra de los letreros antiguos no iba en línea recta: aquí la palabra hace un arco, y la R y la s, en las
puntas, son más altas que las del centro. Con texto normal no se puede, así que se toma el contorno de cada letra
de la fuente del juego (`app/static/fuentes/besley.woff2`, OFL), se coloca y se comba. Los adornos están dibujados
aquí mismo.

Escribe `app/src/lib/interfaz/logo.ts`, que es lo que dibuja `Logo.svelte` con los colores de los tokens, y dos
archivos para usar el logo fuera del juego: `logo.svg` y `logo-una-tinta.svg`.

Uso, desde la raíz del repositorio y con el entorno de las fuentes (lo crea `herramientas/fuentes/generar.py`; hacen
falta `fonttools` y `brotli`):

    target/fuentes/venv/Scripts/python arte/svg/logo/generar.py
"""

from pathlib import Path

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont

RAIZ = Path(__file__).resolve().parents[3]
FUENTE = RAIZ / "app" / "static" / "fuentes" / "besley.woff2"
SALIDA = RAIZ / "app" / "src" / "lib" / "interfaz" / "logo.ts"

PALABRA = "Revientacajas"
ANCHO, ALTO = 960, 214
MARGEN = 26
"""El peso de la letra: el más grueso que lleva la fuente recortada."""
PESO = 800
"""Aire entre letras, en unidades de la fuente: los filetes de alrededor necesitan sitio."""
AIRE = 34
"""La línea base, en las puntas; lo que sube en el centro, y lo que crecen las letras de las puntas."""
BASE, FLECHA, CRECE = 134, 36, 0.24


def letras():
    """Los contornos de la palabra, colocados: `[(orden, [(x, y), ...]), ...]`, en unidades de la fuente."""
    fuente = TTFont(FUENTE)
    glifos = fuente.getGlyphSet(location={"wght": PESO})
    nombres = fuente.getBestCmap()
    trazos, x = [], 0
    for letra in PALABRA:
        glifo = glifos[nombres[ord(letra)]]
        pluma = DecomposingRecordingPen(glifos)
        glifo.draw(pluma)
        trazos += [(orden, [(px + x, py) for px, py in puntos]) for orden, puntos in pluma.value]
        x += glifo.width + AIRE
    return trazos, fuente["OS/2"].sCapHeight


def normal(trazos):
    """Las curvas de TrueType llevan puntos implícitos: aquí cada una queda con su principio y su final."""
    for orden, puntos in trazos:
        if orden == "qCurveTo":
            for i, control in enumerate(puntos[:-1]):
                ultimo = i == len(puntos) - 2
                sigue = puntos[i + 1]
                fin = sigue if ultimo else ((control[0] + sigue[0]) / 2, (control[1] + sigue[1]) / 2)
                yield "Q", [control, fin]
        else:
            yield {"moveTo": "M", "lineTo": "L", "closePath": "Z", "endPath": "Z"}[orden], list(puntos)


def combar(trazos, mayuscula):
    xs = [x for _, puntos in trazos for x, _ in puntos]
    izquierda, derecha = min(xs), max(xs)
    escala = (ANCHO - 2 * MARGEN) / (derecha - izquierda)

    def punto(x, y):
        u = 2 * (x - izquierda) / (derecha - izquierda) - 1
        base = BASE - FLECHA * (1 - u * u)
        return MARGEN + (x - izquierda) * escala, base - y * escala * (1 + CRECE * u * u)

    return [(orden, [punto(*p) for p in puntos]) for orden, puntos in trazos], escala * mayuscula


def camino(trazos):
    """El atributo `d`, en coordenadas relativas y con un decimal como mucho: ocupa la mitad."""
    texto, ax, ay, empieza = "", 0.0, 0.0, (0.0, 0.0)

    def numero(n):
        n = round(n, 1)
        corto = f"{n:g}".replace("0.", ".", 1) if abs(n) < 1 else f"{n:g}"
        return corto if corto not in ("-0", "") else "0"

    def juntar(numeros):
        salida = ""
        for n in numeros:
            salida += n if not salida or n.startswith("-") else " " + n
        return salida

    for orden, puntos in trazos:
        if orden == "Z":
            texto += "z"
            ax, ay = empieza
            continue
        relativos, fin = [], (ax, ay)
        for px, py in puntos:
            relativos += [numero(px - ax), numero(py - ay)]
        # Se acumula lo escrito, no lo exacto: así los redondeos no se suman.
        fin = (ax + round(puntos[-1][0] - ax, 1), ay + round(puntos[-1][1] - ay, 1))
        if orden == "L" and relativos[1] == "0":
            texto += "h" + relativos[0]
        elif orden == "L" and relativos[0] == "0":
            texto += "v" + relativos[1]
        else:
            texto += orden.lower() + juntar(relativos)
        ax, ay = fin
        if orden == "M":
            empieza = fin
    return texto


# Media filigrana, la de la derecha: la otra es la misma en un espejo. El tallo sale del rombo del centro, bajo el
# arco; lleva una voluta que vuelve hacia arriba, otra que cae, y tres hojas, y se adelgaza hacia la punta.
TALLO = (
    "M500 178C532 152 576 148 608 166C644 186 694 197 762 191C824 186 878 178 934 188"
    "M608 166C594 141 562 133 547 148C536 160 548 174 559 166C565 161 561 154 555 156"
    "M672 187C686 206 716 210 726 196C732 185 720 177 713 184C709 189 714 193 718 190"
)
HOJAS = (
    "M608 166C624 151 646 148 664 156C651 169 629 174 608 166Z"
    "M836 185C848 197 868 202 888 198C876 186 857 180 836 185Z"
    "M516 168C521 157 528 150 538 147C538 157 531 166 516 168Z"
)
ROMBO = "M480 162L495 180L480 198L465 180ZM475 151A5 5 0 0 1 485 151A5 5 0 0 1 475 151Z"

letra, mayuscula = combar(list(normal(letras()[0])), letras()[1])
D = camino(letra)

SALIDA.write_text(
    f"""// Generado por arte/svg/logo/generar.py: no se edita a mano.
// Las letras son de Besley (OFL-1.1), pasadas a trazos y combadas.

export const ANCHO = {ANCHO};
export const ALTO = {ALTO};
export const LETRAS =
\t'{D}';
/** Media filigrana, la de la derecha: el tallo, que es una línea, y las hojas. */
export const TALLO =
\t'{TALLO}';
export const HOJAS =
\t'{HOJAS}';
export const ROMBO = '{ROMBO}';
""",
    encoding="utf8",
    newline="\n",
)

CABECERA = f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {ANCHO} {ALTO}">\n'
ADORNO = f'<path id="m" d="{TALLO}" fill="none" stroke="{{0}}" stroke-width="3"/><path id="h" d="{HOJAS}" fill="{{0}}"/>'
ESPEJO = f'<g transform="matrix(-1 0 0 1 {ANCHO} 0)"><use xlink:href="#m"/><use xlink:href="#h"/></g>'
(Path(__file__).parent / "logo-una-tinta.svg").write_text(
    CABECERA
    + "<!-- Generado por generar.py: no se edita a mano. Toma el color del texto. -->\n<title>Revientacajas</title>\n"
    + f'<path fill="currentColor" d="{D}{ROMBO}"/>'
    + ADORNO.format("currentColor")
    + ESPEJO
    + "\n</svg>\n",
    encoding="utf8",
    newline="\n",
)
(Path(__file__).parent / "logo.svg").write_text(
    CABECERA
    + "<!-- Generado por generar.py: no se edita a mano. Colores de los tokens. -->\n<title>Revientacajas</title>\n"
    + '<defs><linearGradient id="oro" gradientUnits="userSpaceOnUse" x2="0" y1="8" y2="150">'
    + '<stop offset="0" stop-color="#F1D691"/><stop offset=".5" stop-color="#E2BC5E"/>'
    + '<stop offset=".5" stop-color="#C99F45"/><stop offset="1" stop-color="#E2BC5E"/></linearGradient>'
    + f'<path id="l" d="{D}" stroke-linejoin="round"/></defs>\n'
    + "".join(f'<use xlink:href="#l" x="{n}" y="{n}" fill="#0B1A17" stroke="#0B1A17" stroke-width="11"/>' for n in (7, 4, 0))
    + '<use xlink:href="#l" fill="none" stroke="#C9A23F" stroke-width="6.5"/>'
    + '<use xlink:href="#l" fill="none" stroke="#0B1A17" stroke-width="3"/><use xlink:href="#l" fill="url(#oro)"/>\n'
    + f'<path d="{ROMBO}" fill="#C9A23F"/>'
    + ADORNO.format("#C9A23F")
    + ESPEJO
    + "\n</svg>\n",
    encoding="utf8",
    newline="\n",
)
print(f"letras: {len(D)} bytes; mayúscula: {mayuscula:.0f} de {ALTO}")

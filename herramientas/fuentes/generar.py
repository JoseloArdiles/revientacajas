"""Genera las fuentes de la web (`app/static/fuentes/`) desde los TTF oficiales (spike S11).

Plan maestro 5.4 y 6.12.1: Archivo, Besley y Recursive, autoalojadas en `woff2` con subconjunto
latino. Archivo y Besley se cargan al abrir (90 KB entre las dos como mucho); Recursive, al mostrar
el primer código (40 KB como mucho). El presupuesto lo comprueba `cargo xtask fuentes`.

Qué hace, paso a paso:

1. Descarga los TTF variables y sus `OFL.txt` del repositorio oficial `google/fonts`, en un commit
   fijo, a `target/fuentes/origen/`, y comprueba su SHA-256. Si ya están y coinciden, no descarga.
2. Fija o recorta los ejes variables (`fontTools.varLib.instancer`) a lo que usa el juego.
3. Recorta los caracteres y las características OpenType (`fontTools.subset`).
4. En Recursive, el cero con barra pasa a ser el cero de serie (ver `CERO`).
5. Escribe los `woff2` y las licencias en `app/static/fuentes/`.

La salida es idéntica byte a byte en cada ejecución (no se toca la fecha de la tabla `head`), así
que regenerar sin cambiar nada no deja diferencias en git.

Uso (desde la raíz del repositorio; crea un entorno virtual en `target/fuentes/venv/` con las
versiones exactas de `requisitos.txt`):

    python herramientas/fuentes/generar.py              # genera y escribe
    python herramientas/fuentes/generar.py --comprobar  # falla si lo versionado no es lo generado
"""

from __future__ import annotations

import hashlib
import io
import os
import subprocess
import sys
import urllib.request
import venv
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
CACHE = RAIZ / "target" / "fuentes"
ORIGEN = CACHE / "origen"
SALIDA = RAIZ / "app" / "static" / "fuentes"
REQUISITOS = Path(__file__).with_name("requisitos.txt")

# Commit de google/fonts del que salen los TTF (main del 18-12-2026). Cambiarlo es actualizar las
# fuentes: hay que poner también los SHA-256 nuevos y volver a pasar las capturas (S11).
COMMIT = "ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9"
URL = f"https://raw.githubusercontent.com/google/fonts/{COMMIT}/ofl"

# (ruta en google/fonts, nombre local, SHA-256)
DESCARGAS = [
    ("archivo/Archivo%5Bwdth,wght%5D.ttf", "Archivo[wdth,wght].ttf",
     "0e094a7d3c7c4c25cf1310c4b30014f1dae9332220b1c2c88f4fa996f0b05053"),
    ("archivo/OFL.txt", "archivo-OFL.txt",
     "108b4e57c9c796d3d38d0428ca7ee39de47ad93187302718d9b2d8864b9b716b"),
    ("besley/Besley%5Bwght%5D.ttf", "Besley[wght].ttf",
     "71f352d8859c787631a0978161d48497a72caa69dcae6996d6712a564df86c1e"),
    ("besley/OFL.txt", "besley-OFL.txt",
     "e8d81ba3b06080b764626d4385f319344e102ddf2c08bb4209412ac22d695f69"),
    ("recursive/Recursive%5BCASL,CRSV,MONO,slnt,wght%5D.ttf",
     "Recursive[CASL,CRSV,MONO,slnt,wght].ttf",
     "653221ca467f4732fe6856ac493f6c409e9f56a7674abe36b2364acc89796f7c"),
    ("recursive/OFL.txt", "recursive-OFL.txt",
     "f9f539cf7549bd417159dbdb9c400943a5b60a7366c2c6fbde9f095173d82479"),
]

# Caracteres de la interfaz (Archivo y Besley): ASCII, Latin-1 entero (tildes, ñ, ü, ¿, ¡, «, », º,
# ª, °, ·...), ı, Œ y œ, los acentos sueltos, los espacios finos, guiones (‐, ‑, –, —), comillas
# (‘ ’ ‚ “ ” „ ‹ ›), cruz, viñeta, puntos suspensivos, por mil, euro, marca registrada, flechas y
# el signo menos. Es el subconjunto «latin» de Google Fonts sin lo que el español no usa.
TEXTO = (
    "U+0020-007E,U+00A0-00FF,U+0131,U+0152-0153,U+02C6,U+02DA,U+02DC,U+2007,U+2009-200A,"
    "U+2010-2011,U+2013-2014,U+2018-201A,U+201C-201E,U+2020-2022,U+2026,U+202F,U+2030,"
    "U+2039-203A,U+20AC,U+2122,U+2190-2193,U+2212"
)

# Caracteres del código (Recursive): ASCII y lo que lleva el español en comentarios, cadenas y
# nombres (á é í ó ú ü ñ en las dos cajas, ¿ ¡ « » º ª ° ·), guiones, comillas, puntos suspensivos y
# euro. Lo que no esté aquí no sale en blanco: el navegador lo toma, letra a letra, de la siguiente
# fuente de `--fuente-codigo`. Con todo Latin-1, Recursive no cabría en sus 40 KB (ver el informe).
CODIGO = (
    "U+0020-007E,U+00A0,U+00A1,U+00AA,U+00AB,U+00B0,U+00B7,U+00BA,U+00BB,U+00BF,U+00C1,U+00C9,"
    "U+00CD,U+00D1,U+00D3,U+00DA,U+00DC,U+00E1,U+00E9,U+00ED,U+00F1,U+00F3,U+00FA,U+00FC,"
    "U+2013-2014,U+2018-2019,U+201C-201D,U+2026,U+20AC"
)

# Características OpenType que se conservan. Las de composición (ccmp, locl, mark, mkmk, rvrn)
# en las tres. En Archivo y Besley, además, el interletraje, las ligaduras normales del texto
# (`liga`: fi, fl), las contextuales de Besley (`calt`), las cifras tabulares del HUD y las
# mayúsculas (`case`). En Recursive no se guardan `dlig` ni `liga` (las ligaduras de código están
# prohibidas, plan 5.4.2) ni `kern`: con `MONO 1` sus 8320 parejas valen 0 en todos los pesos y en
# los dos extremos de `CASL` (comprobado), y quitarlas ahorra 1,2 KB.
COMPOSICION = ["ccmp", "locl", "mark", "mkmk", "rvrn"]
CARACTERISTICAS_TEXTO = COMPOSICION + ["kern", "liga", "calt", "case", "lnum", "pnum", "tnum"]
CARACTERISTICAS_CODIGO = COMPOSICION

# El cero de Recursive: la característica `zero` cambia `zero` por `zero.slash` (cero con barra;
# `ss10` daría `zero.dotted`, con punto). En vez de activarla desde el CSS (lo deshace cualquier
# `font-variant-numeric` o `font-feature-settings` de un elemento hijo, como las cifras tabulares
# de `.cr-numero`), el cero con barra pasa a ser el glifo del carácter `0`.
CERO = "zero.slash"

# Las fuentes que se generan: nombre del woff2, TTF de origen, ejes (un número fija el eje; una
# pareja lo recorta), caracteres y características.
FUENTES = [
    {
        # Interfaz y lectura. Peso de 400 (cuerpo) a 700 (negrita); anchura de 75 (HUD) a 100.
        "salida": "archivo.woff2",
        "origen": "Archivo[wdth,wght].ttf",
        "ejes": {"wght": (400, 700), "wdth": (75, 100)},
        "caracteres": TEXTO,
        "caracteristicas": CARACTERISTICAS_TEXTO,
    },
    {
        # Títulos y placas: de 400 a 800 (`t-placa`).
        "salida": "besley.woff2",
        "origen": "Besley[wght].ttf",
        "ejes": {"wght": (400, 800)},
        "caracteres": TEXTO,
        "caracteristicas": CARACTERISTICAS_TEXTO,
    },
    {
        # Código: monoespaciada (`MONO 1`), sin cursiva de verdad (`CRSV 0`, `slnt 0`: las cadenas
        # salen en oblicua sintética), peso de 420 (`t-codigo`) a 600 (palabras clave) e informal
        # de 0 (código) a 1 (comentarios, «a lápiz»). Canon d.13.
        "salida": "recursive-codigo.woff2",
        "origen": "Recursive[CASL,CRSV,MONO,slnt,wght].ttf",
        "ejes": {"MONO": 1, "CRSV": 0, "slnt": 0, "wght": (420, 600), "CASL": (0, 1)},
        "caracteres": CODIGO,
        "caracteristicas": CARACTERISTICAS_CODIGO,
        "cero": CERO,
    },
]

LICENCIAS = {
    "archivo-OFL.txt": "OFL-archivo.txt",
    "besley-OFL.txt": "OFL-besley.txt",
    "recursive-OFL.txt": "OFL-recursive.txt",
}


def asegurar_entorno() -> None:
    """Vuelve a lanzar el guion dentro de `target/fuentes/venv/` con fontTools y brotli."""
    entorno = CACHE / "venv"
    python = entorno / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    if Path(sys.executable).resolve() == python.resolve():
        return
    if not python.exists():
        print(f"Creando el entorno virtual en {entorno.relative_to(RAIZ)}...")
        venv.create(entorno, with_pip=True)
    subprocess.run(
        [str(python), "-m", "pip", "install", "-q", "--disable-pip-version-check", "-r",
         str(REQUISITOS)],
        check=True,
    )
    sys.exit(subprocess.run([str(python), "-I", __file__, *sys.argv[1:]]).returncode)


def sha256(datos: bytes) -> str:
    return hashlib.sha256(datos).hexdigest()


def descargar() -> None:
    ORIGEN.mkdir(parents=True, exist_ok=True)
    for ruta, nombre, esperado in DESCARGAS:
        destino = ORIGEN / nombre
        if destino.exists() and sha256(destino.read_bytes()) == esperado:
            continue
        print(f"Descargando {nombre} de google/fonts@{COMMIT[:7]}...")
        with urllib.request.urlopen(f"{URL}/{ruta}", timeout=120) as respuesta:
            datos = respuesta.read()
        if sha256(datos) != esperado:
            raise SystemExit(f"error: el SHA-256 de {nombre} no coincide: {sha256(datos)}")
        destino.write_bytes(datos)


def codigos(rangos: str) -> set[int]:
    resultado: set[int] = set()
    for rango in rangos.split(","):
        inicio, _, fin = rango.removeprefix("U+").partition("-")
        resultado.update(range(int(inicio, 16), int(fin or inicio, 16) + 1))
    return resultado


def generar(fuente: dict) -> bytes:
    from fontTools.subset import Options, Subsetter
    from fontTools.ttLib import TTFont
    from fontTools.varLib import instancer

    # `recalcTimestamp=False`: sin la fecha de hoy en `head`, la salida es siempre la misma.
    ttf = TTFont(ORIGEN / fuente["origen"], recalcTimestamp=False)
    ttf = instancer.instantiateVariableFont(ttf, fuente["ejes"], updateFontNames=False)
    # Releer lo instanciado: el recorte de glifos no se lleva bien con tablas a medio cargar.
    intermedio = io.BytesIO()
    ttf.save(intermedio)
    intermedio.seek(0)
    ttf = TTFont(intermedio, recalcTimestamp=False)

    if "cero" in fuente:
        glifo = fuente["cero"]
        if glifo not in ttf.getGlyphOrder():
            raise SystemExit(f"error: {fuente['origen']} no tiene el glifo {glifo}")
        for tabla in ttf["cmap"].tables:
            if tabla.isUnicode() and 0x30 in tabla.cmap:
                tabla.cmap[0x30] = glifo

    opciones = Options()
    opciones.flavor = "woff2"
    opciones.layout_features = fuente["caracteristicas"]
    opciones.hinting = False  # las pantallas de hoy no lo usan y pesa
    opciones.desubroutinize = True
    opciones.notdef_outline = True
    # Nombres: solo los básicos, con el aviso de copyright (0). La licencia completa va al lado, en
    # `OFL-*.txt`, como permite la OFL. Los nombres que usan los ejes se guardan solos.
    opciones.name_IDs = [0, 1, 2, 3, 4, 5, 6]
    opciones.name_languages = [0x0409]
    recorte = Subsetter(opciones)
    recorte.populate(unicodes=codigos(fuente["caracteres"]))
    recorte.subset(ttf)

    salida = io.BytesIO()
    ttf.flavor = "woff2"
    ttf.save(salida)
    return salida.getvalue()


def main() -> int:
    asegurar_entorno()
    comprobar = "--comprobar" in sys.argv[1:]
    descargar()
    distintos = []
    print("| Archivo | Ejes | Peso |")
    print("|---|---|---|")
    for fuente in FUENTES:
        datos = generar(fuente)
        destino = SALIDA / fuente["salida"]
        ejes = ", ".join(
            f"{eje} {v[0]}-{v[1]}" if isinstance(v, tuple) else f"{eje} {v}"
            for eje, v in fuente["ejes"].items()
        )
        peso = f"{len(datos)} bytes ({len(datos) / 1024:.1f} KB)"
        print(f"| `{fuente['salida']}` | {ejes} | {peso} |")
        if comprobar:
            if not destino.exists() or destino.read_bytes() != datos:
                distintos.append(fuente["salida"])
        else:
            SALIDA.mkdir(parents=True, exist_ok=True)
            destino.write_bytes(datos)
    for origen, destino in LICENCIAS.items():
        datos = (ORIGEN / origen).read_bytes()
        if comprobar:
            if not (SALIDA / destino).exists() or (SALIDA / destino).read_bytes() != datos:
                distintos.append(destino)
        else:
            (SALIDA / destino).write_bytes(datos)
    if distintos:
        print(f"error: no coinciden con lo generado: {', '.join(distintos)}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

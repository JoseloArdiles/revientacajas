# -*- coding: utf-8 -*-
"""
La fuente Besley para el arte: la misma de la web (`app/static/fuentes/besley.woff2`, OFL-1.1), sin bajar nada.

  - `abrir()` la devuelve abierta con fontTools. La usa `arte/svg/logo/generar.py` para sacar los contornos.
  - Al ejecutarlo, escribe `arte/fuentes/Besley-Bold.ttf`, que es la que usa Blender en la placa y en los números
    del dial de la caja fuerte. Blender abre la de la web tal cual [medido con 5.2.3], pero es una fuente variable
    y siempre la pone con su peso normal: el dial de la interfaz va en negrita (700). Por eso se fija aquí el peso.

Un WOFF2 va comprimido con Brotli. Si no está el módulo `brotli`, se descomprime con Node, que ya hace falta para
la aplicación.

Uso, desde la raíz del repositorio y con un Python que tenga `fonttools`:

    py -3.12 arte/scripts/besley.py
"""
import os
import shutil
import subprocess
import sys
import types

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio

RAIZ_REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DE_LA_WEB = os.path.join(RAIZ_REPO, "app", "static", "fuentes")
FUENTE = os.path.join(DE_LA_WEB, "besley.woff2")
SALIDA = os.path.join(RAIZ_REPO, "arte", "fuentes")
"""El de los números del dial en SVG (`generar_svg.py`)."""
PESO = 700


def _con_node(datos):
    descomprimir = (
        "const trozos=[];process.stdin.on('data',t=>trozos.push(t)).on('end',()=>"
        "process.stdout.write(require('zlib').brotliDecompressSync(Buffer.concat(trozos))))"
    )
    return subprocess.run(["node", "-e", descomprimir], input=datos, stdout=subprocess.PIPE, check=True).stdout


try:
    import brotli  # noqa: F401
except ImportError:
    # fontTools busca un módulo con este nombre, y para leer solo le pide esta función.
    sys.modules["brotli"] = types.ModuleType("brotli")
    sys.modules["brotli"].decompress = _con_node

from fontTools.ttLib import TTFont  # noqa: E402


def abrir():
    # Sin apuntar la fecha de hoy: con la misma fuente sale siempre el mismo archivo.
    return TTFont(FUENTE, recalcTimestamp=False)


def main():
    from fontTools.varLib import instancer

    fuente = instancer.instantiateVariableFont(abrir(), {"wght": PESO})
    fuente.flavor = None  # de WOFF2 a TTF
    for numero, nombre in {2: "Bold", 4: "Besley Bold", 6: "Besley-Bold"}.items():
        fuente["name"].setName(nombre, numero, 3, 1, 0x409)
    os.makedirs(SALIDA, exist_ok=True)
    ruta = os.path.join(SALIDA, "Besley-Bold.ttf")
    fuente.save(ruta)
    shutil.copyfile(os.path.join(DE_LA_WEB, "OFL-besley.txt"), os.path.join(SALIDA, "OFL-besley.txt"))
    print(f"{os.path.relpath(ruta, RAIZ_REPO)}: {os.path.getsize(ruta)} bytes, peso {PESO}")


if __name__ == "__main__":
    main()

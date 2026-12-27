"""Los iconos de la aplicación de escritorio (ART-A02, plan 5.6.2), a partir de los dos dibujos de esta carpeta.

`icono.svg` es el de siempre. Hasta 32 px se usa `icono-pequeno.svg`, el mismo dial con menos cosas: a ese tamaño,
las marcas y el filete solo ensucian. Escribe en `escritorio/icons/` los que nombra `tauri.conf.json` y dos que
Tauri pide en otros sistemas: `icon.png` y `icon.icns`, para el Mac.

Usa Inkscape, porque Pillow no dibuja SVG. Uso, desde la raíz del repositorio y con un Python que tenga Pillow:

    python arte/svg/icono/generar.py
"""

import os
import shutil
import struct
import subprocess
import tempfile
from io import BytesIO
from pathlib import Path

from PIL import Image

AQUI = Path(__file__).resolve().parent
SALIDA = AQUI.parents[2] / "escritorio" / "icons"
INKSCAPE = os.environ.get("INKSCAPE") or shutil.which("inkscape") or r"C:\Program Files\Inkscape\bin\inkscape.com"

"""Hasta este tamaño, el dibujo sencillo."""
PEQUENO = 32
"""Los del `.ico`. El de 32 va el primero porque Tauri coge ese para la ventana; 20 y 40 son los de Windows al 125 %."""
DEL_ICO = [32, 16, 20, 24, 40, 48, 64, 256]


def dibujar(carpeta, lado):
    dibujo = AQUI / ("icono-pequeno.svg" if lado <= PEQUENO else "icono.svg")
    png = Path(carpeta) / f"{lado}.png"
    subprocess.run([INKSCAPE, dibujo, "-w", str(lado), "-h", str(lado), "-o", png], check=True, capture_output=True)
    with Image.open(png) as imagen:
        return imagen.convert("RGBA")


def en_png(imagen):
    datos = BytesIO()
    imagen.save(datos, "PNG", optimize=True)
    return datos.getvalue()


def en_dib(imagen):
    """Un mapa de bits de los de dentro de un `.ico`: del revés, en BGRA y con su máscara, que aquí no tapa nada."""
    ancho, alto = imagen.size
    r, g, b, a = imagen.split()
    pixeles = Image.merge("RGBA", (b, g, r, a)).transpose(Image.Transpose.FLIP_TOP_BOTTOM).tobytes()
    mascara = bytes((ancho + 31) // 32 * 4 * alto)
    # El alto cuenta doble: el del dibujo y el de la máscara.
    cabecera = struct.pack("<IiiHHIIiiII", 40, ancho, alto * 2, 1, 32, 0, len(pixeles) + len(mascara), 0, 0, 0, 0)
    return cabecera + pixeles + mascara


def en_ico(imagenes):
    """Pillow ordena los tamaños de menor a mayor, y aquí el orden importa. Solo el de 256 va en PNG, como pide
    Windows."""
    lista, cuerpo = b"", b""
    empieza = 6 + 16 * len(imagenes)
    for imagen in imagenes:
        lado = imagen.width
        datos = en_png(imagen) if lado == 256 else en_dib(imagen)
        # Un cero quiere decir 256.
        lista += struct.pack("<BBBBHHII", lado % 256, lado % 256, 0, 0, 1, 32, len(datos), empieza + len(cuerpo))
        cuerpo += datos
    return struct.pack("<HHH", 0, 1, len(imagenes)) + lista + cuerpo


def main():
    with tempfile.TemporaryDirectory() as carpeta:
        dibujos = {lado: dibujar(carpeta, lado) for lado in {*DEL_ICO, 32, 128, 256, 512, 1024}}
    for nombre, lado in [("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256), ("icon.png", 512)]:
        (SALIDA / nombre).write_bytes(en_png(dibujos[lado]))
    (SALIDA / "icon.ico").write_bytes(en_ico([dibujos[lado] for lado in DEL_ICO]))
    dibujos[1024].save(SALIDA / "icon.icns", append_images=[dibujos[lado] for lado in (32, 64, 128, 256, 512)])
    for archivo in sorted(SALIDA.iterdir()):
        print(f"{archivo.name}: {archivo.stat().st_size} bytes")


if __name__ == "__main__":
    main()

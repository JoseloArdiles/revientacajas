# -*- coding: utf-8 -*-
"""
La imagen que sale al compartir el enlace del juego (ART-A03): 1200 × 630 px, de noche, con la caja fuerte a la
derecha y el logo apilado a la izquierda. Escribe `app/static/imagen-para-redes.jpg`, la que nombra `app.html`.

El fondo es un maestro de la receta `caja-fuerte` (`cargo xtask arte render`). Va en JPEG porque las redes no leen
AVIF, y sin letra pequeña: en el móvil se ve a un tercio de su tamaño.

Requisitos: Pillow e Inkscape. Uso, desde la raíz del repositorio y después de renderizar:

  python arte/scripts/imagen_redes.py
"""
import os
import shutil
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from herrumbre import ARTE, RAIZ_REPO  # noqa: E402
from herrumbre.tokens import Tokens  # noqa: E402

FONDO = os.path.join(ARTE, ".maestros", "caja-fuerte", "comun_caja-fuerte-redes_noche_2x.png")
LOGO = os.path.join(ARTE, "svg", "logo", "logo-apilado.svg")
FUENTE = os.path.join(ARTE, "fuentes", "Besley-Bold.ttf")
SALIDA = os.path.join(RAIZ_REPO, "app", "static", "imagen-para-redes.jpg")
INKSCAPE = os.environ.get("INKSCAPE") or shutil.which("inkscape") or r"C:\Program Files\Inkscape\bin\inkscape.com"

TAMANO = (1200, 630)
TOPE_KB = 120
# El logo y, debajo, lo que es el juego. El centro cae en medio de lo que deja libre la caja.
CENTRO, ANCHO_LOGO, ARRIBA = 292, 480, 88
LINEAS = ("Aprende Rust desde cero", "abriendo cajas fuertes")
CUERPO, INTERLINEA, SEPARACION = 34, 46, 44


def dibujar_logo(ancho):
    with tempfile.TemporaryDirectory() as carpeta:
        png = os.path.join(carpeta, "logo.png")
        subprocess.run([INKSCAPE, LOGO, "-w", str(ancho), "-o", png], check=True, capture_output=True)
        with Image.open(png) as imagen:
            return imagen.convert("RGBA")


def main():
    if not os.path.exists(FONDO):
        raise SystemExit(f"falta {FONDO}: ejecuta antes `cargo xtask arte render caja-fuerte`")
    imagen = Image.open(FONDO).convert("RGB").resize(TAMANO, Image.LANCZOS).convert("RGBA")
    logo = dibujar_logo(ANCHO_LOGO)
    imagen.alpha_composite(logo, (CENTRO - logo.width // 2, ARRIBA))
    lapiz = ImageDraw.Draw(imagen)
    letra = ImageFont.truetype(FUENTE, CUERPO)
    marfil = Tokens.leer().color("texto", "noche")
    for i, linea in enumerate(LINEAS):
        y = ARRIBA + logo.height + SEPARACION + i * INTERLINEA
        lapiz.text((CENTRO, y), linea, font=letra, fill=marfil, anchor="mm")
    # La más fina que quepa.
    for calidad in range(92, 60, -2):
        imagen.convert("RGB").save(SALIDA, "JPEG", quality=calidad, optimize=True, progressive=True, subsampling=0)
        kb = os.path.getsize(SALIDA) / 1024
        if kb <= TOPE_KB:
            break
    print(f"{os.path.relpath(SALIDA, RAIZ_REPO)}: {kb:.1f} KB, calidad {calidad}")
    if kb > TOPE_KB:
        raise SystemExit(f"pesa más de {TOPE_KB} KB")


if __name__ == "__main__":
    main()

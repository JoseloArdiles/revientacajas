# -*- coding: utf-8 -*-
"""
Rehace la caja fuerte de punta a punta, en orden. Es para cuando cambia su modelo; si no, los pasos 3 y 4 los
hacen `cargo xtask arte render` y `convertir`, que se saltan lo que no ha cambiado (5.10.9):

  1. construir_biblioteca.py   (Blender)  arte/blender/biblioteca/herrumbre.blend
  2. construir_caja_fuerte.py  (Blender)  arte/blender/cajas/caja_fuerte.blend
  3. render_lote.py            (Blender)  arte/.maestros/caja-fuerte/ (PNG de 16 bits, anclajes)
  4. convertir.py              (Python)   app/static/arte/caja-fuerte/ (AVIF, WebP, manifiesto)
  5. imagen_redes.py           (Python)   app/static/imagen-para-redes.jpg, con el logo (usa Inkscape)
  6. generar_svg.py            (Python)   arte/svg/generados/dial.svg y app/src/lib/caja/dial.svg

La letra de la placa y del dial, `arte/fuentes/Besley-Bold.ttf`, ya está en el repositorio: la saca besley.py.

Uso (desde cualquier carpeta, con el Python del sistema y Pillow 13):
  python arte/scripts/rehacer.py [--blender RUTA] [--desde 3]

Un Blender cada vez: dos procesos a la vez en la misma tarjeta no aceleran EEVEE (5.10.9).
"""
import argparse
import os
import subprocess
import sys
import time

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(os.path.dirname(AQUI))
RECETA = os.path.join(RAIZ, "arte", "recetas", "caja-fuerte.toml")
BLENDER = r"C:\Program Files\Blender Foundation\Blender 5.2\blender.exe"


def blender(exe, guion, *extra):
    orden = [exe, "-b", "--factory-startup", "--python-exit-code", "1", "--python", os.path.join(AQUI, guion)]
    if extra:
        orden += ["--", *extra]
    return orden


def main():
    ap = argparse.ArgumentParser(prog="rehacer.py")
    ap.add_argument("--blender", default=os.environ.get("BLENDER", BLENDER))
    ap.add_argument("--desde", type=int, default=1, help="empezar por el paso N (1 a 6)")
    args = ap.parse_args()
    pasos = [
        blender(args.blender, "construir_biblioteca.py"),
        blender(args.blender, "construir_caja_fuerte.py"),
        blender(args.blender, "render_lote.py", "--receta", RECETA),
        [sys.executable, os.path.join(AQUI, "convertir.py"), RECETA],
        [sys.executable, os.path.join(AQUI, "imagen_redes.py")],
        [sys.executable, os.path.join(AQUI, "generar_svg.py")],
    ]
    for n, orden in enumerate(pasos, start=1):
        if n < args.desde:
            continue
        t = time.perf_counter()
        guion = next(os.path.basename(p) for p in orden if p.endswith(".py"))
        print(f"== Paso {n}: {guion}", flush=True)
        r = subprocess.run(orden, cwd=RAIZ)
        if r.returncode != 0:
            sys.exit(f"El paso {n} ha fallado (código {r.returncode})")
        print(f"== Paso {n} terminado en {time.perf_counter() - t:.1f} s", flush=True)


if __name__ == "__main__":
    main()

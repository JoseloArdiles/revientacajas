# -*- coding: utf-8 -*-
"""
Convierte los maestros de Blender (PNG de 16 bits) a los formatos de la web y mide pesos.

Requisitos: Python 3.12+ con Pillow compilado con AVIF (probado con 13.0.0) y ffmpeg en el PATH
(libvpx-vp9, libsvtav1, libx264). En este equipo: Pillow 13.0.0 y ffmpeg 9.0.2.

Uso:
  python convertir_y_medir.py <carpeta arte/>          (por defecto, la carpeta padre de este script)

Antes, para medir la apertura, renderiza la secuencia (los PNG de 16 bits pesan ~87 MB y se
borraron tras medir):
  blender -b --factory-startup --python-exit-code 1 --python caja_fuerte_puerta.py -- --modo noche \
      --camara frontal --transparente --ancho 960 --alto 1200 --muestras 48 --apertura 24 \
      --salida ../apertura-prueba/png16

Salida:
  arte/web/...                      archivos listos para la web (1x y 2x)
  arte/web/medidas.json             pesos en bytes de cada variante
  y una tabla Markdown por la salida estándar.
"""
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time

from PIL import Image

RAIZ = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REND = os.path.join(RAIZ, "renders")
SEC = os.path.join(RAIZ, "apertura-prueba", "png16")
WEB = os.path.join(RAIZ, "web")
os.makedirs(WEB, exist_ok=True)

# Calidades elegidas tras comparar a tamaño real (ver §3.12 de arte-y-audio-produccion.md):
AVIF_Q = 62      # Pillow: 0-100 (más alto = mejor). 62 ~ sin artefactos visibles en esmalte liso
AVIF_Q_SEQ = 55  # en secuencias se nota menos
WEBP_Q = 82
ESMALTE_NOCHE = (22, 51, 44)    # #16332C, para las variantes sin alfa (vídeo AV1/H.264)

medidas = {}


def peso(ruta):
    return os.path.getsize(ruta)


def guardar(im, ruta, fmt, **kw):
    os.makedirs(os.path.dirname(ruta), exist_ok=True)
    t = time.perf_counter()
    im.save(ruta, fmt, **kw)
    return peso(ruta), round(time.perf_counter() - t, 2)


def variantes(im, base, alfa):
    """Guarda AVIF, WebP y PNG de una imagen y devuelve sus pesos."""
    r = {}
    r["avif"] = guardar(im, base + ".avif", "AVIF", quality=AVIF_Q, speed=4)[0]
    r["webp"] = guardar(im, base + ".webp", "WEBP", quality=WEBP_Q, method=6, alpha_quality=90 if alfa else 100)[0]
    r["png"] = guardar(im, base + ".png", "PNG", optimize=True)[0]
    return r


# 1) Imágenes fijas -------------------------------------------------------------
for nombre in sorted(os.listdir(REND)):
    if not nombre.endswith(".png"):
        continue
    ruta = os.path.join(REND, nombre)
    im = Image.open(ruta)
    alfa = im.mode == "RGBA"
    im = im.convert("RGBA" if alfa else "RGB")
    raiz = nombre[:-4]
    # el nombre lleva el tamaño 2x; se generan 2x y 1x
    w, h = im.size
    for escala, sufijo in ((1.0, "2x"), (0.5, "1x")):
        im_e = im if escala == 1.0 else im.resize((int(w * escala), int(h * escala)), Image.LANCZOS)
        base = os.path.join(WEB, "fijas", raiz.rsplit("_", 1)[0] + f"_{sufijo}")
        medidas[f"{raiz}@{sufijo}"] = {"tam": f"{im_e.size[0]}x{im_e.size[1]}", **variantes(im_e, base, alfa)}

# 2) Secuencia de la apertura -------------------------------------------------------
if os.path.isdir(SEC):
    marcos = [os.path.join(SEC, f) for f in sorted(os.listdir(SEC)) if f.endswith(".png")]
    fot = [Image.open(m).convert("RGBA") for m in marcos]
    n = len(fot)
    W, H = fot[0].size
    seq = {}
    for sufijo, esc in (("2x", 1.0), ("1x", 0.5)):
        fr = fot if esc == 1.0 else [f.resize((int(W * esc), int(H * esc)), Image.LANCZOS) for f in fot]
        w, h = fr[0].size
        carpeta = os.path.join(WEB, "apertura", sufijo)
        os.makedirs(carpeta, exist_ok=True)
        tot_avif = tot_webp = 0
        for i, f in enumerate(fr):
            tot_avif += guardar(f, os.path.join(carpeta, f"caja-fuerte_apertura_noche_{i + 1:02d}.avif"), "AVIF", quality=AVIF_Q_SEQ, speed=6)[0]
            tot_webp += guardar(f, os.path.join(carpeta, f"caja-fuerte_apertura_noche_{i + 1:02d}.webp"), "WEBP", quality=WEBP_Q, method=4, alpha_quality=85)[0]
        seq[f"imagen por fotograma AVIF {sufijo}"] = {"tam": f"{w}x{h} x {n}", "bytes": tot_avif}
        seq[f"imagen por fotograma WebP {sufijo}"] = {"tam": f"{w}x{h} x {n}", "bytes": tot_webp}
        # Hoja de sprites 6 x 4
        cols = 6
        filas = math.ceil(n / cols)
        hoja = Image.new("RGBA", (w * cols, h * filas), (0, 0, 0, 0))
        for i, f in enumerate(fr):
            hoja.paste(f, ((i % cols) * w, (i // cols) * h))
        mp = round(hoja.size[0] * hoja.size[1] / 1e6, 1)
        b, _ = guardar(hoja, os.path.join(WEB, "apertura", f"hoja_{sufijo}.webp"), "WEBP", quality=WEBP_Q, method=4, alpha_quality=85)
        seq[f"hoja de sprites WebP {sufijo}"] = {"tam": f"{hoja.size[0]}x{hoja.size[1]} ({mp} Mpx, {round(hoja.size[0] * hoja.size[1] * 4 / 2**20)} MiB decodificada)", "bytes": b}
        try:
            b, _ = guardar(hoja, os.path.join(WEB, "apertura", f"hoja_{sufijo}.avif"), "AVIF", quality=AVIF_Q_SEQ, speed=6)
            seq[f"hoja de sprites AVIF {sufijo}"] = {"tam": f"{hoja.size[0]}x{hoja.size[1]}", "bytes": b}
        except Exception as e:  # AVIF tiene límites de dimensión según el códec
            seq[f"hoja de sprites AVIF {sufijo}"] = {"tam": f"{hoja.size[0]}x{hoja.size[1]}", "bytes": None, "error": str(e)}
        # Animadas (alfa)
        b, _ = guardar(fr[0], os.path.join(WEB, "apertura", f"animada_{sufijo}.webp"), "WEBP", save_all=True, append_images=fr[1:],
                       duration=33, loop=1, quality=WEBP_Q, method=4, alpha_quality=85)
        seq[f"WebP animada {sufijo}"] = {"tam": f"{w}x{h}", "bytes": b}
        try:
            b, _ = guardar(fr[0], os.path.join(WEB, "apertura", f"animada_{sufijo}.avif"), "AVIF", save_all=True, append_images=fr[1:],
                           duration=33, quality=AVIF_Q_SEQ, speed=6)
            seq[f"AVIF animada {sufijo}"] = {"tam": f"{w}x{h}", "bytes": b}
        except Exception as e:
            seq[f"AVIF animada {sufijo}"] = {"tam": f"{w}x{h}", "bytes": None, "error": str(e)}

        # Vídeo: VP9 con alfa (WebM) y AV1/H.264 sin alfa sobre el esmalte
        tmp = tempfile.mkdtemp()
        try:
            for i, f in enumerate(fr):
                f.save(os.path.join(tmp, f"a_{i:03d}.png"))
                fondo = Image.new("RGBA", f.size, ESMALTE_NOCHE + (255,))
                fondo.alpha_composite(f)
                fondo.convert("RGB").save(os.path.join(tmp, f"o_{i:03d}.png"))
            vids = {
                "WebM VP9 con alfa": (["-i", os.path.join(tmp, "a_%03d.png"), "-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p",
                                       "-b:v", "0", "-crf", "32", "-row-mt", "1", "-auto-alt-ref", "0"], f"apertura_vp9a_{sufijo}.webm"),
                "MP4 AV1 sin alfa (sobre esmalte)": (["-i", os.path.join(tmp, "o_%03d.png"), "-c:v", "libsvtav1", "-pix_fmt", "yuv420p10le",
                                                    "-crf", "34", "-preset", "6"], f"apertura_av1_{sufijo}.mp4"),
                "MP4 H.264 sin alfa (sobre esmalte)": (["-i", os.path.join(tmp, "o_%03d.png"), "-c:v", "libx264", "-pix_fmt", "yuv420p",
                                                      "-crf", "23", "-preset", "slow", "-movflags", "+faststart"], f"apertura_h264_{sufijo}.mp4"),
            }
            for etiqueta, (opts, archivo) in vids.items():
                destino = os.path.join(WEB, "apertura", archivo)
                cmd = ["ffmpeg", "-y", "-v", "error", "-framerate", "30"] + opts + ["-an", destino]
                rc = subprocess.run(cmd, capture_output=True, text=True)
                seq[f"{etiqueta} {sufijo}"] = {"tam": f"{w}x{h}", "bytes": peso(destino) if rc.returncode == 0 else None,
                                              **({"error": rc.stderr.strip()[:200]} if rc.returncode else {})}
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    medidas["apertura"] = seq

with open(os.path.join(WEB, "medidas.json"), "w", encoding="utf-8") as fh:
    json.dump(medidas, fh, ensure_ascii=False, indent=2)


def kb(b):
    return "—" if b is None else f"{b / 1024:,.0f} KB".replace(",", " ")


print("| Recurso | Tamaño | AVIF | WebP | PNG |\n|---|---|---|---|---|")
for k, v in medidas.items():
    if k == "apertura":
        continue
    print(f"| {k} | {v['tam']} | {kb(v['avif'])} | {kb(v['webp'])} | {kb(v['png'])} |")
if "apertura" in medidas:
    print("\n| Variante de la apertura | Dimensiones | Peso |\n|---|---|---|")
    for k, v in medidas["apertura"].items():
        print(f"| {k} | {v['tam']} | {kb(v['bytes'])}{' (' + v['error'] + ')' if v.get('error') else ''} |")

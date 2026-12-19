# -*- coding: utf-8 -*-
"""
Zonas de control de color (plan maestro 5.10.8): el hex de un token no se puede «clavar» en un
render iluminado, así que se calibra midiendo. Mide el color medio de una zona del maestro y lo
compara con su objetivo con la fórmula ΔE 2000 (CIEDE2000).

Uso suelto (Python con Pillow):
  python arte/scripts/medir_color.py arte/.maestros/caja-fuerte/comun_caja-fuerte-frontal_noche_2x.png \
      445 415 470 425 "#2A5349"

Lo llama `convertir.py` con las `control_color` de la receta.
"""
import math
import sys

from PIL import Image


def _lineal(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def lab(rgb):
    """(r, g, b) en sRGB de 0 a 255 -> CIELAB con el blanco D65."""
    r, g, b = (_lineal(c / 255) for c in rgb)
    x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047
    y = 0.2126 * r + 0.7152 * g + 0.0722 * b
    z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883

    def f(t):
        return t ** (1 / 3) if t > 216 / 24389 else (24389 / 27 * t + 16) / 116

    fx, fy, fz = f(x), f(y), f(z)
    return 116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)


def de2000(lab1, lab2):
    """ΔE 2000 entre dos colores CIELAB (Sharma, Wu y Dalal, 2005)."""
    l1, a1, b1 = lab1
    l2, a2, b2 = lab2
    c1, c2 = math.hypot(a1, b1), math.hypot(a2, b2)
    cm = (c1 + c2) / 2
    g = 0.5 * (1 - math.sqrt(cm ** 7 / (cm ** 7 + 25 ** 7)))
    a1p, a2p = (1 + g) * a1, (1 + g) * a2
    c1p, c2p = math.hypot(a1p, b1), math.hypot(a2p, b2)
    h1p = math.degrees(math.atan2(b1, a1p)) % 360
    h2p = math.degrees(math.atan2(b2, a2p)) % 360
    dl = l2 - l1
    dc = c2p - c1p
    if c1p * c2p == 0:
        dh = 0.0
    elif abs(h2p - h1p) <= 180:
        dh = h2p - h1p
    elif h2p - h1p > 180:
        dh = h2p - h1p - 360
    else:
        dh = h2p - h1p + 360
    dhh = 2 * math.sqrt(c1p * c2p) * math.sin(math.radians(dh / 2))
    lm = (l1 + l2) / 2
    cmp_ = (c1p + c2p) / 2
    if c1p * c2p == 0:
        hm = h1p + h2p
    elif abs(h1p - h2p) <= 180:
        hm = (h1p + h2p) / 2
    elif h1p + h2p < 360:
        hm = (h1p + h2p + 360) / 2
    else:
        hm = (h1p + h2p - 360) / 2
    t = (1 - 0.17 * math.cos(math.radians(hm - 30)) + 0.24 * math.cos(math.radians(2 * hm))
         + 0.32 * math.cos(math.radians(3 * hm + 6)) - 0.20 * math.cos(math.radians(4 * hm - 63)))
    sl = 1 + 0.015 * (lm - 50) ** 2 / math.sqrt(20 + (lm - 50) ** 2)
    sc = 1 + 0.045 * cmp_
    sh = 1 + 0.015 * cmp_ * t
    rt = (-2 * math.sqrt(cmp_ ** 7 / (cmp_ ** 7 + 25 ** 7))
          * math.sin(math.radians(60 * math.exp(-(((hm - 275) / 25) ** 2)))))
    return math.sqrt((dl / sl) ** 2 + (dc / sc) ** 2 + (dhh / sh) ** 2 + rt * (dc / sc) * (dhh / sh))


def hexa(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def medir(ruta, zona, objetivo):
    """Devuelve (hex medido, ΔE 2000 con el objetivo). Solo cuenta los píxeles opacos."""
    im = Image.open(ruta).convert("RGBA").crop(tuple(zona))
    suma = [0, 0, 0]
    n = 0
    datos = im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata()
    for r, g, b, a in datos:
        if a >= 250:
            suma[0] += r
            suma[1] += g
            suma[2] += b
            n += 1
    if n == 0:
        raise ValueError(f"la zona {zona} de {ruta} no tiene píxeles opacos")
    media = tuple(round(s / n) for s in suma)
    medido = "#{:02X}{:02X}{:02X}".format(*media)
    return medido, round(de2000(lab(media), lab(hexa(objetivo))), 1)


if __name__ == "__main__":
    ruta, x0, y0, x1, y1, objetivo = sys.argv[1:7]
    medido, de = medir(ruta, [int(x0), int(y0), int(x1), int(y1)], objetivo)
    print(f"{medido} frente a {objetivo}: ΔE00 = {de}")

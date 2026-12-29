# -*- coding: utf-8 -*-
"""
Convierte los maestros de una receta (PNG de 16 bits en `arte/.maestros/`) a lo que sirve la web:
AVIF con WebP de respaldo, a 2x y a 1x, con la huella del contenido en el nombre, más un
`manifiesto.json` con los archivos, sus pesos y los anclajes. Después comprueba el presupuesto y
las zonas de control de color de la receta. Es lo que hará `cargo xtask arte convertir` (5.10.9).

Requisitos: Python 3.12 o más con Pillow compilado con AVIF (probado con Pillow 13.0.0, que ya
lo trae en las ruedas oficiales de PyPI).

Uso (desde la raíz del repositorio):
  python arte/scripts/convertir.py arte/recetas/caja-fuerte.toml [--destino app/static/arte/caja-fuerte]

Nombres (5.10.10): <ámbito>_<recurso>[-<variante>]_<modo>_<escala>[_<fotograma>].<huella>.<ext>,
por ejemplo `comun_caja-fuerte-apertura_noche_2x_07.3f9a2c1d.avif`. La huella son los 8 primeros
caracteres del SHA-256 del archivo: si cambia el contenido, cambia el nombre, y cada archivo se
puede guardar en caché un año.

Ajustes (5.10.10), elegidos en la prueba previa comparando a tamaño real:
  fijos con alfa       AVIF calidad 62 (speed 4)   WebP calidad 82, alfa al 90 %
  secuencias con alfa  AVIF calidad 55 (speed 4)   WebP calidad 82, alfa al 85 %
                       (la prueba previa usaba speed 6: con speed 4 la misma calidad pesa un 13 %
                       menos, a cambio de unos 40 s más por modo al convertir)
  1x                   reducción con Lanczos desde el maestro a 2x

Con `recorte` en la salida se publica solo esa parte de la imagen, y se pinta encima de la capa frontal.
"""
import argparse
import glob
import hashlib
import io
import json
import os
import sys
import time
import tomllib

from PIL import Image, ImageChops, features

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from medir_color import medir  # noqa: E402

RAIZ_REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ARTE = os.path.join(RAIZ_REPO, "arte")

AJUSTES = {
    "fijo": {"avif": {"quality": 62, "speed": 4}, "webp": {"quality": 82, "method": 6, "alpha_quality": 90}},
    "secuencia": {"avif": {"quality": 55, "speed": 4}, "webp": {"quality": 82, "method": 4, "alpha_quality": 85}},
}
# Presupuestos de 6.12.1 por tipo de caja, a 2x y en un modo (KB = 1024 bytes).
PRESUPUESTO_KB = {
    "comun_caja-fuerte-frontal": 25,
    "comun_caja-fuerte-apertura": 500,
    "comun_caja-fuerte-apertura-corta": 260,
    "comun_hucha-frontal": 30,
    "comun_hucha-apertura": 220,
    "comun_caja-distrito-frontal": 30,
    "comun_caja-distrito-apertura": 500,
}
# El de cada fotograma de una apertura, que también mira `cargo xtask presupuesto`.
FOTOGRAMA_KB = 30
KB = 1024


def codificar(im, formato, ajustes):
    buf = io.BytesIO()
    im.save(buf, "AVIF" if formato == "avif" else "WEBP", **ajustes)
    return buf.getvalue()


def escribir(destino, base, datos, ext):
    huella = hashlib.sha256(datos).hexdigest()[:8]
    archivo = f"{base}.{huella}.{ext}"
    with open(os.path.join(destino, archivo), "wb") as fh:
        fh.write(datos)
    return archivo


def con_borde_difuso(im, borde=12):
    """Los cuatro lados del recorte se deshacen en `borde` píxeles: así no se nota dónde empieza el fotograma sobre la
    capa frontal, que está comprimida de otra manera."""
    w, h = im.size
    rampa = [round(255 * (3 * t * t - 2 * t ** 3)) for t in ((i + 0.5) / borde for i in range(borde))]
    mascara = Image.new("L", (w, h), 255)
    for lado, cuanto in enumerate(rampa):
        mascara.paste(cuanto, (lado, lado, w - lado, lado + 1))
        mascara.paste(cuanto, (lado, h - lado - 1, w - lado, h - lado))
        mascara.paste(cuanto, (lado, lado, lado + 1, h - lado))
        mascara.paste(cuanto, (w - lado - 1, lado, w - lado, h - lado))
    im.putalpha(ImageChops.multiply(im.getchannel("A"), mascara))
    return im


def escalas(maestro, recorte=None):
    im = Image.open(maestro).convert("RGBA")
    if recorte:
        im = con_borde_difuso(im.crop(tuple(recorte)))
    w, h = im.size
    return {"2x": im, "1x": im.resize((w // 2, h // 2), Image.LANCZOS)}


def main():
    ap = argparse.ArgumentParser(prog="convertir.py")
    ap.add_argument("receta")
    ap.add_argument("--destino", default=None, help="por defecto, app/static/arte/<receta>")
    ap.add_argument("--sin-comprobar", action="store_true", help="no falla por presupuesto ni color")
    args = ap.parse_args()

    if not features.check("avif"):
        raise SystemExit("Este Pillow no tiene AVIF: instala Pillow 11.2 o posterior desde PyPI")
    with open(args.receta, "rb") as fh:
        receta = tomllib.load(fh)
    id_receta = os.path.splitext(os.path.basename(args.receta))[0]
    maestros = os.path.join(ARTE, receta["maestros"])
    destino = args.destino or os.path.join(RAIZ_REPO, "app", "static", "arte", id_receta)
    os.makedirs(destino, exist_ok=True)
    # Lo convertido antes se borra: con la huella en el nombre, lo viejo se quedaría para siempre.
    for viejo in glob.glob(os.path.join(destino, "*.avif")) + glob.glob(os.path.join(destino, "*.webp")):
        os.remove(viejo)

    with open(os.path.join(maestros, "anclajes.json"), encoding="utf-8") as fh:
        anclajes = json.load(fh)

    t0 = time.perf_counter()
    recursos = {}
    fallos = []
    for salida in receta["salida"]:
        if not salida.get("publicar", True):
            continue  # un maestro que usa otro guion
        nombre = salida["nombre"]
        seq = salida.get("secuencia")
        tipo = "secuencia" if seq else "fijo"
        ancho, alto = salida["resolucion_2x"]
        recorte = salida.get("recorte")
        if recorte:
            if any(lado % 2 for lado in recorte):
                raise SystemExit(f"el recorte de {nombre} tiene que ir en números pares: a 1x son la mitad")
            ancho, alto = recorte[2] - recorte[0], recorte[3] - recorte[1]
        rec = {"tipo": tipo, "tam_2x": [ancho, alto], "tam_1x": [ancho // 2, alto // 2], "modos": {}}
        if seq:
            rec["fotogramas"] = seq["fotogramas"]
            rec["fps"] = seq["fps"]
        if nombre in anclajes:
            rec["anclajes"] = {k: v for k, v in anclajes[nombre].items() if k not in ("base", "camara", "grados")}
            rec["anclajes_base"] = anclajes[nombre]["base"]
            if "grados" in anclajes[nombre]:
                rec["grados"] = anclajes[nombre]["grados"]
        if recorte:
            rec["recorte"] = recorte
        for modo in salida["modos"]:
            if seq:
                maestros_modo = [os.path.join(maestros, f"{nombre}_{modo}_2x_{f:02d}.png")
                                 for f in range(1, seq["fotogramas"] + 1)]
            else:
                maestros_modo = [os.path.join(maestros, f"{nombre}_{modo}_2x.png")]
            faltan = [m for m in maestros_modo if not os.path.exists(m)]
            if faltan:
                raise SystemExit(f"faltan maestros (¿se ha renderizado la receta?): {faltan[0]}")
            por_escala = {"2x": {"avif": [], "webp": []}, "1x": {"avif": [], "webp": []}}
            pesos = {"2x": {"avif": 0, "webp": 0}, "1x": {"avif": 0, "webp": 0}}
            mayor = 0
            for i, maestro in enumerate(maestros_modo):
                for escala, im in escalas(maestro, recorte).items():
                    sufijo = f"_{i + 1:02d}" if seq else ""
                    base = f"{nombre}_{modo}_{escala}{sufijo}"
                    for formato in ("avif", "webp"):
                        datos = codificar(im, formato, AJUSTES[tipo][formato])
                        por_escala[escala][formato].append(escribir(destino, base, datos, formato))
                        pesos[escala][formato] += len(datos)
                        if seq and (escala, formato) == ("2x", "avif"):
                            mayor = max(mayor, len(datos))
            rec["modos"][modo] = {
                escala: {formato: {"archivos": por_escala[escala][formato], "bytes": pesos[escala][formato]}
                         for formato in ("avif", "webp")}
                for escala in ("2x", "1x")
            }
            # Presupuesto (6.12.1): a 2x, en AVIF, en un modo.
            limite = PRESUPUESTO_KB.get(nombre)
            peso_kb = pesos["2x"]["avif"] / KB
            if limite is not None and peso_kb > limite:
                fallos.append(f"{nombre} {modo}: {peso_kb:.1f} KB a 2x en AVIF, presupuesto {limite} KB")
            if mayor > FOTOGRAMA_KB * KB:
                fallos.append(f"{nombre} {modo}: un fotograma pesa {mayor / KB:.1f} KB, y el tope es {FOTOGRAMA_KB} KB")
            # Zonas de control de color, sobre el maestro (el primer fotograma en las secuencias).
            for control in salida.get("control_color", []):
                medido, de = medir(maestros_modo[0], control["zona"], control[modo])
                rec.setdefault("control_color", []).append(
                    {"modo": modo, "zona": control["zona"], "objetivo": control[modo], "medido": medido, "de2000": de})
                if de > control["tolerancia_de"]:
                    fallos.append(f"{nombre} {modo}: zona {control['zona']} mide {medido}, "
                                  f"objetivo {control[modo]}, ΔE00 {de} > {control['tolerancia_de']}")
        recursos[nombre] = rec

    manifiesto = {
        "receta": f"arte/recetas/{os.path.basename(args.receta)}",
        "blender": receta.get("blender"),
        "nota": "Generado por arte/scripts/convertir.py: no se edita a mano.",
        "recursos": recursos,
    }
    with open(os.path.join(destino, "manifiesto.json"), "w", encoding="utf-8", newline="\n") as fh:
        json.dump(manifiesto, fh, ensure_ascii=False, indent=1)
        fh.write("\n")

    # Tabla para el informe.
    print(f"Convertido en {time.perf_counter() - t0:.1f} s -> {os.path.relpath(destino, RAIZ_REPO)}\n")
    print("| Recurso | Modo | AVIF 2x | WebP 2x | AVIF 1x | WebP 1x |\n|---|---|---|---|---|---|")
    for nombre, rec in recursos.items():
        for modo, e in rec["modos"].items():
            celdas = [f"{e[s][f]['bytes'] / KB:.1f} KB" for s in ("2x", "1x") for f in ("avif", "webp")]
            print(f"| {nombre} | {modo} | " + " | ".join(celdas) + " |")
    for nombre, rec in recursos.items():
        for c in rec.get("control_color", []):
            print(f"Control de color {nombre} {c['modo']} {c['zona']}: {c['medido']} frente a {c['objetivo']}, "
                  f"ΔE00 {c['de2000']}")
    if fallos:
        print("\nNO CUMPLE:\n  " + "\n  ".join(fallos))
        if not args.sin_comprobar:
            sys.exit(1)
    else:
        print("\nPresupuesto y zonas de control: CUMPLE")


if __name__ == "__main__":
    main()

# -*- coding: utf-8 -*-
"""
Render por lotes: lee una receta de `arte/recetas/` y renderiza sus salidas con Blender, sin ventana.

Uso (desde cualquier carpeta):

  "C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe" -b --factory-startup \
      --python-exit-code 1 --python arte/scripts/render_lote.py -- \
      --receta arte/recetas/caja-fuerte.toml [--modo noche] [--salida comun_caja-fuerte-apertura]

Opciones (después de «--»):
  --receta RUTA       la receta TOML (obligatoria)
  --modo noche|dia    solo ese modo (por defecto, los de cada salida)
  --salida NOMBRE     solo esa salida (por defecto, todas)
  --fotogramas 1,24   de las secuencias, solo esos fotogramas (para probar deprisa)
  --borrador          a un tercio del tamaño y con 16 muestras, para mirar la forma. De las secuencias, tres
                      fotogramas. Va a la carpeta `borrador` de los maestros: `convertir.py` no lo ve

`--python-exit-code 1` es imprescindible: sin esa opción, un error de Python termina con código 0
y el lote parece correcto (5.10.9).

Escribe en la carpeta `maestros` de la receta (no se versiona):
  <nombre>_<modo>_2x.png            PNG de 16 bits con alfa (fijos)
  <nombre>_<modo>_2x_<ff>.png       un PNG por fotograma (secuencias), desde 01
  anclajes.json                     píxeles de los anclajes por salida (los usa la interfaz)
  registro.jsonl                    una línea por render con los tiempos
"""
import argparse
import json
import os
import sys
import time
import tomllib

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402

from herrumbre import ARTE, anclajes, escena  # noqa: E402
from herrumbre.acciones import ACCIONES  # noqa: E402
from herrumbre.curva import cubic_bezier  # noqa: E402

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ap = argparse.ArgumentParser(prog="render_lote.py")
ap.add_argument("--receta", required=True)
ap.add_argument("--modo", choices=["noche", "dia"])
ap.add_argument("--salida")
ap.add_argument("--fotogramas", type=lambda lista: [int(n) for n in lista.split(",")])
ap.add_argument("--borrador", action="store_true")
args = ap.parse_args(argv)

with open(args.receta, "rb") as fh:
    receta = tomllib.load(fh)

if not bpy.app.version_string.startswith(receta.get("blender", "")):
    print(f"AVISO: la receta fija Blender {receta['blender']} y este es {bpy.app.version_string}")
if receta.get("motor", "eevee") != "eevee":
    raise SystemExit("este guion solo sabe renderizar con EEVEE (las recetas no mezclan motores)")

MAESTROS = os.path.join(ARTE, receta["maestros"], *(["borrador"] if args.borrador else []))
os.makedirs(MAESTROS, exist_ok=True)
ruta_anclajes = os.path.join(MAESTROS, "anclajes.json")
ruta_registro = os.path.join(MAESTROS, "registro.jsonl")

t0 = time.perf_counter()
bpy.ops.wm.open_mainfile(filepath=os.path.join(ARTE, receta["blend"]))
esc = bpy.context.scene
t_abrir = round(time.perf_counter() - t0, 2)


def ajustes_de_render(salida, modo):
    r = esc.render
    r.engine = "BLENDER_EEVEE"
    r.resolution_x, r.resolution_y = salida["resolucion_2x"]
    r.resolution_percentage = 34 if args.borrador else 100
    r.film_transparent = bool(salida.get("transparente"))
    r.filter_size = 1.2
    ee = esc.eevee
    ee.taa_render_samples = 16 if args.borrador else salida["muestras"]
    ee.use_raytracing = True
    for prop, valor in [("ray_tracing_method", "SCREEN"), ("use_shadows", True), ("shadow_ray_count", 2),
                        ("shadow_step_count", 8), ("use_fast_gi", True), ("fast_gi_method", "GLOBAL_ILLUMINATION")]:
        try:
            setattr(ee, prop, valor)
        except (AttributeError, TypeError) as e:
            print("AVISO eevee", prop, e)
    try:
        ee.ray_tracing_options.resolution_scale = "1"
    except (AttributeError, TypeError) as e:
        print("AVISO resolución del trazado", e)
    vs = esc.view_settings
    if receta.get("vista", "agx") == "agx":
        vs.view_transform = "AgX"
        vs.look = "AgX - Medium High Contrast"  # con «Standard» el barniz se quema (5.10.8)
    else:
        vs.view_transform = "Standard"
    vs.exposure = salida.get("exposicion", {}).get(modo, 0.0)
    im = r.image_settings
    im.file_format = "PNG"
    im.color_mode = "RGBA" if salida.get("transparente") else "RGB"
    im.color_depth = "16"  # maestros de 16 bits: sin bandas en los degradados de noche
    im.compression = 15


def visibilidad(salida):
    """Incluye todo y excluye lo que pide la receta (y el escenario si el fondo es transparente)."""
    ocultar = list(salida.get("ocultar", []))
    if salida.get("transparente"):
        ocultar.append("escenario")
    for ruta in ["caja/puerta/dial", "escenario"]:
        escena.excluir(ruta, False)
    for ruta in ocultar:
        escena.excluir(ruta, True)


def registrar(info):
    with open(ruta_registro, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(info, ensure_ascii=False) + "\n")


def guardar_anclajes(nombre, salida, **mas):
    """Los de una salida. En `mas`, los `grados` de la puerta en cada fotograma de una secuencia."""
    if not salida.get("anclajes"):
        return
    ancho, alto = salida["resolucion_2x"]
    cam = bpy.data.objects[salida["camara"]]
    datos = anclajes.calcular(esc, cam, salida["anclajes"], ancho, alto)
    todos = {}
    if os.path.exists(ruta_anclajes):
        with open(ruta_anclajes, encoding="utf-8") as fh:
            todos = json.load(fh)
    todos[nombre] = {"base": [ancho, alto], "camara": salida["camara"], **mas, **datos}
    with open(ruta_anclajes, "w", encoding="utf-8") as fh:
        json.dump(todos, fh, ensure_ascii=False, indent=2)
    print("ANCLAJES", nombre, json.dumps(datos, ensure_ascii=False))


for salida in receta["salida"]:
    nombre = salida["nombre"]
    if args.salida and args.salida != nombre:
        continue
    esc.camera = bpy.data.objects[salida["camara"]]
    visibilidad(salida)
    for modo in salida["modos"]:
        if args.modo and args.modo != modo:
            continue
        escena.aplicar_modo(modo)
        ajustes_de_render(salida, modo)
        seq = salida.get("secuencia")
        tiempos = []
        t_salida = time.perf_counter()
        if seq:
            accion = ACCIONES[seq["accion"]]
            curva = cubic_bezier(*seq.get("curva", [0.0, 0.0, 1.0, 1.0]))
            n = seq["fotogramas"]
            grados = [round(accion(curva(f / (n - 1)), f / (n - 1)), 1) for f in range(n)]
            solo = args.fotogramas or ([1, n // 2, n] if args.borrador else range(1, n + 1))
            for f in (numero - 1 for numero in solo):
                t = f / (n - 1)
                accion(curva(t), t)
                if f == 0:
                    guardar_anclajes(nombre, salida, grados=grados)  # el dial 3D del fotograma 01, en su sitio
                esc.render.filepath = os.path.join(MAESTROS, f"{nombre}_{modo}_2x_{f + 1:02d}.png")
                ti = time.perf_counter()
                bpy.ops.render.render(write_still=True)
                tiempos.append(round(time.perf_counter() - ti, 2))
                print(f"FOTOGRAMA {nombre} {modo} {f + 1}/{n} {tiempos[-1]} s", flush=True)
            accion(0.0, 0.0)  # la caja vuelve a quedar cerrada para la salida siguiente
        else:
            if "apertura" in ACCIONES:
                ACCIONES["apertura"](0.0, 0.0)
            guardar_anclajes(nombre, salida)
            esc.render.filepath = os.path.join(MAESTROS, f"{nombre}_{modo}_2x.png")
            ti = time.perf_counter()
            bpy.ops.render.render(write_still=True)
            tiempos.append(round(time.perf_counter() - ti, 2))
        info = {
            "salida": nombre, "modo": modo, "camara": salida["camara"],
            "resolucion": "x".join(map(str, salida["resolucion_2x"])), "muestras": salida["muestras"],
            "fotogramas": len(tiempos), "s_abrir_blend": t_abrir,
            "s_render": tiempos if len(tiempos) > 1 else tiempos[0],
            "s_total": round(time.perf_counter() - t_salida, 2), "blender": bpy.app.version_string,
        }
        registrar(info)
        print("REGISTRO", json.dumps(info, ensure_ascii=False), flush=True)

print(f"LOTE TERMINADO en {round(time.perf_counter() - t0, 1)} s")

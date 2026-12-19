# -*- coding: utf-8 -*-
"""
Montajes de luz de noche y de día y el mundo de cada modo (plan maestro 5.10.5).

Reglas aprendidas en la prueba (5.10.5):
1. Los rellenos no pintan brillos (`specular_factor = 0`): si no, el barniz los refleja enteros.
2. Sodio a 2300 K con un relleno frío sin brillos: el esmalte sigue verde botella.
3. Nunca negro puro de noche: la luz de lavado del fondo sube las esquinas.
4. El fondo se calibra midiendo, no copiando el hex del token.

El mundo usa el HDRI `studio.exr` que trae Blender (CC0, Poly Haven), teñido, solo para reflejos.
"""
import math
import os

import bpy
from mathutils import Vector

from .tokens import lin

# Lo que cambia con el modo y no es una luz de los montajes. `render_lote.py` lo aplica.
MODOS = {
    "noche": {
        "luces": "luz_noche",
        "mundo": "mundo_noche",
        "fondo": "fondo_curvo_noche",
        "suelo": "suelo_noche",
        "contorno_opacidad": 0.9,
        # La luz que sale de dentro de la caja al abrirla: sodio de noche...
        "luz_dentro_kelvin": 2200,
        "luz_dentro_w": 55.0,
    },
    "dia": {
        "luces": "luz_dia",
        "mundo": "mundo_dia",
        "fondo": "fondo_curvo_dia",
        "suelo": "suelo_dia",
        "contorno_opacidad": 0.8,
        # ...y de día, «el mismo fundido con la luz de una ventana, más neutra» (P13).
        "luz_dentro_kelvin": 3400,
        "luz_dentro_w": 45.0,
    },
}

# Tinte y fuerza del HDRI de cada modo (solo reflejos).
MUNDO = {"noche": ("#6E8F7E", 0.30), "dia": ("#E6EFEA", 0.55)}


def luz(nombre, tipo, pos, objetivo, kelvin, energia, col, tam=1.0, cono=50, difuminado=0.5, especular=1.0):
    d = bpy.data.lights.new(nombre, tipo)
    d.specular_factor = especular
    d.use_temperature = True
    d.temperature = kelvin
    d.energy = energia
    if tipo == "AREA":
        d.shape = "DISK"
        d.size = tam
    if tipo == "SPOT":
        d.spot_size = math.radians(cono)
        d.spot_blend = difuminado
        d.shadow_soft_size = tam
    if tipo == "POINT":
        d.shadow_soft_size = tam
    o = bpy.data.objects.new(nombre, d)
    o.location = pos
    o.rotation_euler = (Vector(objetivo) - Vector(pos)).to_track_quat("-Z", "Y").to_euler()
    col.objects.link(o)
    return o


def crear_montajes(padre):
    """Crea las colecciones `luz_noche` y `luz_dia` dentro de `padre`. La caja está en el origen,
    con 1,10 × 0,95 × 1,40 m y la cara frontal hacia −Y (el montaje vale para cualquier caja de ese
    tamaño; las de otro tamaño tendrán su montaje)."""
    noche = bpy.data.collections.new("luz_noche")
    dia = bpy.data.collections.new("luz_dia")
    padre.children.link(noche)
    padre.children.link(dia)
    # Noche: farola de sodio como principal, luna fría de contraluz, ventana cálida de relleno y
    # un rebote frío sin brillos que mantiene verde el esmalte.
    luz("farola_sodio", "SPOT", (-2.3, -3.1, 3.3), (0.05, -0.4, 0.95), 2300, 1900, noche, tam=0.25, cono=38, difuminado=0.55)
    luz("charco_sodio", "SPOT", (-1.2, -1.0, 4.5), (0.6, 1.6, 0.0), 2100, 1400, noche, tam=0.6, cono=55, difuminado=0.9)
    luz("luna_contraluz", "AREA", (2.4, 2.6, 3.0), (0, 0, 0.9), 7500, 900, noche, tam=2.5)
    luz("ventana_calida", "AREA", (3.2, -2.2, 1.1), (0, 0, 0.8), 2700, 140, noche, tam=1.5, especular=0.5)
    luz("rebote_luna", "AREA", (0.8, -4.5, 1.6), (0, 0, 0.9), 7500, 420, noche, tam=3.0, especular=0.0)
    luz("lavado_fondo", "AREA", (-3.5, -1.5, 3.8), (-1.5, 3.4, 1.5), 6500, 110, noche, tam=4.0, especular=0.0)
    # Día: ventana del taller con cielo nublado y rebote cálido de la madera.
    luz("ventana_taller", "AREA", (-3.2, -2.6, 3.2), (0, 0, 0.85), 6500, 2200, dia, tam=4.0)
    luz("rebote_nogal", "AREA", (2.8, -2.0, 0.4), (0, 0, 0.9), 3600, 320, dia, tam=3.0, especular=0.3)
    luz("cenital_suave", "AREA", (0.5, -0.5, 4.5), (0, 0, 0.6), 6500, 500, dia, tam=4.0)
    return noche, dia


def ruta_hdri():
    return os.path.join(os.path.dirname(bpy.app.binary_path), f"{bpy.app.version[0]}.{bpy.app.version[1]}",
                        "datafiles", "studiolights", "world", "studio.exr")


def crear_mundo(modo):
    tinte_hex, fuerza = MUNDO[modo]
    mundo = bpy.data.worlds.new(MODOS[modo]["mundo"])
    if mundo.node_tree is None:
        mundo.use_nodes = True
    nt = mundo.node_tree
    nt.nodes.clear()
    salida = nt.nodes.new("ShaderNodeOutputWorld")
    fondo = nt.nodes.new("ShaderNodeBackground")
    env = nt.nodes.new("ShaderNodeTexEnvironment")
    ruta = ruta_hdri()
    if os.path.exists(ruta):
        env.image = bpy.data.images.get("studio.exr") or bpy.data.images.load(ruta)
    else:
        print("AVISO: no se encuentra el HDRI de Blender:", ruta)
    tinte = nt.nodes.new("ShaderNodeMix")
    tinte.data_type = "RGBA"
    tinte.blend_type = "MULTIPLY"
    # ShaderNodeMix tiene tres juegos de entradas A y B (número, vector y color): las de color.
    color_a = [s for s in tinte.inputs if s.name == "A" and s.type == "RGBA"][0]
    color_b = [s for s in tinte.inputs if s.name == "B" and s.type == "RGBA"][0]
    tinte.inputs[0].default_value = 1.0
    color_b.default_value = lin(tinte_hex)
    nt.links.new(env.outputs["Color"], color_a)
    nt.links.new([s for s in tinte.outputs if s.type == "RGBA"][0], fondo.inputs["Color"])
    fondo.inputs["Strength"].default_value = fuerza
    nt.links.new(fondo.outputs["Background"], salida.inputs["Surface"])
    mundo.use_fake_user = True
    return mundo

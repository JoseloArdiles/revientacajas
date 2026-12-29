# -*- coding: utf-8 -*-
"""
Anclajes: en qué píxel de la imagen cae lo que la interfaz tiene que superponer (plan 5.10.6).

Se proyecta con la cámara de la receta (`world_to_camera_view`), así que la posición del dial SVG
nunca se ajusta a ojo. Cada anclaje es un vacío del `.blend` con el prefijo `ancla_` (por ejemplo
`ancla_dial`), con su radio en la propiedad personalizada `radio` (en metros): se proyecta su
centro y un punto a `radio` metros en el plano de la cara de la caja. `fondo` es lo lejos que está de la
cámara, también en píxeles: con él, la interfaz sabe dónde cae cada pieza de la puerta mientras gira.
"""
import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector


def pixel(esc, cam, punto, ancho, alto):
    v = world_to_camera_view(esc, cam, Vector(punto))  # (0..1, 0..1, profundidad), y hacia arriba
    return v.x * ancho, (1 - v.y) * alto


def calcular(esc, cam, nombres, ancho, alto):
    """{nombre: {"x", "y", "r", "fondo"}} en píxeles de la imagen de `ancho` × `alto`."""
    bpy.context.view_layer.update()
    salida = {}
    for nombre in nombres:
        ob = bpy.data.objects.get(f"ancla_{nombre}")
        if ob is None:
            raise KeyError(f"el .blend no tiene el vacío «ancla_{nombre}»")
        centro = ob.matrix_world.translation
        x, y = pixel(esc, cam, centro, ancho, alto)
        datos = {"x": round(x, 1), "y": round(y, 1)}
        radio = ob.get("radio")
        if radio:
            # El radio se mide en el eje X del propio vacío (en el plano de la cara).
            borde = ob.matrix_world @ Vector((radio, 0.0, 0.0))
            bx, by = pixel(esc, cam, borde, ancho, alto)
            r = ((bx - x) ** 2 + (by - y) ** 2) ** 0.5
            datos["r"] = round(r, 1)
            datos["fondo"] = round(world_to_camera_view(esc, cam, centro).z * r / radio, 1)
        salida[nombre] = datos
    return salida

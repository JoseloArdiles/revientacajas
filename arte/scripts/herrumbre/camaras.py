# -*- coding: utf-8 -*-
"""
Cámaras por tipo de recurso (plan maestro 5.10.6). La receta elige la cámara por su nombre.

| Cámara        | Tipo                                   | Para qué                                     |
| `cam_heroe`   | Perspectiva de 50 mm, desplazada       | Portada                                      |
| `cam_redes`   | Como la anterior, algo más abierta     | Imagen para redes, que es más apaisada       |
| `cam_frontal` | Ortográfica, 1,78 m de alto            | Capas de interfaz y apertura (dial SVG encima) |
"""
import bpy
from mathutils import Vector


def camara(nombre, pos, objetivo, col, lente=50, orto=None, desplaz_x=0.0):
    cd = bpy.data.cameras.new(nombre)
    if orto:
        cd.type = "ORTHO"
        cd.ortho_scale = orto
        # En una cámara ortográfica, `ortho_scale` es el lado mayor de la imagen. Las capas de la
        # caja son verticales (960 × 1200): con ajuste vertical, 1,78 m es siempre el alto.
        cd.sensor_fit = "VERTICAL"
    else:
        cd.lens = lente
    cd.shift_x = desplaz_x
    cd.clip_end = 60
    o = bpy.data.objects.new(nombre, cd)
    o.location = pos
    o.rotation_euler = (Vector(objetivo) - Vector(pos)).to_track_quat("-Z", "Y").to_euler()
    col.objects.link(o)
    return o

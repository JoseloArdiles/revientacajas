# -*- coding: utf-8 -*-
"""
Contorno de tinta: objeto Grease Pencil con el modificador Line Art (plan maestro 5.10.7).

Contornos y pliegues a 120°, sin intersecciones; color tinta (`texto` de día, la tinta verde) con
opacidad 0,9 de noche y 0,8 de día (la pone `escena.aplicar_modo`). Los detalles pequeños (remaches,
marcas, números, letras, bocallave) van en colecciones con `lineart_usage = "EXCLUDE"`: con contorno
se convertirían en manchas de tinta.
"""
import math

import bpy

from .tokens import lin


def crear(col_fuente, col_destino, tok, radio=0.0014):
    """`radio` en metros: grosor en píxeles ÷ 2 × metros por píxel (1,9 px en la frontal a 2x)."""
    gp = bpy.data.grease_pencils.new("contorno")
    gpo = bpy.data.objects.new("contorno", gp)
    col_destino.objects.link(gpo)
    capa = gp.layers.new("lineas")
    capa.frames.new(1)
    capa.use_lights = False
    mt = bpy.data.materials.new("tinta_contorno")
    bpy.data.materials.create_gpencil_data(mt)
    mt.grease_pencil.color = lin(tok.color("texto", "dia"))
    gp.materials.append(mt)
    la = gpo.modifiers.new("lineart", "LINEART")
    la.source_type = "COLLECTION"
    la.source_collection = col_fuente
    la.target_layer = "lineas"
    la.target_material = mt
    la.use_contour = True
    la.use_crease = True
    la.crease_threshold = math.radians(120)
    la.use_intersection = False
    la.use_material = False
    la.radius = radio
    la.opacity = 0.9
    return gpo

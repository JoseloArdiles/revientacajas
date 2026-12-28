# -*- coding: utf-8 -*-
"""
Utilidades sobre la escena abierta: colecciones por ruta y el cambio de modo (noche o día).
"""
import bpy

from .luces import MODOS


def capa(ruta, view_layer=None):
    """La `LayerCollection` de una ruta como `caja/puerta/dial` (desde la colección de la escena)."""
    vl = view_layer or bpy.context.view_layer
    actual = vl.layer_collection
    for parte in ruta.split("/"):
        siguiente = actual.children.get(parte)
        if siguiente is None:
            raise KeyError(f"no existe la colección «{ruta}» (falla en «{parte}»)")
        actual = siguiente
    return actual


def excluir(ruta, valor=True):
    capa(ruta).exclude = valor


def _de_la_biblioteca(datos, nombre):
    """Un dato enlazado de la biblioteca. Al guardar, Blender no conserva lo enlazado que nadie usa
    (el mundo y el fondo del otro modo): si falta, se vuelve a enlazar."""
    if nombre not in datos:
        from .biblioteca import enlazar
        enlazar()
    return datos[nombre]


def aplicar_modo(modo):
    """Pone la escena en `modo`: luces, mundo, fondo y suelo, opacidad del contorno y luz interior."""
    esc = bpy.context.scene
    m = MODOS[modo]
    for otro in MODOS.values():
        excluir(otro["luces"], otro["luces"] != m["luces"])
    esc.world = _de_la_biblioteca(bpy.data.worlds, m["mundo"])
    fondo = bpy.data.objects.get("fondo_curvo")
    if fondo is not None:
        fondo.material_slots[0].material = _de_la_biblioteca(bpy.data.materials, m["fondo"])
        fondo.material_slots[1].material = _de_la_biblioteca(bpy.data.materials, m["suelo"])
    contorno = bpy.data.objects.get("contorno")
    if contorno is not None:
        contorno.modifiers["lineart"].opacity = m["contorno_opacidad"]
    dentro = bpy.data.objects.get("luz_dentro")
    if dentro is not None:
        dentro.data.temperature = m["luz_dentro_kelvin"]
        dentro["potencia_abierta"] = m["luz_dentro_w"] * dentro.get("escala_potencia", 1.0)
        dentro.data.energy = 0.0

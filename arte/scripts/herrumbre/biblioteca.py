# -*- coding: utf-8 -*-
"""
Enlaza la biblioteca (`arte/blender/biblioteca/herrumbre.blend`) dentro del `.blend` de un recurso.

Se **enlaza**, no se copia: los materiales, los montajes de luz y los mundos viven solo en la
biblioteca y cada caja los lee de ahí con una ruta relativa (`//../biblioteca/herrumbre.blend`).
Un cambio en la biblioteca llega a todas las cajas sin volver a construirlas.

Lo enlazado no se puede modificar desde la caja; por eso lo que cambia con el modo se hace con
cosas locales: excluir la colección de luces de la capa de vista, cambiar el mundo de la escena y
los materiales de las ranuras del fondo (ver `escena.aplicar_modo`).
"""
import os

import bpy

from . import BIBLIOTECA
from .luces import MODOS
from .materiales import NOMBRES


def enlazar(ruta=BIBLIOTECA):
    if not os.path.exists(ruta):
        raise FileNotFoundError(f"falta la biblioteca {ruta}: ejecuta antes construir_biblioteca.py")
    colecciones = [m["luces"] for m in MODOS.values()]
    mundos = [m["mundo"] for m in MODOS.values()]
    with bpy.data.libraries.load(ruta, link=True, relative=True) as (de, a):
        faltan = [n for n in NOMBRES if n not in de.materials]
        faltan += [n for n in colecciones if n not in de.collections]
        faltan += [n for n in mundos if n not in de.worlds]
        if faltan:
            raise KeyError(f"a la biblioteca le faltan: {', '.join(faltan)}")
        a.materials = list(NOMBRES)
        a.collections = colecciones
        a.worlds = mundos
    mats = {m.name: m for m in a.materials}
    return mats, {c.name: c for c in a.collections}, {w.name: w for w in a.worlds}

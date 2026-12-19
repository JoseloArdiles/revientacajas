# -*- coding: utf-8 -*-
"""
Construye la biblioteca de materiales y luces: `arte/blender/biblioteca/herrumbre.blend`.

Contiene los materiales de `herrumbre.materiales` (con los colores de `tokens.toml`), los montajes
de luz `luz_noche` y `luz_dia` y los mundos `mundo_noche` y `mundo_dia`. Las cajas la enlazan
(`herrumbre.biblioteca.enlazar`). Si cambia un token, se vuelve a construir y listo: las cajas
leen la versión nueva al abrirse.

Uso (desde la raíz del repositorio):

  "C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe" -b --factory-startup \
      --python-exit-code 1 --python arte/scripts/construir_biblioteca.py
"""
import os
import sys

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402

from herrumbre import BIBLIOTECA, TOKENS  # noqa: E402
from herrumbre import luces, materiales  # noqa: E402
from herrumbre.tokens import Tokens  # noqa: E402

bpy.ops.wm.read_factory_settings(use_empty=True)
esc = bpy.context.scene
esc.name = "biblioteca"

tok = Tokens.leer(TOKENS)
mats = materiales.crear(tok)
luces.crear_montajes(esc.collection)
for modo in luces.MODOS:
    luces.crear_mundo(modo)
esc.world = bpy.data.worlds[luces.MODOS["noche"]["mundo"]]

os.makedirs(os.path.dirname(BIBLIOTECA), exist_ok=True)
bpy.context.preferences.filepaths.save_version = 0  # sin copias .blend1 al lado
bpy.ops.wm.save_as_mainfile(filepath=BIBLIOTECA, compress=True)
print(f"BIBLIOTECA {BIBLIOTECA}: {len(mats)} materiales, luces {list(luces.MODOS)}, "
      f"{os.path.getsize(BIBLIOTECA)} bytes")

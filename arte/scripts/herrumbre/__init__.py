# -*- coding: utf-8 -*-
"""
`herrumbre`: la biblioteca de los guiones de Blender del juego (plan maestro 5.10.3 y 5.10.4).

Módulos:
  tokens      lee `app/src/lib/tema/tokens.toml` (el mismo que usa `cargo xtask tokens`)
  materiales  los materiales «vitrina esmaltada» con los colores de los tokens
  luces       los montajes de noche y de día, el mundo y lo que cambia con cada modo
  camaras     cámaras con nombre fijo (`cam_frontal`, `cam_heroe`...)
  contorno    el objeto Grease Pencil con el modificador Line Art
  biblioteca  enlaza la biblioteca (`arte/blender/biblioteca/herrumbre.blend`) en un `.blend`
  anclajes    proyecta puntos de la escena a píxeles de la imagen (centro del dial, manivela...)
  curva       la curva `cubic-bezier` exacta del CSS, para que el 3D se mueva como la interfaz
  acciones    las animaciones que piden las recetas (`accion = "apertura"`)
  cajas       las piezas que comparten la hucha y la caja del distrito, y cómo se monta su `.blend`

Solo `tokens` y `curva` se pueden importar fuera de Blender (no usan `bpy`).
"""
import os

# arte/scripts/herrumbre/__init__.py -> la raíz del repositorio está tres carpetas más arriba.
RAIZ_REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
ARTE = os.path.join(RAIZ_REPO, "arte")
BIBLIOTECA = os.path.join(ARTE, "blender", "biblioteca", "herrumbre.blend")
TOKENS = os.path.join(RAIZ_REPO, "app", "src", "lib", "tema", "tokens.toml")

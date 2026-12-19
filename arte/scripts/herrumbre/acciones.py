# -*- coding: utf-8 -*-
"""
Las animaciones que pide una receta con `secuencia = { accion = "..." }`.

Cada acción recibe el progreso ya pasado por la curva de la receta (de 0 a 1) y el tiempo lineal
(de 0 a 1) y deja la escena en ese instante. Se calcula en el guion, no con fotogramas clave,
para que la curva sea exactamente la `cubic-bezier` del CSS (ver `curva.py`).
"""
import math

import bpy


def apertura(progreso, t):
    """La puerta gira 105° sobre la bisagra y la luz de dentro sube de 0 a su potencia.

    La luz llega a su potencia al 62 % del tiempo y se queda: un único fundido hacia más cálido,
    sin transiciones opuestas que formen un destello (P13, seguridad fotosensible)."""
    pivote = bpy.data.objects["pivote_bisagra"]
    pivote.rotation_euler = (0.0, 0.0, math.radians(-105.0 * progreso))
    dentro = bpy.data.objects.get("luz_dentro")
    if dentro is not None:
        dentro.data.energy = float(dentro.get("potencia_abierta", 55.0)) * min(1.0, t * 1.6)


ACCIONES = {"apertura": apertura}

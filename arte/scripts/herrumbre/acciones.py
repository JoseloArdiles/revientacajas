# -*- coding: utf-8 -*-
"""
Las animaciones que pide una receta con `secuencia = { accion = "..." }`.

Cada acción recibe el progreso ya pasado por la curva de la receta (de 0 a 1) y el tiempo lineal
(de 0 a 1), deja la escena en ese instante y devuelve los grados que ha girado la puerta. Se calcula
en el guion, no con fotogramas clave, para que la curva sea exactamente la `cubic-bezier` del CSS
(ver `curva.py`).
"""
import math

import bpy

# La parte del tiempo que tarda en girar la manivela, en las cajas que la mueven.
GIRO_DE_LA_MANIVELA = 0.3


def apertura(progreso, t):
    """La puerta gira 105° sobre la bisagra y la luz de dentro sube de 0 a su potencia. Si la caja tiene
    `pivote_manivela`, además gira la manivela al principio.

    La luz llega a su potencia al 62 % del tiempo y se queda: un único fundido hacia más cálido,
    sin transiciones opuestas que formen un destello (P13, seguridad fotosensible)."""
    grados = 105.0 * progreso
    bpy.data.objects["pivote_bisagra"].rotation_euler = (0.0, 0.0, math.radians(-grados))
    manivela = bpy.data.objects.get("pivote_manivela")
    if manivela is not None:
        # Mientras la puerta apenas se ha movido, se gira lo que la abre. Frena al llegar, sin pasarse.
        falta = 1.0 - min(1.0, t / GIRO_DE_LA_MANIVELA)
        manivela.rotation_euler = (0.0, math.radians(manivela["grados"] * (1.0 - falta * falta)), 0.0)
    dentro = bpy.data.objects.get("luz_dentro")
    if dentro is not None:
        dentro.data.energy = float(dentro.get("potencia_abierta", 55.0)) * min(1.0, t * 1.6)
    return grados


ACCIONES = {"apertura": apertura}

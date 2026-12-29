# -*- coding: utf-8 -*-
"""
Construye la hucha de Ferrán y Cía.: `arte/blender/cajas/hucha.blend` (ART-T03 y la fuente de ART-S02).

Es una caja pequeña de esquinas redondas, con su asa, una moneda a medio entrar en la ranura de arriba y un
tirador que baja para abrir. Los materiales, las luces, el dial y la cámara son los de la caja fuerte; lo que
comparten las cajas está en `herrumbre/cajas.py`. La renderiza la receta `arte/recetas/hucha.toml`.

Uso (desde la raíz del repositorio, después de construir la biblioteca):

  "C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe" -b --factory-startup \
      --python-exit-code 1 --python arte/scripts/construir_hucha.py
"""
import math
import os
import sys

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from herrumbre.cajas import Caja, cuerpo_hueco, patas  # noqa: E402

hucha = Caja("hucha")
m = hucha.mat

# ---- Medidas -----------------------------------------------------------------------------------------------
ANCHO, ALTO, FONDO = 1.06, 0.88, 0.80
Z = 0.82                        # el centro, a la altura a la que apuntan las luces
ARRIBA = Z + ALTO / 2
Y_FRENTE = -FONDO / 2
H_ANCHO, H_ALTO = 0.82, 0.64    # el hueco de la puerta
P_ANCHO, P_ALTO, P_GRUESO = 0.775, 0.62, 0.07
X = -H_ANCHO / 2 + 0.008 + P_ANCHO / 2   # el centro de la puerta: la junta ancha es la de los pestillos
Y_PUERTA = Y_FRENTE - 0.010
Y_PANEL = Y_PUERTA - 0.014

# ---- El cuerpo ---------------------------------------------------------------------------------------------
cuerpo_hueco(hucha, ANCHO, ALTO, FONDO, 0.125, Z, (H_ANCHO, H_ALTO, 0.035, 0.0, Z), Y_FRENTE, P_GRUESO, canto=0.05)
hucha.filete("filete_cuerpo", ANCHO - 0.105, ALTO - 0.105, 0.075, Y_FRENTE, 0.0036, hucha.caja, cz=Z)
hucha.filete("filete_cuerpo_fino", ANCHO - 0.135, ALTO - 0.135, 0.060, Y_FRENTE, 0.0016, hucha.caja, cz=Z)
patas(hucha, 0.385, 0.27, Z - ALTO / 2 - 0.075, 0.062, 0.085)

# El asa: un arco de latón entre dos rosetas.
X_ASA, SUBE, CODO, Y_ASA = 0.215, 0.185, 0.095, 0.10
arco = [(-X_ASA, Y_ASA, ARRIBA - 0.02)]
for sx, desde in ((-1, 180), (1, 90)):
    for i in range(13):
        a = math.radians(desde - 90 * i / 12)
        arco.append((sx * (X_ASA - CODO) + CODO * math.cos(a), Y_ASA, ARRIBA + SUBE - CODO + CODO * math.sin(a)))
arco.append((X_ASA, Y_ASA, ARRIBA - 0.02))
hucha.tubo("asa", arco, 0.022, m["laton_pulido"], hucha.caja)
for sx in (-1, 1):
    hucha.torno(f"roseta_{sx}", [(0.050, -0.01), (0.050, 0.010), (0.044, 0.018), (0.032, 0.022), (0.028, 0.034)],
                (sx * X_ASA, Y_ASA, ARRIBA), m["laton_cepillado"], hucha.caja, eje="Z", lados=64)

# La ranura, y la moneda a medio entrar.
hucha.plancha("ranura", 0.25, 0.052, 0.012, -0.075, 0.15, m["laton_cepillado"], hucha.caja, 0.008, 0.0, ARRIBA + 0.014)
# Está algo vencida hacia atrás y hacia la farola: de frente no reflejaría nada y saldría negra. El aro y la cifra,
# pulidos, se quedan oscuros y se leen.
moneda = [hucha.torno("moneda", [(0.074, 0), (0.079, 0.003), (0.079, 0.013), (0.076, 0.016), (0.069, 0.016), (0.067, 0.012), (0.0, 0.012)],
                      (0, 0.008, 0), m["laton_cepillado"], hucha.caja),
          hucha.tubo("moneda_aro", [(0.051 * math.cos(math.pi * i / 32), -0.004, 0.051 * math.sin(math.pi * i / 32)) for i in range(64)],
                     0.002, m["laton_pulido"], hucha.detalle, cerrado=True),
          hucha.texto("moneda_cifra", "1", 0.085, (0, -0.0045, 0.002), m["laton_pulido"], hucha.detalle, extrusion=0.0025)]
for pieza in moneda:
    pieza.location.z += ARRIBA + 0.074
    pieza.rotation_euler.x += math.radians(-3.5)
    pieza.rotation_euler.z += math.radians(-4.5)

# ---- Lo que guarda: pilas de monedas ------------------------------------------------------------------------
SUELO = Z - H_ALTO / 2 - 0.015
for n, (x, y, cuantas, material) in enumerate([
        (-0.17, 0.10, 6, "laton_cepillado"), (-0.045, 0.00, 11, "laton_cepillado"), (0.075, 0.13, 15, "laton_cepillado"),
        (0.170, -0.03, 8, "laton_cepillado"), (0.300, 0.08, 12, "pan_de_oro")]):
    for i in range(cuantas):
        # Ninguna pila de verdad está derecha: cada moneda se corre un poco, siempre lo mismo.
        dx, dy = 0.0035 * math.sin(i * 2.4 + n), 0.0035 * math.cos(i * 1.7 + n)
        hucha.torno(f"moneda_{n}_{i}", [(0.050, 0.0), (0.056, 0.003), (0.056, 0.016), (0.052, 0.019), (0.046, 0.0175), (0, 0.0175)],
                    (x + dx, y + dy, SUELO + i * 0.019), m[material], hucha.interior, eje="Z", lados=48)

# ---- La puerta ------------------------------------------------------------------------------------------------
puerta = hucha.puerta
hucha.poner_bisagra(-H_ANCHO / 2 - 0.012, Y_PUERTA - 0.008, (Z + 0.19, Z - 0.19), largo=0.13, radio=0.022)
hucha.plancha("puerta", P_ANCHO, P_ALTO, 0.030, Y_PUERTA, P_GRUESO, m["esmalte_verde"], puerta, 0.014, X, Z)
hucha.plancha("panel_relieve", P_ANCHO - 0.105, P_ALTO - 0.105, 0.022, Y_PANEL, 0.02, m["esmalte_verde"], puerta, 0.009, X, Z)
hucha.filete("filete_puerta", P_ANCHO - 0.165, P_ALTO - 0.165, 0.034, Y_PANEL, 0.0034, puerta, X, Z, hacia_dentro=True)
hucha.filete("filete_puerta_fino", P_ANCHO - 0.195, P_ALTO - 0.195, 0.034, Y_PANEL, 0.0015, puerta, X, Z, hacia_dentro=True)
for dz in (0.20, 0.0, -0.20):  # las puntas de los pestillos, metidas en el canto
    hucha.torno(f"pestillo_{dz}", [(0.024, -0.01), (0.024, 0.0), (0.022, 0.0015), (0, 0.0015)],
                (X + P_ANCHO / 2, Y_PUERTA + P_GRUESO / 2, Z + dz), m["laton_pulido"], puerta, eje="X", lados=48)
hucha.plancha("contrapuerta", P_ANCHO - 0.10, P_ALTO - 0.10, 0.022, Y_PUERTA + P_GRUESO - 0.004, 0.014, m["laton_cepillado"], puerta, 0.004, X, Z)

hucha.poner_placa(Z + 0.162, 0.31, 0.060, Y_PANEL, 0.032, x=X)
hucha.poner_dial(X, Z - 0.045, 0.138, Y_PANEL)
hucha.poner_bocallave(X - 0.222, Z - 0.045, Y_PANEL, 0.82)

# El tirador: cuelga, y para abrir se levanta hacia fuera.
X_TIRADOR, Z_TIRADOR, LARGO = X + 0.222, Z + 0.015, 0.125
Y_TIRADOR = Y_PANEL - 0.036
hucha.disco("tirador_escudo", 0.037, Y_PANEL - 0.010, 0.012, X_TIRADOR, Z_TIRADOR, m["laton_cepillado"], puerta, lados=64)
antes = len(hucha.de_la_puerta)
hucha.torno("tirador_cubo", [(0.020, 0), (0.020, 0.024), (0.027, 0.028), (0.027, 0.044), (0.020, 0.052), (0.0, 0.055)],
            (X_TIRADOR, Y_PANEL - 0.008, Z_TIRADOR), m["laton_pulido"], puerta, lados=64)
hucha.tubo("tirador_brazo", [(X_TIRADOR, Y_TIRADOR, Z_TIRADOR), (X_TIRADOR, Y_TIRADOR, Z_TIRADOR - LARGO)], 0.0125, m["laton_pulido"], puerta)
hucha.bola("tirador_bola", 0.0235, (X_TIRADOR, Y_TIRADOR, Z_TIRADOR - LARGO), m["laton_pulido"], puerta)
hucha.con_la_manivela(*hucha.de_la_puerta[antes:])
hucha.ancla("manivela", (X_TIRADOR, Y_PANEL, Z_TIRADOR), LARGO + 0.024)

hucha.anclar_junta(H_ANCHO / 2 - 0.0185, 0.037, (Z + 0.20, Z, Z - 0.20), 0.052)
hucha.terminar(alto_en_pixeles=880, z_centro=0.885, manivela=(X_TIRADOR, Y_TIRADOR, Z_TIRADOR), grados=-68,
               luz=(0.05, -0.24, Z + H_ALTO / 2 - 0.02), hacia=(0.05, 0.12, SUELO + 0.05), tam_luz=0.3, potencia=0.4)

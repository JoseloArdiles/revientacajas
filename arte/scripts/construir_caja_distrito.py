# -*- coding: utf-8 -*-
"""
Construye la caja del distrito de Ferrán y Cía.: `arte/blender/cajas/caja_distrito.blend` (ART-T03), la que se abre
al terminar cada parada.

Es la caja fuerte de las grandes ocasiones: con cornisa, zócalo y un remate con su estrella, y un volante de cinco
brazos en vez de manivela. Los materiales, las luces, el dial y la cámara son los de la caja fuerte; lo que comparten
las cajas está en `herrumbre/cajas.py`. La renderiza la receta `arte/recetas/caja-distrito.toml`.

Uso (desde la raíz del repositorio, después de construir la biblioteca):

  "C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe" -b --factory-startup \
      --python-exit-code 1 --python arte/scripts/construir_caja_distrito.py
"""
import math
import os
import sys

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bmesh  # noqa: E402

from herrumbre.cajas import Caja, contorno_redondeado, cuerpo_hueco, patas  # noqa: E402

caja = Caja("caja_distrito")
m = caja.mat

# ---- Medidas -----------------------------------------------------------------------------------------------
ANCHO, ALTO, FONDO = 1.10, 1.26, 0.90
Z = 0.755
ABAJO, ARRIBA = Z - ALTO / 2, Z + ALTO / 2
Y_FRENTE = -FONDO / 2
H_ANCHO, H_ALTO = 0.83, 1.04    # el hueco de la puerta
P_ANCHO, P_ALTO, P_GRUESO = 0.785, 1.02, 0.09
X = -H_ANCHO / 2 + 0.008 + P_ANCHO / 2   # el centro de la puerta: la junta ancha es la de los pestillos
Y_PUERTA = Y_FRENTE - 0.012
Y_PANEL = Y_PUERTA - 0.016


def con_bisel(ob, ancho, segmentos=3):
    md = ob.modifiers.new("bisel", "BEVEL")
    md.width = ancho
    md.segments = segmentos
    md.limit_method = "ANGLE"
    md.angle_limit = math.radians(40)
    ob.modifiers.move(1, 0)  # antes que las normales
    return ob


def moldura(nombre, perfil):
    """Una moldura alrededor del cuerpo: `perfil` es una lista de (lo que vuela, altura, material del tramo)."""
    bm = bmesh.new()
    filas = [([bm.verts.new((x, y, z)) for x, y in contorno_redondeado(ANCHO + 2 * vuelo, FONDO + 2 * vuelo, 0.035)], material)
             for vuelo, z, material in perfil]
    for (a, material), (b, _) in zip(filas, filas[1:]):
        n = len(a)
        for i in range(n):
            bm.faces.new([a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]]).material_index = material
    bm.faces.new(filas[0][0])
    bm.faces.new(filas[-1][0])
    return caja.malla(nombre, bm, [m["esmalte_verde"], m["laton_cepillado"]], caja.caja)


def cuarto(vuelo_a, z_a, vuelo_b, z_b, material=0, pasos=6):
    """Un cuarto de bocel entre dos puntos del perfil."""
    return [(vuelo_a + (vuelo_b - vuelo_a) * math.sin(math.pi / 2 * i / pasos), z_a + (z_b - z_a) * (1 - math.cos(math.pi / 2 * i / pasos)), material)
            for i in range(pasos + 1)]


# ---- El cuerpo ---------------------------------------------------------------------------------------------
cuerpo_hueco(caja, ANCHO, ALTO, FONDO, 0.035, Z, (H_ANCHO, H_ALTO, 0.030, 0.0, Z), Y_FRENTE, P_GRUESO, canto=0.022)
# El zócalo y la cornisa, con su cordón de latón.
moldura("zocalo", [(0.030, ABAJO - 0.055, 0), (0.052, ABAJO - 0.050, 0), (0.055, ABAJO - 0.040, 0), (0.055, ABAJO - 0.020, 0),
                   (0.050, ABAJO - 0.014, 1), (0.046, ABAJO - 0.006, 0), *reversed(cuarto(0.004, ABAJO + 0.030, 0.040, ABAJO - 0.004))])
moldura("cornisa", [*cuarto(0.004, ARRIBA - 0.030, 0.040, ARRIBA + 0.004), (0.046, ARRIBA + 0.006, 1), (0.050, ARRIBA + 0.014, 0),
                    (0.055, ARRIBA + 0.020, 0), (0.055, ARRIBA + 0.042, 0), (0.050, ARRIBA + 0.050, 0), (0.030, ARRIBA + 0.055, 0)])
patas(caja, 0.44, 0.33, ABAJO - 0.145, 0.066, 0.095)

# Los remaches del marco (sin contorno: serían manchas de tinta) y el cordón que rodea el hueco.
Z_MARCO, X_MARCO = (H_ALTO + ALTO) / 4 - 0.004, (H_ANCHO + ANCHO) / 4 + 0.006
for i in range(8):
    for s in (-1, 1):
        caja.bola(f"remache_h_{i}_{s}", 0.0105, (-0.455 + 0.13 * i, Y_FRENTE - 0.001, Z + s * Z_MARCO), m["laton_cepillado"], caja.detalle, (1, 0.55, 1))
for i in range(9):
    for s in (-1, 1):
        caja.bola(f"remache_v_{i}_{s}", 0.0105, (s * X_MARCO, Y_FRENTE - 0.001, Z - 0.46 + 0.115 * i), m["laton_cepillado"], caja.detalle, (1, 0.55, 1))
caja.filete("filete_hueco", H_ANCHO + 0.046, H_ALTO + 0.046, 0.045, Y_FRENTE, 0.0040, caja.caja, cz=Z)

# El remate: una curva de hombros con su filete, y en el centro, el medallón de la estrella.
Z_REMATE = ARRIBA + 0.050


def hombros(ancho, alto, encoge=0.0, pasos=24):
    """La silueta de arriba, de derecha a izquierda: sube en S hasta el centro."""
    puntos = []
    for i in range(pasos + 1):
        t = i / pasos
        s = t * t * (3 - 2 * t)
        puntos.append(((ancho - encoge * 1.6) * (1 - t) ** 1.0, Z_REMATE + encoge * 0.55 + (alto - encoge * 1.35) * (s ** 0.8)))
    return puntos + [(-x, z) for x, z in reversed(puntos[:-1])]


silueta = hombros(0.41, 0.172)
bm = bmesh.new()
delante, detras = [[bm.verts.new((x, y, z)) for x, z in silueta] for y in (Y_FRENTE + 0.005, Y_FRENTE + 0.13)]
bm.faces.new(delante)
bm.faces.new(detras)
for i in range(len(silueta)):
    j = (i + 1) % len(silueta)
    bm.faces.new([delante[i], delante[j], detras[j], detras[i]])
con_bisel(caja.malla("remate", bm, m["esmalte_verde"], caja.caja), 0.012, 4)
for nombre, encoge, grosor in (("filete_remate", 0.028, 0.0034), ("filete_remate_fino", 0.042, 0.0015)):
    caja.tubo(nombre, [(x, Y_FRENTE + 0.005, z) for x, z in hombros(0.41, 0.172, encoge)], grosor, m["pan_de_oro"], caja.caja, cerrado=True)
Z_MEDALLON = Z_REMATE + 0.082
caja.torno("medallon", [(0.052, 0), (0.056, 0.004), (0.056, 0.014), (0.051, 0.019), (0.047, 0.019), (0.044, 0.013), (0, 0.013)],
           (0, Y_FRENTE + 0.006, Z_MEDALLON), m["laton_cepillado"], caja.caja)
bm = bmesh.new()
puntas = [((0.037 if i % 2 == 0 else 0.0155) * math.sin(math.pi * i / 5), (0.037 if i % 2 == 0 else 0.0155) * math.cos(math.pi * i / 5)) for i in range(10)]
centro = bm.verts.new((0, Y_FRENTE - 0.016, Z_MEDALLON))
borde = [bm.verts.new((x, Y_FRENTE - 0.0065, Z_MEDALLON + z)) for x, z in puntas]
for i in range(10):  # cada punta con su arista, como las estrellas talladas
    bm.faces.new([centro, borde[i], borde[(i + 1) % 10]])
bm.faces.new(borde)
caja.malla("estrella", bm, m["laton_pulido"], caja.detalle, angulo=5)

# ---- Lo que guarda: una pirámide de lingotes y, debajo, dos cajones --------------------------------------------
Z_BALDA = Z - 0.035
Y_DENTRO = Y_FRENTE + 0.17
caja.plancha("balda", H_ANCHO + 0.02, 0.026, 0.004, Y_DENTRO - 0.02, 0.50, m["nogal"], caja.interior, 0.004, 0.0, Z_BALDA)
caja.plancha("mueble", H_ANCHO + 0.02, 0.50, 0.004, Y_DENTRO + 0.012, 0.03, m["nogal"], caja.interior, 0.004, 0.0, Z_BALDA - 0.26)
for i, dz in enumerate((0.132, 0.345)):
    z = Z_BALDA - dz
    caja.plancha(f"cajon_{i}", 0.62, 0.185, 0.012, Y_DENTRO - 0.004, 0.02, m["esmalte_verde"], caja.interior, 0.008, 0.045, z)
    caja.filete(f"filete_cajon_{i}", 0.575, 0.140, 0.016, Y_DENTRO - 0.004, 0.0018, caja.interior, 0.045, z)
    caja.torno(f"tirador_cajon_{i}", [(0.010, 0), (0.010, 0.012), (0.019, 0.018), (0.021, 0.026), (0.016, 0.033), (0, 0.035)],
               (0.045, Y_DENTRO - 0.004, z), m["laton_pulido"], caja.interior, lados=48)
for fila, cuantos in enumerate((3, 2, 1)):
    for i in range(cuantos):
        x = 0.055 + (i - (cuantos - 1) / 2) * 0.172
        z = Z_BALDA + 0.013 + fila * 0.0585
        bm = bmesh.new()
        abajo, arriba = [[bm.verts.new((x + sx * a, Y_DENTRO + 0.17 + sy * l, z + h)) for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1))]
                         for a, l, h in ((0.081, 0.150, 0.0), (0.060, 0.128, 0.058))]
        bm.faces.new(abajo)
        bm.faces.new(arriba)
        for j in range(4):
            bm.faces.new([abajo[j], abajo[(j + 1) % 4], arriba[(j + 1) % 4], arriba[j]])
        con_bisel(caja.malla(f"lingote_{fila}_{i}", bm, m["pan_de_oro"], caja.interior), 0.006)

# ---- La puerta ------------------------------------------------------------------------------------------------
puerta = caja.puerta
caja.poner_bisagra(-H_ANCHO / 2 - 0.014, Y_PUERTA - 0.010, (Z + 0.33, Z - 0.33), largo=0.19, radio=0.026)
caja.plancha("puerta", P_ANCHO, P_ALTO, 0.026, Y_PUERTA, P_GRUESO, m["esmalte_verde"], puerta, 0.014, X, Z)
caja.plancha("panel_relieve", P_ANCHO - 0.115, P_ALTO - 0.115, 0.020, Y_PANEL, 0.022, m["esmalte_verde"], puerta, 0.010, X, Z)
caja.filete("filete_puerta", P_ANCHO - 0.180, P_ALTO - 0.180, 0.045, Y_PANEL, 0.0036, puerta, X, Z, hacia_dentro=True)
caja.filete("filete_puerta_fino", P_ANCHO - 0.212, P_ALTO - 0.212, 0.045, Y_PANEL, 0.0016, puerta, X, Z, hacia_dentro=True)
for dz in (0.34, 0.0, -0.34):  # las puntas de los pestillos, metidas en el canto
    caja.torno(f"pestillo_{dz}", [(0.030, -0.01), (0.030, 0.0), (0.028, 0.0015), (0, 0.0015)],
               (X + P_ANCHO / 2, Y_PUERTA + P_GRUESO / 2, Z + dz), m["laton_pulido"], puerta, eje="X", lados=48)
caja.plancha("contrapuerta", P_ANCHO - 0.11, P_ALTO - 0.11, 0.020, Y_PUERTA + P_GRUESO - 0.004, 0.016, m["laton_cepillado"], puerta, 0.004, X, Z)

caja.poner_placa(Z + 0.347, 0.43, 0.096, Y_PANEL, 0.041, "HERRUMBRE", x=X)
caja.poner_dial(X, Z + 0.108, 0.172, Y_PANEL)
Z_VOLANTE = Z - 0.250
for sx in (-1, 1):
    caja.poner_bocallave(X + sx * 0.240, Z_VOLANTE, Y_PANEL, 0.80)

# El volante: cinco brazos, porque mueve cinco cerrojos a la vez. Para abrir gira de un brazo al siguiente.
Y_VOLANTE = Y_PANEL - 0.050
BRAZO, ARO = 0.137, 0.096
caja.torno("volante_base", [(0.052, 0), (0.052, 0.006), (0.040, 0.012), (0.024, 0.018), (0.024, 0.040)], (X, Y_PANEL, Z_VOLANTE),
           m["laton_cepillado"], puerta, lados=64)
antes = len(caja.de_la_puerta)
caja.torno("volante_cubo", [(0.030, 0.0), (0.034, 0.004), (0.034, 0.024), (0.028, 0.032), (0.016, 0.038), (0, 0.040)],
           (X, Y_VOLANTE + 0.014, Z_VOLANTE), m["laton_pulido"], puerta, lados=64)
caja.tubo("volante_aro", [(X + ARO * math.cos(math.pi * i / 48), Y_VOLANTE, Z_VOLANTE + ARO * math.sin(math.pi * i / 48)) for i in range(96)],
          0.0105, m["laton_cepillado"], puerta, cerrado=True)
for k in range(5):
    a = math.radians(90 + 72 * k)
    punta = (X + BRAZO * math.cos(a), Y_VOLANTE, Z_VOLANTE + BRAZO * math.sin(a))
    caja.tubo(f"volante_brazo_{k}", [(X, Y_VOLANTE, Z_VOLANTE), punta], 0.0095, m["laton_cepillado"], puerta)
    caja.bola(f"volante_bola_{k}", 0.0195, punta, m["laton_pulido"], puerta)
caja.con_la_manivela(*caja.de_la_puerta[antes:])
caja.ancla("manivela", (X, Y_PANEL, Z_VOLANTE), BRAZO + 0.020)

caja.anclar_junta(H_ANCHO / 2 - 0.0185, 0.037, (Z + 0.34, Z, Z - 0.34), 0.066)
caja.terminar(alto_en_pixeles=1200, z_centro=0.80, manivela=(X, Y_VOLANTE, Z_VOLANTE), grados=72,
              luz=(0.05, -0.27, Z + H_ALTO / 2 - 0.02), hacia=(0.05, 0.10, Z_BALDA), tam_luz=0.45, potencia=0.6)

# -*- coding: utf-8 -*-
"""
Construye la caja fuerte de Ferrán y Cía.: `arte/blender/cajas/caja_fuerte.blend` (ART-T02 y la
fuente de la apertura ART-S01).

La modela por guion (todo procedural, como la prueba de `docs/plan/arte/scripts/`), enlaza la
biblioteca de materiales y luces (`herrumbre.blend`, ver `construir_biblioteca.py`), pone las
cámaras, el contorno, la luz de dentro y los vacíos de los anclajes, y guarda el `.blend`. No
renderiza: eso lo hace `render_lote.py` con la receta `arte/recetas/caja-fuerte.toml`.

Uso (desde la raíz del repositorio, después de construir la biblioteca):

  "C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe" -b --factory-startup \
      --python-exit-code 1 --python arte/scripts/construir_caja_fuerte.py

Colecciones (plan 5.10.3):
  caja                          todo lo que lleva contorno (fuente del Line Art)
  caja/puerta                   piezas que cuelgan del vacío `pivote_bisagra`
  caja/puerta/dial              anillo, esfera, pomo, índice: se excluye para la capa «sin dial»
  caja/puerta/dial/dial_detalle marcas y números del dial (sin contorno)
  caja/interior                 balda, lingotes, cajón y `luz_dentro`: solo se ve al abrir
  detalle_sin_contorno          remaches, letras de la placa, bocallave
  escenario                     peana de nogal y fondo curvo: se excluye en las capas transparentes
  luz_noche, luz_dia            montajes de luz, enlazados de la biblioteca
  camaras, anclajes, contorno

Todas las medidas están en metros. La cara frontal de la caja mira hacia −Y.
"""
import math
import os
import sys

sys.dont_write_bytecode = True  # sin __pycache__ en el repositorio
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bmesh  # noqa: E402
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

from herrumbre import ARTE, TOKENS  # noqa: E402
from herrumbre import biblioteca, camaras, contorno, escena, luces  # noqa: E402
from herrumbre.tokens import Tokens  # noqa: E402

SALIDA = os.path.join(ARTE, "blender", "cajas", "caja_fuerte.blend")

bpy.ops.wm.read_factory_settings(use_empty=True)
esc = bpy.context.scene
esc.name = "caja_fuerte"
tok = Tokens.leer(TOKENS)


# ---------------------------------------------------------------------------
# Colecciones
# ---------------------------------------------------------------------------
def coleccion(nombre, padre=None):
    c = bpy.data.collections.new(nombre)
    (padre or esc.collection).children.link(c)
    return c


C_CAJA = coleccion("caja")
C_PUERTA = coleccion("puerta", C_CAJA)
C_DIAL = coleccion("dial", C_PUERTA)
C_DIAL_DETALLE = coleccion("dial_detalle", C_DIAL)
C_DIAL_DETALLE.lineart_usage = "EXCLUDE"  # el Line Art los convertiría en manchas de tinta
C_INTERIOR = coleccion("interior", C_CAJA)
C_DETALLE = coleccion("detalle_sin_contorno")
C_ESCENARIO = coleccion("escenario")
C_CAMARAS = coleccion("camaras")
C_ANCLAJES = coleccion("anclajes")
C_CONTORNO = coleccion("contorno")


def enlazar(ob, col):
    for c in list(ob.users_collection):
        c.objects.unlink(ob)
    col.objects.link(ob)
    return ob


# ---------------------------------------------------------------------------
# Biblioteca enlazada: materiales, montajes de luz y mundos
# ---------------------------------------------------------------------------
mats, montajes, mundos = biblioteca.enlazar()
for col in montajes.values():
    esc.collection.children.link(col)
MAT = {
    "esmalte": mats["esmalte_verde"],
    "esmalte_interior": mats["esmalte_interior"],
    "laton": mats["laton_cepillado"],
    "laton_pulido": mats["laton_pulido"],
    "pan_de_oro": mats["pan_de_oro"],
    "marfil": mats["marfil_esfera"],
    "tinta": mats["tinta"],
    "granate": mats["granate_esmalte"],
    "nogal": mats["nogal"],
    "fondo": mats["fondo_curvo_noche"],
    "suelo": mats["suelo_noche"],
}


# ---------------------------------------------------------------------------
# Utilidades de modelado
# ---------------------------------------------------------------------------
def suavizar(ob, angulo=35):
    bpy.context.view_layer.objects.active = ob
    for o in bpy.context.selected_objects:
        o.select_set(False)
    ob.select_set(True)
    try:
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(angulo))
    except Exception:
        bpy.ops.object.shade_smooth()


def bisel(ob, ancho, segmentos=4, angulo=40):
    md = ob.modifiers.new("bisel", "BEVEL")
    md.width = ancho
    md.segments = segmentos
    md.limit_method = "ANGLE"
    md.angle_limit = math.radians(angulo)
    md.harden_normals = True
    return md


def caja(nombre, tam, pos, mat, ancho_bisel=0.01, col=C_CAJA, segmentos=4):
    bpy.ops.mesh.primitive_cube_add(size=1, location=pos)
    ob = bpy.context.object
    ob.name = nombre
    ob.scale = tam
    bpy.ops.object.transform_apply(scale=True)
    if ancho_bisel > 0:
        bisel(ob, ancho_bisel, segmentos)
    ob.data.materials.append(mat)
    suavizar(ob)
    return enlazar(ob, col)


def cilindro(nombre, r, prof, pos, mat, eje="Y", lados=96, ancho_bisel=0.004, col=C_CAJA):
    rot = {"Y": (math.radians(90), 0, 0), "Z": (0, 0, 0), "X": (0, math.radians(90), 0)}[eje]
    bpy.ops.mesh.primitive_cylinder_add(vertices=lados, radius=r, depth=prof, location=pos, rotation=rot)
    ob = bpy.context.object
    ob.name = nombre
    if ancho_bisel > 0:
        bisel(ob, min(ancho_bisel, prof / 3), 3)
    ob.data.materials.append(mat)
    suavizar(ob, 50)
    return enlazar(ob, col)


def esfera(nombre, r, pos, mat, escala=(1, 1, 1), col=C_CAJA):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16, radius=r, location=pos)
    ob = bpy.context.object
    ob.name = nombre
    ob.scale = escala
    ob.data.materials.append(mat)
    bpy.ops.object.shade_smooth()
    return enlazar(ob, col)


def rect_redondeado(nombre, ancho, alto, radio, pos, grosor, mat, rot_z=0.0, col=C_CAJA, pasos=10):
    """Filete pintado: curva cerrada con tubo de radio «grosor» en el plano XZ local."""
    pts = []
    cx, cz = ancho / 2 - radio, alto / 2 - radio
    for (sx, sz, a0) in [(1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)]:
        for i in range(pasos + 1):
            a = math.radians(a0 + 90 * i / pasos)
            pts.append((sx * cx + radio * math.cos(a), sz * cz + radio * math.sin(a)))
    cu = bpy.data.curves.new(nombre, "CURVE")
    cu.dimensions = "3D"
    cu.bevel_depth = grosor
    cu.bevel_resolution = 3
    sp = cu.splines.new("POLY")
    sp.points.add(len(pts) - 1)
    for i, (x, z) in enumerate(pts):
        sp.points[i].co = (x, 0.0, z, 1.0)
    sp.use_cyclic_u = True
    ob = bpy.data.objects.new(nombre, cu)
    ob.location = pos
    ob.rotation_euler = (0, 0, rot_z)
    cu.materials.append(mat)
    col.objects.link(ob)
    return ob


def fuente():
    """Besley (OFL) en negrita, la de las placas y los números del dial. Va dentro del `.blend`: así, para
    renderizar no hace falta la fuente, y si cambia, cambia la huella del `.blend` y toca otro render."""
    ruta = os.path.join(ARTE, "fuentes", "Besley-Bold.ttf")
    if not os.path.exists(ruta):
        raise SystemExit(f"falta {ruta}: la saca arte/scripts/besley.py de la fuente de la web")
    letra = bpy.data.fonts.load(ruta)
    letra.pack()
    return letra


FUENTE = fuente()


def texto(nombre, cuerpo, tam, pos, mat, rot_y=0.0, extrusion=0.0006, espaciado=1.0, col=C_DETALLE):
    cu = bpy.data.curves.new(nombre, "FONT")
    cu.body = cuerpo
    cu.font = FUENTE
    cu.size = tam
    cu.extrude = extrusion
    cu.align_x = "CENTER"
    cu.align_y = "CENTER"
    cu.space_character = espaciado
    ob = bpy.data.objects.new(nombre, cu)
    ob.location = pos
    ob.rotation_euler = (math.radians(90), rot_y, 0)  # mira hacia -Y; rot_y gira en el plano de la puerta
    cu.materials.append(mat)
    col.objects.link(ob)
    return ob


# ---------------------------------------------------------------------------
# Medidas principales
# ---------------------------------------------------------------------------
ANCHO, FONDO, ALTO = 1.10, 0.95, 1.40
Z0 = 0.15                      # la caja se apoya en sus patas
ZC = Z0 + ALTO / 2             # centro vertical (0,85)
Y_FRENTE = -FONDO / 2          # cara frontal del cuerpo (-0,475)
PARED = 0.11                   # grosor de la chapa: marco alrededor de la puerta
P_ANCHO, P_ALTO, P_GROSOR = ANCHO - 2 * PARED - 0.02, ALTO - 2 * PARED - 0.02, 0.09
Y_PUERTA = Y_FRENTE - 0.012    # la puerta sobresale 12 mm
Y_PANEL = Y_PUERTA - 0.016     # cara del panel en relieve
Z_DIAL = ZC + 0.13
BISAGRA = Vector((-P_ANCHO / 2 - 0.025, Y_PUERTA - 0.012, ZC))

# ---------------------------------------------------------------------------
# Cuerpo: caja hueca (cubo sin cara frontal + solidificar + biselar)
# ---------------------------------------------------------------------------
bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, ZC))
cuerpo = bpy.context.object
cuerpo.name = "cuerpo"
cuerpo.scale = (ANCHO, FONDO, ALTO)
bpy.ops.object.transform_apply(scale=True)
bm = bmesh.new()
bm.from_mesh(cuerpo.data)
frontal = [f for f in bm.faces if f.normal.y < -0.9]
bmesh.ops.delete(bm, geom=frontal, context="FACES")
bm.to_mesh(cuerpo.data)
bm.free()
cuerpo.data.materials.append(MAT["esmalte"])           # 0: exterior
cuerpo.data.materials.append(MAT["esmalte_interior"])  # 1: interior
cuerpo.data.materials.append(MAT["esmalte"])           # 2: canto del marco
sol = cuerpo.modifiers.new("chapa", "SOLIDIFY")
sol.thickness = PARED
sol.offset = -1
sol.material_offset = 1
sol.material_offset_rim = 2
sol.use_even_offset = True
bc = bisel(cuerpo, 0.045, 6, 35)
suavizar(cuerpo)
enlazar(cuerpo, C_CAJA)

# Remaches del marco (sin contorno: serían manchas de tinta)
for x in (-1, 1):
    n = 10
    for i in range(n):
        z = Z0 + 0.16 + i * (ALTO - 0.32) / (n - 1)
        if x < 0 and (abs(z - (ZC + 0.40)) < 0.12 or abs(z - (ZC - 0.40)) < 0.12):
            continue  # hueco para las bisagras
        esfera(f"remache_{x}_{i}", 0.010, (x * (ANCHO / 2 - PARED / 2), Y_FRENTE - 0.002, z),
               MAT["laton"], (1, 0.55, 1), C_DETALLE)
for z in (Z0 + PARED / 2, Z0 + ALTO - PARED / 2):
    for i in range(7):
        x = -0.36 + i * 0.12
        esfera(f"remache_h_{z:.2f}_{i}", 0.010, (x, Y_FRENTE - 0.002, z), MAT["laton"], (1, 0.55, 1), C_DETALLE)

# Filete pintado en el costado derecho (visible en la vista 3/4)
rect_redondeado("filete_costado", FONDO - 0.20, ALTO - 0.24, 0.05, (ANCHO / 2 + 0.001, 0, ZC),
                0.0026, MAT["pan_de_oro"], rot_z=math.radians(90))
rect_redondeado("filete_costado_fino", FONDO - 0.25, ALTO - 0.29, 0.035, (ANCHO / 2 + 0.001, 0, ZC),
                0.0011, MAT["pan_de_oro"], rot_z=math.radians(90))

# Patas de latón
for sx in (-1, 1):
    for sy in (-1, 1):
        esfera(f"pata_{sx}_{sy}", 0.055, (sx * 0.46, sy * 0.36, 0.11), MAT["laton"], (1, 1, 0.75))

# Bisagras (fijas al cuerpo)
for dz in (0.40, -0.40):
    cilindro(f"bisagra_{dz}", 0.026, 0.17, (BISAGRA.x, BISAGRA.y, ZC + dz), MAT["laton"], eje="Z", lados=48)
    for s in (1, -1):
        esfera(f"bisagra_remate_{dz}_{s}", 0.019, (BISAGRA.x, BISAGRA.y, ZC + dz + s * 0.093), MAT["laton_pulido"])

# ---------------------------------------------------------------------------
# Interior (solo se ve en la apertura)
# ---------------------------------------------------------------------------
Y_INT = Y_FRENTE + 0.10
caja("balda", (ANCHO - 2 * PARED - 0.01, FONDO - PARED - 0.12, 0.025), (0, 0.02, ZC - 0.02), MAT["nogal"], 0.004, C_INTERIOR)
for i, (x, z, rz) in enumerate([(-0.14, 0.0, 4), (0.02, 0.0, -3), (-0.06, 0.055, 2)]):
    ob = caja(f"lingote_{i}", (0.15, 0.30, 0.05), (x, -0.02, ZC + 0.02 + z), MAT["pan_de_oro"], 0.008, C_INTERIOR)
    ob.rotation_euler = (0, 0, math.radians(rz))
caja("cajon", (0.50, 0.02, 0.16), (0, Y_INT - 0.02, ZC - 0.30), MAT["esmalte"], 0.006, C_INTERIOR)
cilindro("tirador_cajon", 0.012, 0.03, (0, Y_INT - 0.045, ZC - 0.30), MAT["laton_pulido"], eje="Y", lados=32, col=C_INTERIOR)

# ---------------------------------------------------------------------------
# Puerta (todo cuelga del pivote de la bisagra)
# ---------------------------------------------------------------------------
pivote = bpy.data.objects.new("pivote_bisagra", None)
pivote.location = BISAGRA
C_PUERTA.objects.link(pivote)
piezas_puerta = []


def de_la_puerta(ob):
    piezas_puerta.append(ob)
    return ob


de_la_puerta(caja("puerta", (P_ANCHO, P_GROSOR, P_ALTO), (0, Y_PUERTA + P_GROSOR / 2, ZC), MAT["esmalte"], 0.014, C_PUERTA))
de_la_puerta(caja("panel_relieve", (P_ANCHO - 0.14, 0.016, P_ALTO - 0.14), (0, Y_PUERTA - 0.008, ZC), MAT["esmalte"], 0.008, C_PUERTA))
# Filete doble de pan de oro (§4.7: línea gruesa de oro + línea fina)
de_la_puerta(rect_redondeado("filete_puerta", P_ANCHO - 0.20, P_ALTO - 0.20, 0.045, (0, Y_PANEL, ZC), 0.0032, MAT["pan_de_oro"], col=C_PUERTA))
de_la_puerta(rect_redondeado("filete_puerta_fino", P_ANCHO - 0.245, P_ALTO - 0.245, 0.03, (0, Y_PANEL, ZC), 0.0013, MAT["pan_de_oro"], col=C_PUERTA))
# Pestillos (ya retirados: asoman 15 mm por el canto libre)
for dz in (0.36, 0.0, -0.36):
    de_la_puerta(cilindro(f"pestillo_{dz}", 0.03, 0.05, (P_ANCHO / 2 - 0.0245, Y_PUERTA + 0.045, ZC + dz), MAT["laton_pulido"], eje="X", lados=48, col=C_PUERTA))
# Contrapuerta (cara interior de la puerta, se ve al abrir)
de_la_puerta(caja("contrapuerta", (P_ANCHO - 0.12, 0.012, P_ALTO - 0.12), (0, Y_PUERTA + P_GROSOR + 0.006, ZC), MAT["laton"], 0.004, C_PUERTA))

# Placa del fabricante (la única placa con mayúsculas espaciadas: es diegética)
Z_PLACA = ZC + P_ALTO / 2 - 0.205
placa = de_la_puerta(caja("placa", (0.36, 0.010, 0.092), (0, Y_PANEL - 0.005, Z_PLACA), MAT["laton"], 0.003, C_PUERTA, 2))
for sx in (-1, 1):
    de_la_puerta(esfera(f"tornillo_placa_{sx}", 0.0075, (sx * 0.158, Y_PANEL - 0.0105, Z_PLACA), MAT["laton_pulido"], (1, 0.5, 1), C_PUERTA))
de_la_puerta(texto("placa_texto", "FERRÁN Y CÍA.", 0.034, (0, Y_PANEL - 0.0104, Z_PLACA + 0.012), MAT["tinta"], espaciado=1.12))
de_la_puerta(texto("placa_ciudad", "HERRUMBRE", 0.019, (0, Y_PANEL - 0.0104, Z_PLACA - 0.024), MAT["tinta"], espaciado=1.35))

# Dial ---------------------------------------------------------------------
Y_ANILLO = Y_PANEL - 0.010
de_la_puerta(cilindro("dial_anillo_fijo", 0.188, 0.020, (0, Y_ANILLO, Z_DIAL), MAT["laton"], lados=128, col=C_DIAL))
# Índice de granate esmaltado a las 12
bm = bmesh.new()
y_idx = Y_ANILLO - 0.0106
v = [bm.verts.new(p) for p in [(-0.011, y_idx, Z_DIAL + 0.184), (0.011, y_idx, Z_DIAL + 0.184), (0.0, y_idx, Z_DIAL + 0.162)]]
bm.faces.new(v)
me = bpy.data.meshes.new("dial_indice")
bm.to_mesh(me)
bm.free()
indice = bpy.data.objects.new("dial_indice", me)
me.materials.append(MAT["granate"])
mod = indice.modifiers.new("grosor", "SOLIDIFY")
mod.thickness = 0.002
C_DIAL.objects.link(indice)
de_la_puerta(indice)

Y_ESFERA_C = Y_ANILLO - 0.010 - 0.015
de_la_puerta(cilindro("dial_esfera", 0.156, 0.030, (0, Y_ESFERA_C, Z_DIAL), MAT["marfil"], lados=128, ancho_bisel=0.010, col=C_DIAL))
Y_CARA = Y_ESFERA_C - 0.015 - 0.0004

# Marcas: 100 divisiones, larga cada 10, media cada 5 (una sola malla, exacta)
bm = bmesh.new()
for i in range(100):
    a = 2 * math.pi * i / 100           # los números crecen en sentido antihorario visto de frente
    largo, ancho = (0.022, 0.0032) if i % 10 == 0 else ((0.015, 0.0025) if i % 5 == 0 else (0.009, 0.0019))
    r1, r0 = 0.141, 0.141 - largo
    ux, uz = -math.sin(a), math.cos(a)  # radial
    tx, tz = math.cos(a), math.sin(a)   # tangente
    pts = [(ux * r0 - tx * ancho / 2, uz * r0 - tz * ancho / 2), (ux * r0 + tx * ancho / 2, uz * r0 + tz * ancho / 2),
           (ux * r1 + tx * ancho / 2, uz * r1 + tz * ancho / 2), (ux * r1 - tx * ancho / 2, uz * r1 - tz * ancho / 2)]
    vs = [bm.verts.new((x, Y_CARA, Z_DIAL + z)) for x, z in pts]
    bm.faces.new(vs)
me = bpy.data.meshes.new("dial_marcas")
bm.to_mesh(me)
bm.free()
marcas = bpy.data.objects.new("dial_marcas", me)
me.materials.append(MAT["tinta"])
C_DIAL_DETALLE.objects.link(marcas)
de_la_puerta(marcas)
for n in range(0, 100, 10):
    a = 2 * math.pi * n / 100
    r = 0.104
    t = texto(f"dial_num_{n}", str(n), 0.025, (-math.sin(a) * r, Y_CARA - 0.0002, Z_DIAL + math.cos(a) * r), MAT["tinta"], rot_y=-a, extrusion=0.0003, col=C_DIAL_DETALLE)
    de_la_puerta(t)

# Pomo moleteado: anillo de vértices con radio alterno (estrías)
lados = 72
bm = bmesh.new()
anillos = []
for y in (Y_CARA - 0.002, Y_CARA - 0.048):
    anillo = []
    for i in range(lados * 2):
        a = math.pi * i / lados
        r = 0.064 if i % 2 == 0 else 0.0605
        anillo.append(bm.verts.new((r * math.cos(a), y, Z_DIAL + r * math.sin(a))))
    anillos.append(anillo)
n = len(anillos[0])
for i in range(n):
    bm.faces.new([anillos[0][i], anillos[0][(i + 1) % n], anillos[1][(i + 1) % n], anillos[1][i]])
bm.faces.new(list(reversed(anillos[0])))
bm.faces.new(anillos[1])
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
me = bpy.data.meshes.new("dial_pomo")
bm.to_mesh(me)
bm.free()
pomo = bpy.data.objects.new("dial_pomo", me)
me.materials.append(MAT["laton"])
C_DIAL.objects.link(pomo)
bisel(pomo, 0.004, 2, 60)
de_la_puerta(pomo)
de_la_puerta(esfera("dial_pomo_tapa", 0.058, (0, Y_CARA - 0.048, Z_DIAL), MAT["laton_pulido"], (1, 0.32, 1), C_DIAL))

# Manivela de tres radios y bocallave -----------------------------------------
Z_MANIVELA = ZC - 0.25
X_MANIVELA = 0.17
Y_M = Y_PANEL - 0.025
de_la_puerta(cilindro("manivela_cubo", 0.042, 0.045, (X_MANIVELA, Y_PANEL - 0.022, Z_MANIVELA), MAT["laton"], lados=64, col=C_PUERTA))
de_la_puerta(esfera("manivela_tapa", 0.036, (X_MANIVELA, Y_PANEL - 0.045, Z_MANIVELA), MAT["laton_pulido"], (1, 0.45, 1), C_PUERTA))
for k in range(3):
    a = math.radians(90 + 120 * k)
    largo = 0.125
    cx, cz = X_MANIVELA + math.cos(a) * largo / 2, Z_MANIVELA + math.sin(a) * largo / 2
    rad = cilindro(f"manivela_radio_{k}", 0.0105, largo, (cx, Y_M - 0.012, cz), MAT["laton"], eje="Z", lados=32, ancho_bisel=0, col=C_PUERTA)
    rad.rotation_euler = (0, math.pi / 2 - a, 0)
    de_la_puerta(rad)
    de_la_puerta(esfera(f"manivela_bola_{k}", 0.022, (X_MANIVELA + math.cos(a) * largo, Y_M - 0.012, Z_MANIVELA + math.sin(a) * largo), MAT["laton_pulido"], col=C_PUERTA))

de_la_puerta(cilindro("bocallave_escudo", 0.046, 0.008, (-X_MANIVELA, Y_PANEL - 0.004, Z_MANIVELA), MAT["laton"], lados=64, col=C_PUERTA))
bm = bmesh.new()
y_b = Y_PANEL - 0.0095
circ = [bm.verts.new((-X_MANIVELA + 0.011 * math.cos(2 * math.pi * i / 32), y_b, Z_MANIVELA + 0.008 + 0.011 * math.sin(2 * math.pi * i / 32))) for i in range(32)]
bm.faces.new(circ)
tra = [bm.verts.new(p) for p in [(-X_MANIVELA - 0.006, y_b, Z_MANIVELA + 0.004), (-X_MANIVELA + 0.006, y_b, Z_MANIVELA + 0.004),
                                 (-X_MANIVELA + 0.010, y_b, Z_MANIVELA - 0.026), (-X_MANIVELA - 0.010, y_b, Z_MANIVELA - 0.026)]]
bm.faces.new(tra)
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
me = bpy.data.meshes.new("bocallave")
bm.to_mesh(me)
bm.free()
bocallave = bpy.data.objects.new("bocallave", me)
me.materials.append(MAT["tinta"])
C_DETALLE.objects.link(bocallave)
de_la_puerta(bocallave)

# Anclajes: vacíos que la receta proyecta a píxeles (herrumbre.anclajes). Cuelgan de la puerta.
def ancla(nombre, pos, radio):
    ob = bpy.data.objects.new(f"ancla_{nombre}", None)
    ob.empty_display_type = "CIRCLE"
    ob.empty_display_size = radio
    ob.rotation_euler = (math.radians(90), 0, 0)  # el círculo, en el plano de la cara (XZ)
    ob.location = pos
    ob["radio"] = radio
    C_ANCLAJES.objects.link(ob)
    return de_la_puerta(ob)


# El dial: centro del anillo fijo y su radio (lo que tapa el SVG). La manivela: hasta las bolas.
ancla("dial", (0, Y_ANILLO - 0.010, Z_DIAL), 0.188)
ancla("manivela", (X_MANIVELA, Y_PANEL - 0.045, Z_MANIVELA), 0.125 + 0.022)
ancla("placa", (0, Y_PANEL - 0.010, Z_PLACA), 0.18)

bpy.context.view_layer.update()
for ob in piezas_puerta:
    ob.parent = pivote
    ob.matrix_parent_inverse = pivote.matrix_world.inverted()

# ---------------------------------------------------------------------------
# Escenario: peana de nogal y fondo curvo (ciclorama)
# ---------------------------------------------------------------------------
caja("peana", (1.55, 1.30, 0.07), (0, 0.0, 0.035), MAT["nogal"], 0.012, C_ESCENARIO)
caja("peana_filete", (1.56, 1.31, 0.006), (0, 0.0, 0.066), MAT["pan_de_oro"], 0.002, C_ESCENARIO, 2)

bm = bmesh.new()
perfil = [(-8.0, 0.0)]
for i in range(17):
    a = math.radians(90 * i / 16)
    perfil.append((2.2 + 1.6 * math.sin(a), 1.6 - 1.6 * math.cos(a)))
perfil.append((3.8, 7.0))
filas = []
for x in (-9.0, 9.0):
    filas.append([bm.verts.new((x, y, z)) for y, z in perfil])
for i in range(len(perfil) - 1):
    bm.faces.new([filas[0][i], filas[1][i], filas[1][i + 1], filas[0][i + 1]])
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
me = bpy.data.meshes.new("fondo_curvo")
bm.to_mesh(me)
bm.free()
fondo = bpy.data.objects.new("fondo_curvo", me)
me.materials.append(MAT["fondo"])
me.materials.append(MAT["suelo"])
for p in me.polygons:
    p.material_index = 1 if p.center.z < 0.05 else 0
    p.use_smooth = True
C_ESCENARIO.objects.link(fondo)


# ---------------------------------------------------------------------------
# Luz que sale de dentro de la caja al abrirla (la anima `acciones.apertura`)
# ---------------------------------------------------------------------------
luces.luz("luz_dentro", "AREA", (0, -0.25, ZC + ALTO / 2 - PARED - 0.03), (0, 0.1, ZC - 0.3), 2200, 0.0,
          C_INTERIOR, tam=0.55)

# ---------------------------------------------------------------------------
# Cámaras
# ---------------------------------------------------------------------------
camaras.camara("cam_heroe", (1.95, -4.30, 1.50), (0.0, 0.0, 0.76), C_CAMARAS, lente=50, desplaz_x=-0.13)
# Más abierta que la de antes: en 1200 × 630 px caben la caja con su peana y, a la izquierda, el logo
# (`imagen_redes.py`).
camaras.camara("cam_redes", (1.95, -4.30, 1.50), (0.0, 0.0, 0.76), C_CAMARAS, lente=44, desplaz_x=-0.19)
# Centro en x = −0,07: deja sitio a la puerta abierta en la apertura.
camaras.camara("cam_frontal", (-0.07, -6.0, 0.80), (-0.07, 0.0, 0.80), C_CAMARAS, orto=1.78)
esc.camera = bpy.data.objects["cam_frontal"]

# ---------------------------------------------------------------------------
# Contorno y modo inicial
# ---------------------------------------------------------------------------
contorno.crear(C_CAJA, C_CONTORNO, tok)
escena.aplicar_modo("noche")

os.makedirs(os.path.dirname(SALIDA), exist_ok=True)
bpy.context.preferences.filepaths.save_version = 0  # sin copias .blend1 al lado
bpy.ops.wm.save_as_mainfile(filepath=SALIDA, compress=True, relative_remap=True)
print(f"CAJA {SALIDA}: {len(bpy.data.objects)} objetos, {os.path.getsize(SALIDA)} bytes")

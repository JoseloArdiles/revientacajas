# -*- coding: utf-8 -*-
"""
Prueba real del pipeline de arte 3D de Revientacajas.

Modela de forma procedural la caja fuerte de Ferrán y Cía. (puerta con su dial)
en el estilo «vitrina esmaltada» y la renderiza con EEVEE en Blender 5.2 sin ventana.

Uso (desde cualquier carpeta):

  blender -b --factory-startup --python caja_fuerte_puerta.py -- \
      --modo noche --camara heroe --ancho 1600 --alto 1000 \
      --salida ../renders/caja-fuerte_heroe_noche_1600x1000.png

Opciones (todas después de «--»):
  --modo noche|dia            Montaje de luz (colecciones luz_noche / luz_dia)
  --camara heroe|frontal      heroe: 3/4 con objetivo de 50 mm. frontal: ortográfica (capa de interfaz)
  --ancho, --alto             Resolución en píxeles
  --muestras N                Muestras (por defecto 96)
  --motor eevee|cycles        Motor de render (por defecto eevee)
  --bits 16|8                 Profundidad del PNG (16 = maestro; 8 = con tramado para la web)
  --vista agx|standard        Transformación de vista (por defecto: agx)
  --sin-contorno              Desactiva la línea de contorno (Line Art)
  --sin-dial                  Oculta el dial 3D (cuando el dial lo dibuja el SVG de la interfaz)
  --transparente              Fondo transparente (para componer sobre la interfaz)
  --sin-escenario             Oculta peana y fondo curvo
  --apertura N                Renderiza la secuencia de apertura de N fotogramas en la carpeta --salida
  --guardar-blend RUTA        Guarda el .blend generado (fuente reproducible)
  --registro RUTA             Añade una línea JSON con los tiempos de render

Todas las medidas están en metros. La cara frontal de la caja mira hacia -Y.
"""
import bpy
import bmesh
import math
import sys
import os
import json
import time
import argparse
from mathutils import Vector

# ---------------------------------------------------------------------------
# Argumentos
# ---------------------------------------------------------------------------
argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ap = argparse.ArgumentParser(prog="caja_fuerte_puerta.py")
ap.add_argument("--modo", choices=["noche", "dia"], default="noche")
ap.add_argument("--camara", choices=["heroe", "frontal"], default="heroe")
ap.add_argument("--ancho", type=int, default=1600)
ap.add_argument("--alto", type=int, default=1000)
ap.add_argument("--muestras", type=int, default=96)
ap.add_argument("--motor", choices=["eevee", "cycles"], default="eevee")
ap.add_argument("--bits", choices=["8", "16"], default="16")
ap.add_argument("--vista", choices=["agx", "standard"], default=None)
ap.add_argument("--sin-contorno", action="store_true")
ap.add_argument("--sin-dial", action="store_true")
ap.add_argument("--transparente", action="store_true")
ap.add_argument("--sin-escenario", action="store_true")
ap.add_argument("--apertura", type=int, default=0)
ap.add_argument("--salida", required=True)
ap.add_argument("--guardar-blend", default=None)
ap.add_argument("--registro", default=None)
args = ap.parse_args(argv)

t0 = time.perf_counter()
bpy.ops.wm.read_factory_settings(use_empty=True)
esc = bpy.context.scene

# ---------------------------------------------------------------------------
# Tokens de color (los mismos hex que direccion-creativa.md §4.1)
# ---------------------------------------------------------------------------
TOK = {
    "esmalte_noche": "#16332C", "esmalte_alto": "#1F433A", "pizarra_noche": "#0F2621",
    "celadon": "#D8E4DC", "marfil": "#F1E8CF", "tinta": "#13281F", "laton": "#E2BC5E",
    "pan_de_oro": "#C9A23F", "granate": "#7A1F2B", "luz_sodio": "#F6C66B",
    "cardenillo": "#5E9C8A", "herrumbre": "#B4532A",
}


def lin(h, a=1.0):
    """Hex sRGB -> RGBA lineal (lo que esperan los nodos de Blender)."""
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple((x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4) for x in c) + (a,)


# ---------------------------------------------------------------------------
# Colecciones (misma estructura que se propone para los .blend de producción)
# ---------------------------------------------------------------------------
def coleccion(nombre, padre=None):
    c = bpy.data.collections.new(nombre)
    (padre or esc.collection).children.link(c)
    return c


C_CAJA = coleccion("caja")                     # todo lo que es la caja (lleva contorno)
C_PUERTA = coleccion("puerta", C_CAJA)         # cuelga del pivote de la bisagra
C_DIAL = coleccion("dial", C_PUERTA)           # se oculta con --sin-dial
C_INTERIOR = coleccion("interior", C_CAJA)     # solo se ve al abrir
C_DETALLE = coleccion("detalle_sin_contorno")  # marcas, números, remaches: sin Line Art
C_ESCENARIO = coleccion("escenario")           # peana y fondo curvo
C_LUZ_NOCHE = coleccion("luz_noche")
C_LUZ_DIA = coleccion("luz_dia")
C_CAMARAS = coleccion("camaras")
C_CONTORNO = coleccion("contorno")             # objeto Grease Pencil con Line Art


def enlazar(ob, col):
    for c in list(ob.users_collection):
        c.objects.unlink(ob)
    col.objects.link(ob)
    return ob


# ---------------------------------------------------------------------------
# Biblioteca de materiales (en producción: materiales_herrumbre.blend enlazado)
# ---------------------------------------------------------------------------
def principled(nombre, color, metal=0.0, rugosidad=0.5, barniz=0.0, barniz_rug=0.06, piel_naranja=0.0):
    m = bpy.data.materials.new(nombre)
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes.get("Principled BSDF")
    b.inputs["Base Color"].default_value = lin(color)
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rugosidad
    b.inputs["Coat Weight"].default_value = barniz
    b.inputs["Coat Roughness"].default_value = barniz_rug
    if piel_naranja > 0:
        # «Piel de naranja» del esmalte: relieve casi invisible solo en la capa de barniz.
        tc = nt.nodes.new("ShaderNodeTexCoord")
        ruido = nt.nodes.new("ShaderNodeTexNoise")
        ruido.inputs["Scale"].default_value = 180.0
        relieve = nt.nodes.new("ShaderNodeBump")
        relieve.inputs["Strength"].default_value = piel_naranja
        relieve.inputs["Distance"].default_value = 0.002
        nt.links.new(tc.outputs["Object"], ruido.inputs["Vector"])
        nt.links.new(ruido.outputs["Fac"], relieve.inputs["Height"])
        nt.links.new(relieve.outputs["Normal"], b.inputs["Coat Normal"])
    return m


def material_nogal():
    m = principled("nogal", "#3A2418", 0.0, 0.42, 0.35, 0.12)
    nt = m.node_tree
    b = nt.nodes.get("Principled BSDF")
    tc = nt.nodes.new("ShaderNodeTexCoord")
    onda = nt.nodes.new("ShaderNodeTexWave")
    onda.inputs["Scale"].default_value = 4.0
    onda.inputs["Distortion"].default_value = 14.0
    onda.inputs["Detail"].default_value = 6.0
    onda.inputs["Detail Scale"].default_value = 2.0
    rampa = nt.nodes.new("ShaderNodeValToRGB")
    rampa.color_ramp.elements[0].color = lin("#21140D")
    rampa.color_ramp.elements[1].color = lin("#34211A")
    nt.links.new(tc.outputs["Object"], onda.inputs["Vector"])
    nt.links.new(onda.outputs["Fac"], rampa.inputs["Fac"])
    nt.links.new(rampa.outputs["Color"], b.inputs["Base Color"])
    return m


def material_emision(nombre, color, fuerza):
    m = bpy.data.materials.new(nombre)
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs["Color"].default_value = lin(color)
    em.inputs["Strength"].default_value = fuerza
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    nt.links.new(em.outputs["Emission"], out.inputs["Surface"])
    return m


NOCHE = args.modo == "noche"
MAT = {
    "esmalte": principled("esmalte_verde", TOK["esmalte_noche"], 0.0, 0.32, 1.0, 0.04, 0.012),
    "esmalte_interior": principled("esmalte_interior", "#0C1F1A", 0.0, 0.6, 0.2),
    "laton": principled("laton_cepillado", TOK["laton"], 1.0, 0.30),
    "laton_pulido": principled("laton_pulido", TOK["laton"], 1.0, 0.14),
    "pan_de_oro": principled("pan_de_oro", TOK["pan_de_oro"], 1.0, 0.24),
    "marfil": principled("marfil_esfera", TOK["marfil"], 0.0, 0.38, 0.6, 0.08),
    "tinta": principled("tinta", TOK["tinta"], 0.0, 0.55),
    "granate": principled("granate_esmalte", TOK["granate"], 0.0, 0.3, 1.0, 0.05),
    "nogal": material_nogal(),
    "fondo": principled("fondo_curvo", "#143830" if NOCHE else "#7FA493", 0.0, 0.55 if NOCHE else 0.8),
    "suelo": principled("suelo", "#173A31" if NOCHE else "#6F9483", 0.0, 0.22 if NOCHE else 0.7),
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
    # Besley (OFL) es la fuente de las placas. En esta prueba se usa Georgia Bold como sustituta
    # porque Besley no está instalada; en producción: arte/fuentes/Besley-Bold.ttf.
    for ruta in ["C:/Windows/Fonts/Besley-Bold.ttf", "C:/Windows/Fonts/georgiab.ttf"]:
        if os.path.exists(ruta):
            return bpy.data.fonts.load(ruta)
    return None


FUENTE = fuente()


def texto(nombre, cuerpo, tam, pos, mat, rot_y=0.0, extrusion=0.0006, espaciado=1.0, col=C_DETALLE):
    cu = bpy.data.curves.new(nombre, "FONT")
    cu.body = cuerpo
    if FUENTE:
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
C_DETALLE.objects.link(marcas)
de_la_puerta(marcas)
C_DIAL_DETALLE = [marcas]
for n in range(0, 100, 10):
    a = 2 * math.pi * n / 100
    r = 0.104
    t = texto(f"dial_num_{n}", str(n), 0.025, (-math.sin(a) * r, Y_CARA - 0.0002, Z_DIAL + math.cos(a) * r), MAT["tinta"], rot_y=-a, extrusion=0.0003)
    C_DIAL_DETALLE.append(de_la_puerta(t))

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
# Mundo: HDRI CC0 de Blender (studio.exr) solo para reflejos, teñido con la paleta
# ---------------------------------------------------------------------------
mundo = bpy.data.worlds.new("mundo")
esc.world = mundo
mundo.use_nodes = True
nt = mundo.node_tree
nt.nodes.clear()
salida_w = nt.nodes.new("ShaderNodeOutputWorld")
fondo_w = nt.nodes.new("ShaderNodeBackground")
env = nt.nodes.new("ShaderNodeTexEnvironment")
ruta_hdri = os.path.join(os.path.dirname(bpy.app.binary_path), f"{bpy.app.version[0]}.{bpy.app.version[1]}",
                         "datafiles", "studiolights", "world", "studio.exr")
if os.path.exists(ruta_hdri):
    env.image = bpy.data.images.load(ruta_hdri)
tinte = nt.nodes.new("ShaderNodeMix")
tinte.data_type = "RGBA"
tinte.blend_type = "MULTIPLY"
# ShaderNodeMix tiene tres juegos de entradas A/B (float, vector, color): se eligen las de color.
color_a = [s for s in tinte.inputs if s.name == "A" and s.type == "RGBA"][0]
color_b = [s for s in tinte.inputs if s.name == "B" and s.type == "RGBA"][0]
tinte.inputs[0].default_value = 1.0
color_b.default_value = lin("#6E8F7E") if NOCHE else lin("#E6EFEA")
nt.links.new(env.outputs["Color"], color_a)
nt.links.new([s for s in tinte.outputs if s.type == "RGBA"][0], fondo_w.inputs["Color"])
fondo_w.inputs["Strength"].default_value = 0.30 if NOCHE else 0.55
nt.links.new(fondo_w.outputs["Background"], salida_w.inputs["Surface"])


# ---------------------------------------------------------------------------
# Luces: dos montajes en colecciones, se activa uno por guion
# ---------------------------------------------------------------------------
def luz(nombre, tipo, pos, objetivo, kelvin, energia, col, tam=1.0, cono=50, difuminado=0.5, especular=1.0):
    d = bpy.data.lights.new(nombre, tipo)
    d.specular_factor = especular  # los rellenos no deben pintar brillos en el barniz
    d.use_temperature = True
    d.temperature = kelvin
    d.energy = energia
    if tipo == "AREA":
        d.shape = "DISK"
        d.size = tam
    if tipo == "SPOT":
        d.spot_size = math.radians(cono)
        d.spot_blend = difuminado
        d.shadow_soft_size = tam
    if tipo == "POINT":
        d.shadow_soft_size = tam
    o = bpy.data.objects.new(nombre, d)
    o.location = pos
    direccion = Vector(objetivo) - Vector(pos)
    o.rotation_euler = direccion.to_track_quat("-Z", "Y").to_euler()
    col.objects.link(o)
    return o


# Noche: farola de sodio (2100 K) como luz principal, luna fría (7500 K) como contraluz,
# ventana cálida de relleno y un rebote frío muy suave para no perder las sombras.
luz("farola_sodio", "SPOT", (-2.3, -3.1, 3.3), (0.05, -0.4, 0.95), 2300, 1900, C_LUZ_NOCHE, tam=0.25, cono=38, difuminado=0.55)
luz("charco_sodio", "SPOT", (-1.2, -1.0, 4.5), (0.6, 1.6, 0.0), 2100, 1400, C_LUZ_NOCHE, tam=0.6, cono=55, difuminado=0.9)
luz("luna_contraluz", "AREA", (2.4, 2.6, 3.0), (0, 0, 0.9), 7500, 900, C_LUZ_NOCHE, tam=2.5)
luz("ventana_calida", "AREA", (3.2, -2.2, 1.1), (0, 0, 0.8), 2700, 140, C_LUZ_NOCHE, tam=1.5, especular=0.5)
luz("rebote_luna", "AREA", (0.8, -4.5, 1.6), (0, 0, 0.9), 7500, 420, C_LUZ_NOCHE, tam=3.0, especular=0.0)
luz("lavado_fondo", "AREA", (-3.5, -1.5, 3.8), (-1.5, 3.4, 1.5), 6500, 110, C_LUZ_NOCHE, tam=4.0, especular=0.0)
# Día: ventana del taller con cielo nublado (6500 K) y rebote cálido de la madera.
luz("ventana_taller", "AREA", (-3.2, -2.6, 3.2), (0, 0, 0.85), 6500, 2200, C_LUZ_DIA, tam=4.0)
luz("rebote_nogal", "AREA", (2.8, -2.0, 0.4), (0, 0, 0.9), 3600, 320, C_LUZ_DIA, tam=3.0, especular=0.3)
luz("cenital_suave", "AREA", (0.5, -0.5, 4.5), (0, 0, 0.6), 6500, 500, C_LUZ_DIA, tam=4.0)
# Luz de sodio que sale de dentro de la caja (se enciende en la apertura)
luz_dentro = luz("luz_dentro", "AREA", (0, -0.25, ZC + ALTO / 2 - PARED - 0.03), (0, 0.1, ZC - 0.3), 2200, 0.0, C_INTERIOR, tam=0.55)

C_LUZ_NOCHE.hide_render = not NOCHE
C_LUZ_DIA.hide_render = NOCHE

# ---------------------------------------------------------------------------
# Cámaras fijas por tipo de recurso (§7.2 de la dirección creativa)
# ---------------------------------------------------------------------------
def camara(nombre, pos, objetivo, lente=50, orto=None, desplaz_x=0.0):
    cd = bpy.data.cameras.new(nombre)
    if orto:
        cd.type = "ORTHO"
        cd.ortho_scale = orto
    else:
        cd.lens = lente
    cd.shift_x = desplaz_x
    cd.clip_end = 60
    o = bpy.data.objects.new(nombre, cd)
    o.location = pos
    o.rotation_euler = (Vector(objetivo) - Vector(pos)).to_track_quat("-Z", "Y").to_euler()
    C_CAMARAS.objects.link(o)
    return o


cam_heroe = camara("cam_heroe", (1.95, -4.30, 1.50), (0.0, 0.0, 0.76), lente=50, desplaz_x=-0.13)
cam_frontal = camara("cam_frontal", (-0.07, -6.0, 0.80), (-0.07, 0.0, 0.80), orto=1.78)
esc.camera = cam_heroe if args.camara == "heroe" else cam_frontal

# ---------------------------------------------------------------------------
# Contorno: Grease Pencil + Line Art sobre la colección «caja» (sin los detalles)
# ---------------------------------------------------------------------------
if not args.sin_contorno:
    gp = bpy.data.grease_pencils.new("contorno")
    gpo = bpy.data.objects.new("contorno", gp)
    C_CONTORNO.objects.link(gpo)
    capa = gp.layers.new("lineas")
    capa.frames.new(1)
    capa.use_lights = False
    mt = bpy.data.materials.new("tinta_contorno")
    bpy.data.materials.create_gpencil_data(mt)
    mt.grease_pencil.color = lin(TOK["tinta"], 0.9 if NOCHE else 0.8)
    gp.materials.append(mt)
    la = gpo.modifiers.new("lineart", "LINEART")
    la.source_type = "COLLECTION"
    la.source_collection = C_CAJA
    la.target_layer = "lineas"
    la.target_material = mt
    la.use_contour = True
    la.use_crease = True
    la.crease_threshold = math.radians(120)
    la.use_intersection = False
    la.use_material = False
    # Grosor: ~2 px a 1600 px de ancho en la vista héroe (~1,9 mm por píxel a esa distancia)
    la.radius = 0.0016 if args.camara == "heroe" else 0.0014
    la.opacity = 1.0

# ---------------------------------------------------------------------------
# Visibilidad según opciones
# ---------------------------------------------------------------------------
if args.sin_dial:
    C_DIAL.hide_render = True
    for ob in C_DIAL_DETALLE:
        ob.hide_render = True
if args.sin_escenario or args.transparente:
    C_ESCENARIO.hide_render = True

# ---------------------------------------------------------------------------
# Render
# ---------------------------------------------------------------------------
r = esc.render
r.engine = "BLENDER_EEVEE"
r.resolution_x, r.resolution_y, r.resolution_percentage = args.ancho, args.alto, 100
r.film_transparent = args.transparente
r.filter_size = 1.2
ee = esc.eevee
ee.taa_render_samples = args.muestras
ee.use_raytracing = True
for prop, valor in [("ray_tracing_method", "SCREEN"), ("use_shadows", True), ("shadow_ray_count", 2),
                   ("shadow_step_count", 8), ("use_fast_gi", True), ("fast_gi_method", "GLOBAL_ILLUMINATION")]:
    try:
        setattr(ee, prop, valor)
    except Exception as e:
        print("AVISO eevee", prop, e)
try:
    ee.ray_tracing_options.resolution_scale = "1"
except Exception as e:
    print("AVISO resolución de trazado", e)
if args.motor == "cycles":
    # Comparativa: Cycles en la GPU (OptiX si hay NVIDIA) con eliminación de ruido.
    r.engine = "CYCLES"
    pref = bpy.context.preferences.addons["cycles"].preferences
    for tipo in ("OPTIX", "CUDA", "HIP", "ONEAPI", "METAL"):
        try:
            pref.compute_device_type = tipo
            pref.get_devices()
            if any(d.type == tipo for d in pref.devices):
                break
        except Exception:
            continue
    for d in pref.devices:
        d.use = d.type != "CPU"
    esc.cycles.device = "GPU"
    esc.cycles.samples = args.muestras
    esc.cycles.use_denoising = True
    print("CYCLES", pref.compute_device_type, [d.name for d in pref.devices if d.use])
vista = args.vista or "agx"  # ver lecciones: Standard satura el latón bajo sodio
vs = esc.view_settings
if vista == "agx":
    vs.view_transform = "AgX"
    for nombre_look in ("AgX - Medium High Contrast", "Medium High Contrast"):
        try:
            vs.look = nombre_look
            break
        except Exception:
            pass
else:
    vs.view_transform = "Standard"
vs.exposure = (0.25 if NOCHE else -0.35) if args.camara == "heroe" else (-0.2 if NOCHE else -0.45)
im = r.image_settings
im.file_format = "PNG"
im.color_mode = "RGBA" if args.transparente else "RGB"
im.color_depth = args.bits  # 16: maestro. 8: Blender aplica tramado (dither) y evita bandas en degradados
im.compression = 90

t_escena = time.perf_counter() - t0
tiempos = []

if args.apertura > 0:
    # Secuencia de «La apertura»: la puerta gira 105° con la curva mecánica
    # (arranca lenta, frena en seco) y la luz de sodio crece dentro.
    os.makedirs(args.salida, exist_ok=True)
    n = args.apertura
    for f in range(n):
        t = f / (n - 1)
        # curva-mecanica ≈ cubic-bezier(0.5, 0, 0.1, 1): aproximación por potencia
        e = 1 - (1 - t) ** 3.2 if t > 0 else 0.0
        e = e * (0.35 + 0.65 * min(1.0, t * 3)) if t < 0.33 else e
        pivote.rotation_euler = (0, 0, math.radians(-105 * e))
        luz_dentro.data.energy = 55.0 * min(1.0, t * 1.6)
        r.filepath = os.path.join(args.salida, f"apertura_{args.modo}_{f + 1:03d}.png")
        ti = time.perf_counter()
        bpy.ops.render.render(write_still=True)
        tiempos.append(round(time.perf_counter() - ti, 2))
        print(f"FOTOGRAMA {f + 1}/{n} {tiempos[-1]} s")
else:
    r.filepath = args.salida
    ti = time.perf_counter()
    bpy.ops.render.render(write_still=True)
    tiempos.append(round(time.perf_counter() - ti, 2))

if args.guardar_blend:
    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(args.guardar_blend), compress=True)

info = {
    "salida": os.path.basename(os.path.normpath(args.salida)), "modo": args.modo, "camara": args.camara,
    "resolucion": f"{args.ancho}x{args.alto}", "muestras": args.muestras, "motor": args.motor, "vista": vista,
    "contorno": not args.sin_contorno, "dial": not args.sin_dial, "transparente": args.transparente,
    "fotogramas": max(1, args.apertura), "s_montar_escena": round(t_escena, 2),
    "s_render": tiempos if len(tiempos) > 1 else tiempos[0], "s_total": round(time.perf_counter() - t0, 2),
    "blender": bpy.app.version_string,
}
print("REGISTRO", json.dumps(info, ensure_ascii=False))
if args.registro:
    with open(args.registro, "a", encoding="utf-8") as fh:
        fh.write(json.dumps(info, ensure_ascii=False) + "\n")

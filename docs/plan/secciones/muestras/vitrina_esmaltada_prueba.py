# Prueba de estilo "vitrina esmaltada": caja de caudales con la paleta del juego.
import bpy, math, sys

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
modo = argv[0] if argv else "noche"
salida = argv[1]

def lin(h):
    h = h.lstrip('#'); c = [int(h[i:i+2], 16) / 255 for i in (0, 2, 4)]
    return tuple((x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4) for x in c) + (1.0,)

bpy.ops.wm.read_factory_settings(use_empty=True)
esc = bpy.context.scene

def material(nombre, color, metal=0.0, rugosidad=0.5, barniz=0.0):
    m = bpy.data.materials.new(nombre); m.use_nodes = True
    b = m.node_tree.nodes.get("Principled BSDF")
    b.inputs["Base Color"].default_value = lin(color)
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rugosidad
    if "Coat Weight" in b.inputs:
        b.inputs["Coat Weight"].default_value = barniz
        b.inputs["Coat Roughness"].default_value = 0.08
    return m

esmalte = material("esmalte", "#16332C", 0.0, 0.35, 1.0)
laton = material("laton", "#C9A23F", 1.0, 0.28)
marfil = material("marfil", "#F1E8CF", 0.0, 0.3, 0.6)
tinta = material("tinta", "#13281F", 0.0, 0.5)
oro = material("pan_de_oro", "#E2BC5E", 1.0, 0.2)
suelo_m = material("suelo", "#0F2621" if modo == "noche" else "#9FB3A8", 0.0, 0.22 if modo == "noche" else 0.6)

def caja(nombre, tam, pos, mat, bisel=0.03):
    bpy.ops.mesh.primitive_cube_add(size=1, location=pos)
    o = bpy.context.object; o.name = nombre; o.scale = tam
    bpy.ops.object.transform_apply(scale=True)
    mod = o.modifiers.new("bisel", "BEVEL"); mod.width = bisel; mod.segments = 4
    o.data.materials.append(mat)
    bpy.ops.object.shade_smooth()
    return o

def cilindro(nombre, r, prof, pos, mat, rot=(math.radians(90), 0, 0), lados=64):
    bpy.ops.mesh.primitive_cylinder_add(vertices=lados, radius=r, depth=prof, location=pos, rotation=rot)
    o = bpy.context.object; o.name = nombre
    mod = o.modifiers.new("bisel", "BEVEL"); mod.width = min(0.01, prof / 3); mod.segments = 3
    o.data.materials.append(mat); bpy.ops.object.shade_smooth()
    return o

# Cuerpo y puerta (la cara frontal mira a -Y)
caja("cuerpo", (1.6, 1.3, 2.0), (0, 0, 1.1), esmalte, 0.08)
caja("puerta", (1.36, 0.04, 1.72), (0, -0.66, 1.1), esmalte, 0.03)
# Filete de pan de oro (marco fino en la puerta)
g = 0.012
for nombre, tam, pos in [("filete_arriba", (1.2, 0.01, g), (0, -0.685, 1.88)), ("filete_abajo", (1.2, 0.01, g), (0, -0.685, 0.32)),
                         ("filete_izq", (g, 0.01, 1.56), (-0.6, -0.685, 1.1)), ("filete_der", (g, 0.01, 1.56), (0.6, -0.685, 1.1))]:
    caja(nombre, tam, pos, oro, 0.003)
# Placa del fabricante
caja("placa", (0.62, 0.02, 0.16), (0, -0.69, 1.7), laton, 0.01)
# Dial: anillo de latón, esfera de marfil, marcas y pomo
cilindro("dial_anillo", 0.26, 0.05, (0, -0.70, 1.18), laton)
cilindro("dial_esfera", 0.21, 0.03, (0, -0.725, 1.18), marfil)
for i in range(40):
    a = 2 * math.pi * i / 40
    largo = 0.05 if i % 5 == 0 else 0.025
    r = 0.19 - largo / 2
    bpy.ops.mesh.primitive_cube_add(size=1, location=(r * math.sin(a), -0.742, 1.18 + r * math.cos(a)), rotation=(0, -a, 0))
    m = bpy.context.object; m.scale = (0.006, 0.004, largo); m.data.materials.append(tinta)
cilindro("dial_pomo", 0.08, 0.08, (0, -0.77, 1.18), laton)
caja("dial_indice", (0.012, 0.01, 0.05), (0, -0.742, 1.42), laton, 0.002)
# Manivela
cilindro("manivela_eje", 0.05, 0.06, (0.42, -0.72, 0.82), laton)
caja("manivela_brazo", (0.06, 0.05, 0.36), (0.42, -0.75, 0.66), laton, 0.02)
# Bisagras
for z in (0.55, 1.65):
    cilindro("bisagra", 0.04, 0.22, (-0.71, -0.66, z), laton, rot=(0, 0, 0))
# Patas
for x in (-0.65, 0.65):
    for y in (-0.5, 0.5):
        cilindro("pata", 0.07, 0.1, (x, y, 0.05), laton, rot=(0, 0, 0))
# Suelo
bpy.ops.mesh.primitive_plane_add(size=30, location=(0, 0, 0)); bpy.context.object.data.materials.append(suelo_m)

# Luces
def luz(nombre, tipo, pos, rot, color, energia, tam=1.0):
    d = bpy.data.lights.new(nombre, tipo); d.color = color; d.energy = energia
    if tipo == "AREA": d.size = tam
    if tipo == "SPOT": d.spot_size = math.radians(55); d.spot_blend = 0.6
    o = bpy.data.objects.new(nombre, d); o.location = pos; o.rotation_euler = rot
    esc.collection.objects.link(o)

mundo = bpy.data.worlds.new("mundo"); esc.world = mundo; mundo.use_nodes = True
fondo = mundo.node_tree.nodes["Background"]
if modo == "noche":
    luz("farola_sodio", "SPOT", (-2.6, -3.0, 4.2), (math.radians(48), 0, math.radians(-40)), (1.0, 0.62, 0.28), 1400)
    luz("luna", "AREA", (3.0, 3.0, 3.5), (math.radians(-50), 0, math.radians(140)), (0.62, 0.76, 1.0), 600, 3)
    luz("ventana", "AREA", (3.5, -2.5, 1.2), (math.radians(80), 0, math.radians(55)), (1.0, 0.8, 0.55), 60, 2)
    fondo.inputs[0].default_value = lin("#0A1A16"); fondo.inputs[1].default_value = 1.0
else:
    luz("ventana_taller", "AREA", (-3.0, -3.0, 3.5), (math.radians(50), 0, math.radians(-45)), (0.96, 0.98, 1.0), 900, 4)
    luz("rebote_madera", "AREA", (3.0, -2.0, 0.6), (math.radians(85), 0, math.radians(55)), (1.0, 0.85, 0.65), 200, 3)
    fondo.inputs[0].default_value = lin("#D8E4DC"); fondo.inputs[1].default_value = 0.6

# Cámara
cam_d = bpy.data.cameras.new("camara"); cam_d.lens = 50
cam = bpy.data.objects.new("camara", cam_d); esc.collection.objects.link(cam); esc.camera = cam
cam.location = (2.6, -5.2, 2.0)
direccion = (0 - 2.6, 0 - (-5.2), 1.05 - 2.0)
import mathutils
cam.rotation_euler = mathutils.Vector(direccion).to_track_quat('-Z', 'Y').to_euler()

# Render
motores = [e.identifier for e in bpy.types.RenderSettings.bl_rna.properties['engine'].enum_items]
esc.render.engine = "BLENDER_EEVEE" if "BLENDER_EEVEE" in motores else ("BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in motores else motores[0])
print("MOTOR", esc.render.engine)
esc.render.resolution_x = 1280; esc.render.resolution_y = 720; esc.render.resolution_percentage = 100
try:
    esc.eevee.taa_render_samples = 64
except Exception as e:
    print("sin muestras", e)
try:
    esc.view_settings.view_transform = "AgX"
except Exception as e:
    print("sin AgX", e)
esc.render.image_settings.file_format = "PNG"
esc.render.filepath = salida
bpy.ops.render.render(write_still=True)
print("LISTO", salida)

# -*- coding: utf-8 -*-
"""
Lo que tienen en común las cajas de Ferrán y Cía. que no son la caja fuerte: la hucha
(`construir_hucha.py`) y la caja del distrito (`construir_caja_distrito.py`).

La clase `Caja` monta el `.blend` de una: las colecciones de 5.10.3, la biblioteca enlazada, las piezas que se
repiten (el dial, la placa, las bisagras, la bocallave), los anclajes, la cámara y el contorno. Cada guion pone
solo la forma de la suya. El dial tiene las mismas medidas que el de la caja fuerte, a escala: el SVG de la
interfaz va encima y tiene que caer justo.

Las medidas están en metros y la cara de delante mira hacia −Y, como en la caja fuerte.
"""
import math
import os

import bmesh
import bpy

from . import ARTE, TOKENS
from . import biblioteca, camaras, contorno, escena, luces
from .tokens import Tokens

# El radio del anillo del dial de la caja fuerte: los demás van a escala.
RADIO_DEL_DIAL = 0.188
# Lo que se ve a lo alto en la caja fuerte con 1200 px. Todas las cajas van a la misma escala, para que el contorno
# mida lo mismo.
METROS_POR_PIXEL = 1.78 / 1200


def contorno_redondeado(ancho, alto, radio, cx=0.0, cz=0.0, pasos=10):
    """Los puntos (x, z) de un rectángulo de esquinas redondas, siempre los mismos y en el mismo orden."""
    radio = min(radio, ancho / 2 - 1e-4, alto / 2 - 1e-4)
    puntos = []
    for sx, sz, desde in [(1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)]:
        for i in range(pasos + 1):
            a = math.radians(desde + 90 * i / pasos)
            puntos.append((cx + sx * (ancho / 2 - radio) + radio * math.cos(a),
                           cz + sz * (alto / 2 - radio) + radio * math.sin(a)))
    return puntos


class Caja:
    def __init__(self, nombre):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.esc = bpy.context.scene
        self.esc.name = nombre
        self.nombre = nombre
        # Lo que gira con la puerta y lo que, además, gira con la manivela.
        self.de_la_puerta = []
        self.de_la_manivela = []
        self.caja = self._coleccion("caja")
        self.puerta = self._coleccion("puerta", self.caja)
        self.dial = self._coleccion("dial", self.puerta)
        self.dial_detalle = self._coleccion("dial_detalle", self.dial)
        self.dial_detalle.lineart_usage = "EXCLUDE"  # el Line Art los convertiría en manchas de tinta
        self.interior = self._coleccion("interior", self.caja)
        self.detalle = self._coleccion("detalle_sin_contorno")
        self._coleccion("escenario")  # estas cajas solo tienen capas transparentes: se queda vacía
        self.camaras = self._coleccion("camaras")
        self.anclajes = self._coleccion("anclajes")
        self.contorno = self._coleccion("contorno")
        mats, montajes, _ = biblioteca.enlazar()
        for col in montajes.values():
            self.esc.collection.children.link(col)
        self.mat = mats
        # Besley va dentro del `.blend` (ver `construir_caja_fuerte.py`).
        ruta = os.path.join(ARTE, "fuentes", "Besley-Bold.ttf")
        if not os.path.exists(ruta):
            raise SystemExit(f"falta {ruta}: la saca arte/scripts/besley.py de la fuente de la web")
        self.fuente = bpy.data.fonts.load(ruta)
        self.fuente.pack()

    def _coleccion(self, nombre, padre=None):
        c = bpy.data.collections.new(nombre)
        (padre or self.esc.collection).children.link(c)
        return c

    # ---- Formas ---------------------------------------------------------------------------------------------

    def _poner(self, ob, col):
        for c in list(ob.users_collection):
            c.objects.unlink(ob)
        col.objects.link(ob)
        if col in (self.puerta, self.dial, self.dial_detalle):
            self.de_la_puerta.append(ob)
        return ob

    def _suavizar(self, ob, angulo=35):
        """Sombreado suave por debajo de ese ángulo, y que manden las caras grandes: si no, una plancha lisa
        sale con las sombras de sus cantos redondos."""
        for o in bpy.context.selected_objects:
            o.select_set(False)
        bpy.context.view_layer.objects.active = ob
        ob.select_set(True)
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(angulo))
        peso = ob.modifiers.new("normales", "WEIGHTED_NORMAL")
        peso.keep_sharp = True

    def malla(self, nombre, bm, mats, col, angulo=35):
        """El objeto de una malla recién hecha. Las normales, hacia fuera."""
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        me = bpy.data.meshes.new(nombre)
        bm.to_mesh(me)
        bm.free()
        for m in mats if isinstance(mats, (list, tuple)) else [mats]:
            me.materials.append(m)
        ob = bpy.data.objects.new(nombre, me)
        self.esc.collection.objects.link(ob)
        self._suavizar(ob, angulo)
        return self._poner(ob, col)

    def anillos(self, nombre, perfiles, mats, col, angulo=35, pos=(0, 0, 0)):
        """Une rectángulos de esquinas redondas, uno detrás de otro: planchas, marcos y el propio cuerpo hueco.

        Cada perfil es (ancho, alto, radio, y) o (ancho, alto, radio, y, material, cx, cz); el material es el del
        tramo que sale de él. El primero y el último se tapan."""
        bm = bmesh.new()
        filas = []
        for perfil in perfiles:
            ancho, alto, radio, y = perfil[:4]
            material, cx, cz = (*perfil[4:], 0, 0.0, 0.0)[:3] if len(perfil) < 7 else perfil[4:7]
            puntos = contorno_redondeado(ancho, alto, radio, cx, cz)
            filas.append(([bm.verts.new((pos[0] + x, pos[1] + y, pos[2] + z)) for x, z in puntos], material))
        for (a, material), (b, _) in zip(filas, filas[1:]):
            n = len(a)
            for i in range(n):
                cara = bm.faces.new([a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]])
                cara.material_index = material
        bm.faces.new(filas[0][0]).material_index = filas[0][1]
        bm.faces.new(filas[-1][0]).material_index = filas[-1][1]
        return self.malla(nombre, bm, mats, col, angulo)

    def plancha(self, nombre, ancho, alto, radio, y_cara, grueso, mat, col, canto=0.012, cx=0.0, cz=0.0):
        """Una plancha de esquinas redondas con el canto matado. `y_cara` es la de su cara de delante."""
        pasos = [(0.0, 1.0), (0.076, 0.617), (0.293, 0.293), (0.617, 0.076), (1.0, 0.0)]  # un cuarto de círculo
        perfiles = [(ancho - 2 * canto * 0.5, alto - 2 * canto * 0.5, radio, y_cara + grueso),
                    (ancho, alto, radio, y_cara + grueso - canto * 0.5)]
        for dentro, detras in pasos:
            perfiles.append((ancho - 2 * canto * dentro, alto - 2 * canto * dentro, radio - canto * dentro,
                             y_cara + canto * detras))
        return self.anillos(nombre, [(*p, 0, cx, cz) for p in perfiles], mat, col)

    def torno(self, nombre, perfil, pos, mat, col, eje="Y", lados=96, angulo=35):
        """Una pieza torneada: `perfil` es una lista de (radio, avance), y con el eje en Y avanza hacia quien mira
        (−Y). Con un radio de 0 se cierra en punta."""
        bm = bmesh.new()
        filas = []
        for radio, avance in perfil:
            fila = []
            for i in range(lados if radio > 0 else 1):
                a = 2 * math.pi * i / lados
                u, v = radio * math.cos(a), radio * math.sin(a)
                p = {"Y": (u, -avance, v), "Z": (u, v, avance), "X": (avance, u, v)}[eje]
                fila.append(bm.verts.new((pos[0] + p[0], pos[1] + p[1], pos[2] + p[2])))
            filas.append(fila)
        for a, b in zip(filas, filas[1:]):
            for i in range(lados):
                j = (i + 1) % lados
                if len(a) == 1:
                    bm.faces.new([a[0], b[j], b[i]])
                elif len(b) == 1:
                    bm.faces.new([a[i], a[j], b[0]])
                else:
                    bm.faces.new([a[i], a[j], b[j], b[i]])
        for fila in (filas[0], filas[-1]):
            if len(fila) > 1:
                bm.faces.new(fila)
        return self.malla(nombre, bm, mat, col, angulo)

    def disco(self, nombre, radio, y_cara, grueso, x, z, mat, col, canto=0.004, lados=96):
        """Un disco con los cantos matados, de cara a quien mira."""
        c = min(canto, grueso / 2.2)
        perfil = [(radio - c, 0), (radio, c), (radio, grueso - c), (radio - c * 0.3, grueso - c * 0.3), (radio - c, grueso)]
        return self.torno(nombre, perfil, (x, y_cara + grueso, z), mat, col, lados=lados)

    def bola(self, nombre, radio, pos, mat, col, escala=(1, 1, 1)):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=radio, location=pos)
        ob = bpy.context.object
        ob.name = nombre
        ob.scale = escala
        ob.data.materials.append(mat)
        bpy.ops.object.shade_smooth()
        return self._poner(ob, col)

    def tubo(self, nombre, puntos, radio, mat, col, cerrado=False):
        """Un tubo que pasa por esos puntos."""
        cu = bpy.data.curves.new(nombre, "CURVE")
        cu.dimensions = "3D"
        cu.bevel_depth = radio
        cu.bevel_resolution = 3 if radio < 0.01 else 10
        cu.use_fill_caps = True
        sp = cu.splines.new("POLY")
        sp.points.add(len(puntos) - 1)
        for punto, xyz in zip(sp.points, puntos):
            punto.co = (*xyz, 1.0)
        sp.use_cyclic_u = cerrado
        sp.use_smooth = True
        cu.materials.append(mat)
        ob = bpy.data.objects.new(nombre, cu)
        self.esc.collection.objects.link(ob)
        return self._poner(ob, col)

    def filete(self, nombre, ancho, alto, radio, y, grosor, col, cx=0.0, cz=0.0, hacia_dentro=False):
        """Un filete de pan de oro. Con `hacia_dentro`, las esquinas son un cuarto de círculo metido, como el
        fileteado de los tranvías."""
        if hacia_dentro:
            puntos = []
            for sx, sz, desde in [(1, 1, 270), (-1, 1, 360), (-1, -1, 90), (1, -1, 180)]:
                for i in range(11):
                    a = math.radians(desde - 90 * i / 10)
                    puntos.append((cx + sx * ancho / 2 + radio * math.cos(a), cz + sz * alto / 2 + radio * math.sin(a)))
        else:
            puntos = contorno_redondeado(ancho, alto, radio, cx, cz)
        return self.tubo(nombre, [(x, y, z) for x, z in puntos], grosor, self.mat["pan_de_oro"], col, cerrado=True)

    def texto(self, nombre, cuerpo, tam, pos, mat, col, rot_y=0.0, extrusion=0.0006, espaciado=1.0):
        cu = bpy.data.curves.new(nombre, "FONT")
        cu.body = cuerpo
        cu.font = self.fuente
        cu.size = tam
        cu.extrude = extrusion
        cu.align_x = cu.align_y = "CENTER"
        cu.space_character = espaciado
        ob = bpy.data.objects.new(nombre, cu)
        ob.location = pos
        ob.rotation_euler = (math.radians(90), rot_y, 0)  # mira hacia −Y; rot_y gira en el plano de la puerta
        cu.materials.append(mat)
        self.esc.collection.objects.link(ob)
        return self._poner(ob, col)

    def en_la_puerta(self, ob):
        """Para lo que cuelga de la puerta y está en otra colección (la que no lleva contorno)."""
        self.de_la_puerta.append(ob)
        return ob

    # ---- Piezas ---------------------------------------------------------------------------------------------

    def poner_dial(self, x, z, radio, y_panel):
        """El dial de la caja fuerte, a escala: anillo de latón, índice granate, esfera con sus cien marcas y pomo
        moleteado. Con el cero arriba y los números en sentido antihorario, como el SVG."""
        k = radio / RADIO_DEL_DIAL
        m = self.mat
        y_anillo = y_panel - 0.010 * k
        self.disco("dial_anillo_fijo", 0.188 * k, y_anillo - 0.010 * k, 0.020 * k, x, z, m["laton_cepillado"], self.dial, lados=128)
        bm = bmesh.new()
        y_idx = y_anillo - 0.0106 * k
        for y in (y_idx, y_idx - 0.002 * k):
            bm.faces.new([bm.verts.new((x + px * k, y, z + pz * k)) for px, pz in [(-0.011, 0.184), (0.011, 0.184), (0.0, 0.162)]])
        self.malla("dial_indice", bm, m["granate_esmalte"], self.dial)
        y_cara = y_anillo - 0.040 * k
        self.disco("dial_esfera", 0.156 * k, y_cara, 0.030 * k, x, z, m["marfil_esfera"], self.dial, canto=0.010 * k, lados=128)

        y_marcas = y_cara - 0.0004
        bm = bmesh.new()
        for i in range(100):
            a = 2 * math.pi * i / 100
            largo, ancho = (0.022, 0.0032) if i % 10 == 0 else ((0.015, 0.0025) if i % 5 == 0 else (0.009, 0.0019))
            r1, r0, medio = 0.141 * k, (0.141 - largo) * k, ancho * k / 2
            ux, uz = -math.sin(a), math.cos(a)
            tx, tz = math.cos(a), math.sin(a)
            bm.faces.new([bm.verts.new((x + ux * r + tx * s, y_marcas, z + uz * r + tz * s))
                          for r, s in [(r0, -medio), (r0, medio), (r1, medio), (r1, -medio)]])
        self.malla("dial_marcas", bm, m["tinta"], self.dial_detalle)
        for n in range(0, 100, 10):
            a = 2 * math.pi * n / 100
            r = 0.104 * k
            self.texto(f"dial_num_{n}", str(n), 0.025 * k, (x - math.sin(a) * r, y_marcas - 0.0002, z + math.cos(a) * r),
                       m["tinta"], self.dial_detalle, rot_y=-a, extrusion=0.0003)

        # El pomo: estrías en el canto y una tapa pulida.
        lados = 72
        bm = bmesh.new()
        filas = []
        for r, y in [(1.0, -0.002), (1.0, -0.044), (0.94, -0.048)]:
            filas.append([bm.verts.new((x + (0.064 if i % 2 == 0 else 0.0605) * r * k * math.cos(math.pi * i / lados),
                                        y_marcas + y * k,
                                        z + (0.064 if i % 2 == 0 else 0.0605) * r * k * math.sin(math.pi * i / lados)))
                          for i in range(lados * 2)])
        n = lados * 2
        for a, b in zip(filas, filas[1:]):
            for i in range(n):
                bm.faces.new([a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]])
        bm.faces.new(filas[0])
        bm.faces.new(filas[-1])
        self.malla("dial_pomo", bm, m["laton_cepillado"], self.dial, angulo=25)
        self.bola("dial_pomo_tapa", 0.058 * k, (x, y_marcas - 0.048 * k, z), m["laton_pulido"], self.dial, (1, 0.32, 1))
        self.ancla("dial", (x, y_anillo - 0.010 * k, z), radio)
        # Para que la interfaz pinte el anillo del esmalte que se lleva puesto, y no la esfera ni el pomo, que en la
        # puerta a medio abrir lo tapan.
        self.ancla("dial_esfera", (x, y_cara, z), 0.156 * k)
        self.ancla("dial_pomo", (x, y_marcas - 0.050 * k, z), 0.064 * k)

    def poner_placa(self, z, ancho, alto, y_panel, letra, segunda=None, x=0.0):
        """La placa del fabricante, con sus dos tornillos."""
        m = self.mat
        self.plancha("placa", ancho, alto, 0.006, y_panel - 0.010, 0.012, m["laton_cepillado"], self.puerta, 0.003, x, z)
        for sx in (-1, 1):
            self.bola(f"tornillo_placa_{sx}", 0.0075, (x + sx * (ancho / 2 - 0.020), y_panel - 0.0105, z), m["laton_pulido"],
                      self.puerta, (1, 0.5, 1))
        sube = 0.012 if segunda else 0.0
        self.en_la_puerta(self.texto("placa_texto", "FERRÁN Y CÍA.", letra, (x, y_panel - 0.0104, z + sube), m["tinta"],
                                     self.detalle, espaciado=1.12))
        if segunda:
            self.en_la_puerta(self.texto("placa_segunda", segunda, letra * 0.56, (x, y_panel - 0.0104, z - 0.024), m["tinta"],
                                         self.detalle, espaciado=1.35))
        self.ancla("placa", (x, y_panel - 0.010, z), ancho / 2)

    def poner_bisagra(self, x, y, zetas, largo=0.17, radio=0.026):
        """El eje de la puerta y sus goznes, que son del cuerpo."""
        m = self.mat
        for i, z in enumerate(zetas):
            c = radio * 0.2
            self.torno(f"bisagra_{i}", [(radio - c, 0), (radio, c), (radio, largo - c), (radio - c, largo)],
                       (x, y, z - largo / 2), m["laton_cepillado"], self.caja, eje="Z", lados=48)
            for s in (-1, 1):
                self.bola(f"bisagra_remate_{i}_{s}", radio * 0.75, (x, y, z + s * (largo / 2 + radio * 0.3)), m["laton_pulido"], self.caja)
        pivote = bpy.data.objects.new("pivote_bisagra", None)
        pivote.location = (x, y, sum(zetas) / len(zetas))
        self.puerta.objects.link(pivote)
        self.pivote = pivote
        self.ancla("bisagra", pivote.location, radio, en_la_puerta=False)

    def poner_bocallave(self, x, z, y_panel, k=1.0):
        m = self.mat
        self.disco(f"bocallave_escudo_{x:.2f}", 0.046 * k, y_panel - 0.008, 0.010, x, z, m["laton_cepillado"], self.puerta, lados=64)
        y = y_panel - 0.0085
        bm = bmesh.new()
        bm.faces.new([bm.verts.new((x + 0.011 * k * math.cos(2 * math.pi * i / 32), y, z + 0.008 * k + 0.011 * k * math.sin(2 * math.pi * i / 32)))
                      for i in range(32)])
        bm.faces.new([bm.verts.new((x + px * k, y, z + pz * k)) for px, pz in [(-0.006, 0.004), (0.006, 0.004), (0.010, -0.026), (-0.010, -0.026)]])
        self.en_la_puerta(self.malla(f"bocallave_{x:.2f}", bm, m["tinta"], self.detalle))

    def con_la_manivela(self, *piezas):
        self.de_la_manivela.extend(piezas)

    # ---- Anclajes y final -----------------------------------------------------------------------------------

    def ancla(self, nombre, pos, radio, en_la_puerta=True):
        """Un vacío que la receta proyecta a píxeles (`anclajes.py`)."""
        ob = bpy.data.objects.new(f"ancla_{nombre}", None)
        ob.empty_display_type = "CIRCLE"
        ob.empty_display_size = radio
        ob.rotation_euler = (math.radians(90), 0, 0)
        ob.location = pos
        ob["radio"] = radio
        self.anclajes.objects.link(ob)
        if en_la_puerta:
            self.de_la_puerta.append(ob)

    def anclar_junta(self, x, ancho, zetas, alto):
        """La junta entre la puerta y el marco, por donde la interfaz asoma los pestillos. Es del cuerpo."""
        y = self.pivote.location.y
        self.ancla("junta", (x, y, zetas[1]), ancho / 2, en_la_puerta=False)
        for i, z in enumerate(zetas, start=1):
            self.ancla(f"pestillo_{i}", (x, y, z), alto / 2, en_la_puerta=False)

    def terminar(self, alto_en_pixeles, z_centro, manivela=None, grados=0.0, luz=(0, -0.25, 1.4), hacia=(0, 0.1, 0.55),
                 tam_luz=0.5, potencia=1.0):
        """Cuelga la puerta de su bisagra y la manivela de la puerta, pone la luz de dentro, la cámara y el contorno, y
        guarda el `.blend`. `manivela` es el centro de lo que se gira para abrir, y `grados`, lo que gira."""
        if manivela:
            giro = bpy.data.objects.new("pivote_manivela", None)
            giro.location = manivela
            giro["grados"] = grados
            self._poner(giro, self.puerta)
            bpy.context.view_layer.update()
            for ob in self.de_la_manivela:
                self.de_la_puerta.remove(ob)
                ob.parent = giro
                ob.matrix_parent_inverse = giro.matrix_world.inverted()
        bpy.context.view_layer.update()
        for ob in self.de_la_puerta:
            ob.parent = self.pivote
            ob.matrix_parent_inverse = self.pivote.matrix_world.inverted()

        dentro = luces.luz("luz_dentro", "AREA", luz, hacia, 2200, 0.0, self.interior, tam=tam_luz)
        # Las cajas son de distinto tamaño, y la potencia de `luces.MODOS` es la de la caja fuerte.
        dentro["escala_potencia"] = potencia
        # El mismo centro en x que la caja fuerte: deja sitio a la puerta abierta.
        camaras.camara("cam_frontal", (-0.07, -6.0, z_centro), (-0.07, 0.0, z_centro), self.camaras,
                       orto=alto_en_pixeles * METROS_POR_PIXEL)
        self.esc.camera = bpy.data.objects["cam_frontal"]
        contorno.crear(self.caja, self.contorno, Tokens.leer(TOKENS))
        escena.aplicar_modo("noche")
        salida = os.path.join(ARTE, "blender", "cajas", f"{self.nombre}.blend")
        bpy.context.preferences.filepaths.save_version = 0  # sin copias .blend1 al lado
        bpy.ops.wm.save_as_mainfile(filepath=salida, compress=True, relative_remap=True)
        print(f"CAJA {salida}: {len(bpy.data.objects)} objetos, {os.path.getsize(salida)} bytes")


def cuerpo_hueco(caja, ancho, alto, fondo, radio, cz, hueco, y_frente, grueso, canto=0.045, pared=0.06, detras=0.04):
    """El cuerpo: por fuera, un bloque de esquinas redondas; por delante, el hueco de la puerta, y dentro, el sitio de
    lo que guarda. `hueco` es (ancho, alto, radio, cx, cz), y `grueso`, lo que entra la puerta en él."""
    h_ancho, h_alto, h_radio, h_cx, h_cz = hueco
    perfiles = [(ancho - 2 * detras, alto - 2 * detras, radio - detras, y_frente + fondo, 0, 0.0, cz)]
    for i in range(1, 5):
        a = math.pi / 2 * i / 4
        d = detras * (1 - math.sin(a))
        perfiles.append((ancho - 2 * d, alto - 2 * d, radio - d, y_frente + fondo - detras * (1 - math.cos(a)), 0, 0.0, cz))
    for i in range(7):
        a = math.pi / 2 * i / 6
        d = canto * (1 - math.cos(a))
        perfiles.append((ancho - 2 * d, alto - 2 * d, max(radio - d, 0.01), y_frente + canto * (1 - math.sin(a)), 0, 0.0, cz))
    # El borde del hueco, matado; después, las paredes de dentro y el fondo.
    b = 0.012
    for i in range(5):
        a = math.pi / 2 * i / 4
        d = b * (1 - math.sin(a))
        perfiles.append((h_ancho + 2 * d, h_alto + 2 * d, h_radio + d, y_frente + b * (1 - math.cos(a)), 0, h_cx, h_cz))
    # Detrás de la puerta el hueco se estrecha: es el marco donde apoya, y tapa la junta por dentro. A partir de ahí,
    # el interior.
    marco = 0.04
    perfiles += [(h_ancho, h_alto, h_radio, y_frente + grueso, 0, h_cx, h_cz),
                 (h_ancho - 2 * marco, h_alto - 2 * marco, h_radio, y_frente + grueso + 0.002, 0, h_cx, h_cz),
                 (h_ancho - 2 * marco, h_alto - 2 * marco, h_radio, y_frente + grueso + 0.030, 1, h_cx, h_cz),
                 (h_ancho + 0.03, h_alto + 0.03, h_radio, y_frente + grueso + 0.032, 1, h_cx, h_cz),
                 (h_ancho + 0.03, h_alto + 0.03, h_radio, y_frente + fondo - pared, 1, h_cx, h_cz)]
    return caja.anillos("cuerpo", perfiles, [caja.mat["esmalte_verde"], caja.mat["esmalte_interior"]], caja.caja)


def patas(caja, x, y, z, radio, alto):
    """Cuatro patas de latón torneadas. Y el anclaje del suelo, para la sombra que pinta la interfaz."""
    caja.ancla("suelo", (0, 0, z), x + radio, en_la_puerta=False)
    bola = alto * 0.74  # una bola achatada, y encima un cuello con su collarín
    perfil = [(0.0, 0.0)]
    for i in range(1, 21):
        a = math.radians(-90 + 145 * i / 20)
        perfil.append((radio * math.cos(a), bola / 2 * (1 + math.sin(a))))
    perfil += [(radio * 0.54, alto * 0.74), (radio * 0.72, alto * 0.78), (radio * 0.72, alto * 0.90), (radio * 0.60, alto)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            caja.torno(f"pata_{sx}_{sy}", perfil, (sx * x, sy * y, z), caja.mat["laton_cepillado"], caja.caja, eje="Z", lados=64)

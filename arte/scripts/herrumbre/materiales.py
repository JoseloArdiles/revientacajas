# -*- coding: utf-8 -*-
"""
Biblioteca de materiales «vitrina esmaltada» (plan maestro 5.10.4).

Los colores base salen de los tokens; los que no son de la interfaz (el interior de la caja, el
nogal, el fondo y el suelo) y los del dial se calibran midiendo el render (5.10.8) y por eso van
aquí escritos.
Todos los materiales llevan usuario falso: se guardan en la biblioteca aunque nadie los use.

Ojo con la API de Blender 5.2: `Material.use_nodes` avisa de que desaparece en Blender 6.0, así
que no se toca; los materiales nuevos ya traen su árbol con «Principled BSDF».
"""
import bpy

from .tokens import lin

# Colores calibrados midiendo (no son tokens de la interfaz).
ESMALTE_INTERIOR = "#0C1F1A"
NOGAL = ("#21140D", "#34211A")
FONDO = {"noche": "#143830", "dia": "#7FA493"}
SUELO = {"noche": "#173A31", "dia": "#6F9483"}
# El dial del render se cambia por el SVG en mitad de la apertura, así que lo que tiene que casar es
# lo que se ve, no la base: con la del token, la esfera salía casi blanca (ΔE00 10 de noche y 7 de
# día) y la tinta, aclarada por los reflejos, no se leía sobre el latón de la placa.
MARFIL = "#C8C679"
TINTA = "#081210"


def _arbol(m):
    """El árbol de nodos de un material nuevo (en 5.2 ya existe sin tocar `use_nodes`)."""
    if m.node_tree is None:  # por si una versión futura deja de crearlo
        m.use_nodes = True
    return m.node_tree


def principled(nombre, color, metal=0.0, rugosidad=0.5, barniz=0.0, barniz_rug=0.06, piel_naranja=0.0,
               reflejo=0.5):
    m = bpy.data.materials.new(nombre)
    nt = _arbol(m)
    b = nt.nodes.get("Principled BSDF")
    b.inputs["Base Color"].default_value = lin(color)
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rugosidad
    b.inputs["Specular IOR Level"].default_value = reflejo  # 0,5 es lo normal en Blender
    b.inputs["Coat Weight"].default_value = barniz
    b.inputs["Coat Roughness"].default_value = barniz_rug
    if piel_naranja > 0:
        # «Piel de naranja» del esmalte: relieve casi invisible, solo en la capa de barniz.
        tc = nt.nodes.new("ShaderNodeTexCoord")
        ruido = nt.nodes.new("ShaderNodeTexNoise")
        ruido.inputs["Scale"].default_value = 180.0
        relieve = nt.nodes.new("ShaderNodeBump")
        relieve.inputs["Strength"].default_value = piel_naranja
        relieve.inputs["Distance"].default_value = 0.002
        nt.links.new(tc.outputs["Object"], ruido.inputs["Vector"])
        nt.links.new(ruido.outputs["Fac"], relieve.inputs["Height"])
        nt.links.new(relieve.outputs["Normal"], b.inputs["Coat Normal"])
    m.diffuse_color = lin(color)  # el color del material en el visor sólido
    m.use_fake_user = True
    return m


def nogal():
    m = principled("nogal", NOGAL[1], 0.0, 0.42, 0.35, 0.12)
    nt = m.node_tree
    b = nt.nodes.get("Principled BSDF")
    tc = nt.nodes.new("ShaderNodeTexCoord")
    onda = nt.nodes.new("ShaderNodeTexWave")
    onda.inputs["Scale"].default_value = 4.0
    onda.inputs["Distortion"].default_value = 14.0  # con poca distorsión parece una cebra [medido]
    onda.inputs["Detail"].default_value = 6.0
    onda.inputs["Detail Scale"].default_value = 2.0
    rampa = nt.nodes.new("ShaderNodeValToRGB")
    rampa.color_ramp.elements[0].color = lin(NOGAL[0])
    rampa.color_ramp.elements[1].color = lin(NOGAL[1])
    nt.links.new(tc.outputs["Object"], onda.inputs["Vector"])
    nt.links.new(onda.outputs["Fac"], rampa.inputs["Fac"])
    nt.links.new(rampa.outputs["Color"], b.inputs["Base Color"])
    return m


def crear(tok):
    """Crea todos los materiales de la biblioteca. Devuelve {nombre: material}."""
    mats = [
        principled("esmalte_verde", tok.color("esmalte", "noche"), 0.0, 0.32, 1.0, 0.04, 0.012),
        principled("esmalte_interior", ESMALTE_INTERIOR, 0.0, 0.60, 0.2),
        principled("laton_cepillado", tok.color("placa"), 1.0, 0.30),
        principled("laton_pulido", tok.color("placa"), 1.0, 0.14),
        principled("pan_de_oro", tok.color("pan-de-oro"), 1.0, 0.24),
        principled("marfil_esfera", MARFIL, 0.0, 0.38, 0.3, 0.08, reflejo=0.3),
        principled("tinta", TINTA, 0.0, 0.55, reflejo=0.0),
        principled("granate_esmalte", tok.color("granate", "noche"), 0.0, 0.30, 1.0, 0.05),
        nogal(),
        principled("fondo_curvo_noche", FONDO["noche"], 0.0, 0.55),
        principled("fondo_curvo_dia", FONDO["dia"], 0.0, 0.80),
        principled("suelo_noche", SUELO["noche"], 0.0, 0.22),  # de noche refleja: «esmalte mojado»
        principled("suelo_dia", SUELO["dia"], 0.0, 0.70),
    ]
    return {m.name: m for m in mats}


NOMBRES = [
    "esmalte_verde", "esmalte_interior", "laton_cepillado", "laton_pulido", "pan_de_oro",
    "marfil_esfera", "tinta", "granate_esmalte", "nogal",
    "fondo_curvo_noche", "fondo_curvo_dia", "suelo_noche", "suelo_dia",
]

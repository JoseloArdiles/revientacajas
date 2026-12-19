# -*- coding: utf-8 -*-
"""
Los colores del juego, leídos del mismo `tokens.toml` que genera el CSS (`cargo xtask tokens`).

Así un cambio de hex en los tokens llega a la interfaz y a los materiales a la vez (plan 5.10.3).
Solo se leen los grupos de `:root` (no las variantes: contraste alto, esmaltes del Tuerto...),
porque el render es siempre el de serie.

    from herrumbre.tokens import Tokens
    tok = Tokens.leer()
    tok.color("placa")            # "#E2BC5E" (igual con cualquier luz)
    tok.color("esmalte", "noche") # "#16332C"
    lin(tok.color("placa"))       # (r, g, b, a) en lineal, lo que esperan los nodos de Blender
"""
import re
import tomllib

from . import TOKENS

_HEX = re.compile(r"^#[0-9A-Fa-f]{6}$")


class Tokens:
    def __init__(self, datos):
        self._t = {}
        for grupo in datos.get("grupo", []):
            for t in grupo.get("tokens", []):
                self._t[t["nombre"]] = t

    @classmethod
    def leer(cls, ruta=TOKENS):
        with open(ruta, "rb") as fh:
            return cls(tomllib.load(fh))

    def color(self, nombre, modo=None):
        """El hex de un token. Con `modo` ("noche" o "dia") elige su lado si el token tiene dos."""
        t = self._t.get(nombre)
        if t is None:
            raise KeyError(f"tokens.toml no tiene el token «{nombre}»")
        if "valor" in t:
            valor = t["valor"]
        elif modo in ("noche", "dia"):
            valor = t[modo]
        else:
            raise ValueError(f"el token «{nombre}» cambia con el modo: hay que decir noche o dia")
        if not _HEX.match(valor):
            raise ValueError(f"el token «{nombre}» no es un color #RRGGBB: {valor}")
        return valor.upper()


def srgb(h):
    """`#RRGGBB` -> (r, g, b) en sRGB, de 0 a 1."""
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))


def lin(h, a=1.0):
    """`#RRGGBB` (sRGB) -> RGBA lineal, que es lo que esperan los nodos de Blender."""
    return tuple((x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4) for x in srgb(h)) + (a,)

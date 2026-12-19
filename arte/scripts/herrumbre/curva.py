# -*- coding: utf-8 -*-
"""
`cubic-bezier(x1, y1, x2, y2)` exacta, como la calcula el navegador.

La apertura 3D tiene que moverse con la misma curva que la interfaz (`--curva-mecanica`,
`cubic-bezier(0.5, 0, 0.1, 1)`; pendiente 11 de la sección de arte). La prueba previa usaba una
aproximación por potencias; aquí se resuelve la curva de verdad: para un tiempo `x` se busca el
parámetro `s` de la Bézier con Newton y, si no converge, por bisección.
"""


def cubic_bezier(x1, y1, x2, y2):
    """Devuelve una función f(x) -> y, con x e y entre 0 y 1."""

    def eje(p1, p2, s):
        # B(s) = 3(1-s)²s·p1 + 3(1-s)s²·p2 + s³   (con P0 = 0 y P3 = 1)
        return 3 * (1 - s) ** 2 * s * p1 + 3 * (1 - s) * s ** 2 * p2 + s ** 3

    def derivada(p1, p2, s):
        return 3 * (1 - s) ** 2 * p1 + 6 * (1 - s) * s * (p2 - p1) + 3 * s ** 2 * (1 - p2)

    def f(x):
        if x <= 0:
            return 0.0
        if x >= 1:
            return 1.0
        s = x
        for _ in range(8):
            error = eje(x1, x2, s) - x
            if abs(error) < 1e-7:
                return eje(y1, y2, s)
            d = derivada(x1, x2, s)
            if abs(d) < 1e-6:
                break
            s -= error / d
        bajo, alto = 0.0, 1.0
        s = x
        for _ in range(60):
            v = eje(x1, x2, s)
            if abs(v - x) < 1e-7:
                break
            if v < x:
                bajo = s
            else:
                alto = s
            s = (bajo + alto) / 2
        return eje(y1, y2, s)

    return f


if __name__ == "__main__":
    curva = cubic_bezier(0.5, 0.0, 0.1, 1.0)
    for i in range(24):
        t = i / 23
        print(f"{i + 1:02d}  t={t:.3f}  progreso={curva(t):.4f}")

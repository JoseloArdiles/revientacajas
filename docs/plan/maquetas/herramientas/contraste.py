"""Comprueba las razones de contraste (WCAG 2.x) de los colores NUEVOS que usan las maquetas.

Los tokens base ya están verificados en direccion-creativa.md §4.1.4; aquí solo se comprueban
las parejas que añaden las maquetas (terciopelo del estuche, metales de las insignias, etc.).

Uso:  python contraste.py
"""


def lum(hex_color: str) -> float:
    h = hex_color.lstrip("#")
    r, g, b = (int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))

    def canal(c: float) -> float:
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    return 0.2126 * canal(r) + 0.7152 * canal(g) + 0.0722 * canal(b)


def razon(a: str, b: str) -> float:
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


PAREJAS = [
    # (descripción, primer plano, fondo, mínimo)
    ("noche: marfil sobre terciopelo", "#F1E8CF", "#12302A", 4.5),
    ("noche: marfil-tenue sobre terciopelo", "#BCC2AC", "#12302A", 4.5),
    ("noche: latón sobre terciopelo", "#E2BC5E", "#12302A", 4.5),
    ("día: marfil sobre terciopelo de día", "#F1E8CF", "#1E463B", 4.5),
    ("día: marfil-tenue sobre terciopelo de día", "#BCC2AC", "#1E463B", 4.5),
    ("día: latón de placa sobre terciopelo de día", "#E2BC5E", "#1E463B", 4.5),
    ("noche: hueco de insignia (borde) sobre terciopelo", "#5E7F73", "#12302A", 3.0),
    ("día: hueco de insignia (borde) sobre terciopelo", "#6E9184", "#1E463B", 3.0),
    ("noche: pestillo echado (hierro) sobre esmalte", "#7D8A84", "#16332C", 3.0),
    ("día: pestillo echado (hierro) sobre esmalte", "#5D6A64", "#D8E4DC", 3.0),
    ("noche: pestillo retirado (latón) sobre esmalte", "#E2BC5E", "#16332C", 3.0),
    ("día: pestillo retirado (bronce) sobre esmalte", "#7A5A10", "#D8E4DC", 3.0),
    ("ambos: tinta sobre esfera de marfil del dial", "#16332C", "#F1E8CF", 4.5),
    ("ambos: tinta sobre placa de latón", "#16332C", "#E2BC5E", 4.5),
    ("noche: línea recorrida (latón) sobre esmalte", "#E2BC5E", "#16332C", 3.0),
    ("noche: línea por recorrer (borde) sobre esmalte", "#8C9C72", "#16332C", 3.0),
    ("día: línea recorrida (bronce) sobre esmalte", "#7A5A10", "#D8E4DC", 3.0),
    ("día: línea por recorrer (borde) sobre esmalte", "#5F7368", "#D8E4DC", 3.0),
    ("noche: nota a lápiz (latón) sobre pizarra", "#E2BC5E", "#0F2621", 4.5),
    ("día: nota a lápiz (bronce) sobre pizarra", "#7A5A10", "#F6F9F4", 4.5),
    ("noche: texto-tenue sobre linea-actual", "#BCC2AC", "#1F3E34", 4.5),
    ("noche: error sobre esmalte-alto", "#FF9A8F", "#1F433A", 4.5),
    ("día: error sobre esmalte-alto", "#A8231B", "#EEF4EF", 4.5),
    ("noche: marfil sobre granate (sello)", "#F1E8CF", "#7A1F2B", 4.5),
    ("día: blanco cálido sobre granate (sello)", "#FFFBF0", "#8B2A36", 4.5),
    ("noche: éxito sobre esmalte-alto", "#86E0A8", "#1F433A", 4.5),
    ("noche: info sobre esmalte-alto", "#8CC8FF", "#1F433A", 4.5),
    ("noche: mem-movido sobre pizarra (gráfico)", "#7E918A", "#0F2621", 3.0),
    ("día: mem-movido sobre pizarra (gráfico)", "#6F8078", "#F6F9F4", 3.0),
    ("noche: mem-mutable sobre pizarra", "#F4975A", "#0F2621", 3.0),
    ("día: mem-mutable sobre pizarra", "#A4470F", "#F6F9F4", 3.0),
    ("contraste alto noche: texto", "#FFFFFF", "#0C221C", 7.0),
    ("contraste alto noche: acento", "#FFD866", "#0C221C", 7.0),
    ("contraste alto día: texto", "#06140F", "#FFFFFF", 7.0),
    ("contraste alto día: acento", "#5A3E00", "#FFFFFF", 7.0),
]


def main() -> None:
    fallos = 0
    for desc, fg, bg, minimo in PAREJAS:
        r = razon(fg, bg)
        ok = r >= minimo
        fallos += not ok
        estado = "cumple" if ok else "NO CUMPLE"
        print(f"{r:5.2f}:1  (mín. {minimo})  {estado:9}  {desc}  {fg} sobre {bg}")
    print(f"\n{len(PAREJAS) - fallos} de {len(PAREJAS)} parejas cumplen.")


if __name__ == "__main__":
    main()

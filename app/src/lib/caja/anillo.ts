// El anillo del dial, con el esmalte que se lleva puesto, sobre un fotograma de la puerta (plan 3.11.2).
//
// En los renders el anillo es de latón, y hacer un render por esmalte pesaría doce veces más. Como la cámara mira de
// frente y sin perspectiva, basta con saber cuánto ha girado la puerta: cada círculo se ve como una elipse. Lo que
// sobresale de la puerta, la esfera y el pomo, tapa parte del anillo al girar, así que se deja sin pintar.
import type { Anclaje, Recurso } from './apertura.ts';

interface Elipse {
	x: number;
	y: number;
	rx: number;
	ry: number;
}

/** Hasta dónde llega el esmalte, en partes del radio del anillo: lo mismo que en el SVG. Por fuera queda el latón. */
const ESMALTE = 87.5 / 95;
/** El índice granate de arriba, un triángulo que va sobre el esmalte: la punta y su medio ancho donde el esmalte acaba. */
const INDICE = { punta: 0.862, ancho: 0.03 };

/**
 * Dónde se ve un círculo de la puerta cuando ha girado: `u` es lo que hay de la bisagra a su centro, y `sale`, lo que
 * sobresale hacia quien mira, que al girar se va hacia la izquierda.
 */
export function girado(circulo: Anclaje, bisagra: Anclaje, grados: number, fondo = circulo.fondo): Elipse {
	const [seno, coseno] = [Math.sin((grados * Math.PI) / 180), Math.cos((grados * Math.PI) / 180)];
	const sale = (bisagra.fondo ?? 0) - (fondo ?? 0);
	return {
		x: bisagra.x + (circulo.x - bisagra.x) * coseno - sale * seno,
		y: circulo.y,
		rx: (circulo.r ?? 0) * coseno,
		ry: circulo.r ?? 0
	};
}

/** Pinta el anillo del `fotograma` (desde 0) en el lienzo. No hace nada si la receta no dice dónde está el dial. */
export function esmaltar(lienzo: HTMLCanvasElement, recurso: Recurso, fotograma: number, color: string) {
	const { dial, dial_esfera: esfera, dial_pomo: pomo, bisagra } = recurso.anclajes ?? {};
	const grados = recurso.grados?.[fotograma];
	const ctx = lienzo.getContext('2d');
	if (!ctx || grados === undefined || !dial?.r || !esfera || !pomo || !bisagra) return;
	const anillo = girado(dial, bisagra, grados);
	// Casi de canto ya no se ve.
	if (anillo.rx < 3) return;

	const [ancho] = recurso.anclajes_base ?? recurso.tam_2x;
	const [x0, y0, x1] = recurso.recorte ?? [0, 0, ancho];
	const escala = lienzo.width / (x1 - x0);
	ctx.save();
	ctx.scale(escala, escala);
	ctx.translate(-x0, -y0);
	/** Deja fuera lo que tapa una pieza que va de `a` a `b`: las dos elipses y lo que hay entre ellas. */
	const sin = (a: Elipse, b: Elipse) => {
		const [izquierda, derecha] = a.x < b.x ? [a, b] : [b, a];
		ctx.beginPath();
		ctx.rect(x0, y0, x1 - x0, lienzo.height / escala);
		ctx.moveTo(izquierda.x, izquierda.y + izquierda.ry);
		ctx.ellipse(izquierda.x, izquierda.y, izquierda.rx, izquierda.ry, 0, Math.PI / 2, (Math.PI * 3) / 2);
		ctx.ellipse(derecha.x, derecha.y, derecha.rx, derecha.ry, 0, -Math.PI / 2, Math.PI / 2);
		ctx.closePath();
		ctx.clip('evenodd');
	};
	sin(girado(esfera, bisagra, grados, dial.fondo), girado(esfera, bisagra, grados));
	sin(girado(pomo, bisagra, grados, esfera.fondo), girado(pomo, bisagra, grados));

	ctx.beginPath();
	ctx.ellipse(anillo.x, anillo.y, anillo.rx * ESMALTE, anillo.ry * ESMALTE, 0, 0, Math.PI * 2);
	// El índice, que está encima del esmalte.
	ctx.moveTo(anillo.x, anillo.y - anillo.ry * INDICE.punta);
	ctx.lineTo(anillo.x - anillo.rx * INDICE.ancho, anillo.y - anillo.ry * ESMALTE);
	ctx.lineTo(anillo.x + anillo.rx * INDICE.ancho, anillo.y - anillo.ry * ESMALTE);
	ctx.closePath();
	ctx.fillStyle = color;
	ctx.fill('evenodd');
	ctx.restore();
}

// La ciudad del plano de la Línea 1 (ART-U16, plan 4.5.1), dibujada por código: siempre sale igual, porque el azar
// tiene semilla. Sin dependencias, desde la raíz del repositorio:
//
//   node arte/svg/plano/generar.mjs
//
// Escribe `app/src/lib/plano/ciudad.ts`: dónde está cada parada, la vía de una a otra y las manzanas de alrededor.
// Los colores no están aquí: los pone el componente, y así el plano cambia solo de noche a día.
//
// Es un esquema y no un mapa, pero respeta la geografía de la ciudad (plan 1.10.1): la estación y las vías del tren,
// al norte; el mar, al sur, con el Puerto; y el Banco Central, en el centro de todo, al otro lado del río.
import { writeFileSync } from 'node:fs';

const SALIDA = new URL('../../../app/src/lib/plano/ciudad.ts', import.meta.url);

/** El tamaño del dibujo. En pantalla se estira un poco a lo alto si es estrecho, y por eso no hay círculos. */
const ANCHO = 1200;
const ALTO = 780;

/**
 * La línea, de punta a punta. Con nombre, una parada; sin él, una curva. `lado` es dónde va su rótulo: debajo del
 * disco, a su derecha o a su izquierda.
 */
const LINEA = [
	{ parada: 0, x: 85, y: 150 },
	{ parada: 1, x: 240, y: 150 },
	{ parada: 2, x: 395, y: 150 },
	{ x: 440, y: 150 },
	{ x: 482, y: 192 },
	{ x: 482, y: 318 },
	{ x: 440, y: 360 },
	{ parada: 3, x: 345, y: 360 },
	{ parada: 4, x: 190, y: 360 },
	{ x: 88, y: 360 },
	{ x: 46, y: 402 },
	{ x: 46, y: 578 },
	{ x: 88, y: 620 },
	{ parada: 5, x: 160, y: 620 },
	{ parada: 6, x: 315, y: 620 },
	{ parada: 7, x: 470, y: 620 },
	{ parada: 8, x: 618, y: 620 },
	{ parada: 9, x: 800, y: 620 },
	{ parada: 10, x: 960, y: 620 },
	{ x: 1084, y: 620 },
	{ x: 1126, y: 578 },
	{ parada: 11, x: 1126, y: 487, lado: 'izquierda' },
	{ parada: 12, x: 1126, y: 305, lado: 'izquierda' },
	{ x: 1126, y: 192 },
	{ x: 1084, y: 150 },
	{ parada: 13, x: 1035, y: 150 },
	{ parada: 14, x: 885, y: 150 },
	{ x: 852, y: 150 },
	{ x: 810, y: 192 },
	{ parada: 15, x: 810, y: 345, lado: 'derecha' },
	{ x: 810, y: 388 },
	{ x: 768, y: 430 },
	{ parada: 'banco', x: 610, y: 430 }
];

/** El río, desde las colinas hasta el mar: sus nudos y los tiradores de cada curva. */
const RIO = [
	[706, -10],
	[[690, 90], [772, 160], [762, 262]],
	[[752, 360], [744, 420], [736, 480]],
	[[728, 550], [708, 560], [708, 640]],
	[[708, 690], [708, 700], [708, 726]]
];
/** La costa, con los muelles del Puerto, la bocana del río y la bahía. */
const MAR =
	'M-20 692H56V712H76V752H96V712H134V760H154V712H196V752H216V712H352L376 736H640L660 716H756L776 736H996L1050 682H1220V800H-20Z';
const VIAS = 40;
const PARQUES = [
	{ x: 214, y: 462, w: 150, h: 92 },
	{ x: 878, y: 462, w: 86, h: 88 },
	{ x: 560, y: 66, w: 92, h: 78 },
	{ x: 938, y: 246, w: 66, h: 90 }
];
/** La explanada del Banco Central. */
const PLAZA = { x: 502, y: 258, w: 216, h: 262 };

// --- Cuentas -------------------------------------------------------------------------------------------------------

/** Azar con semilla (mulberry32): números de 0 a 1. */
function azar(semilla) {
	return () => {
		semilla = (semilla + 0x6d2b79f5) | 0;
		let t = Math.imul(semilla ^ (semilla >>> 15), 1 | semilla);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
	};
}

const redondo = (n) => Math.round(n * 10) / 10;

/** Los puntos de una curva de Bézier cúbica. */
function curva([ax, ay], [bx, by], [cx, cy], [dx, dy]) {
	return Array.from({ length: 25 }, (_, i) => {
		const t = i / 24;
		const [a, b, c, d] = [(1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3];
		return [a * ax + b * bx + c * cx + d * dx, a * ay + b * by + c * cy + d * dy];
	});
}

const cauce = [];
let desde = RIO[0];
for (const [b, c, d] of RIO.slice(1)) {
	cauce.push(...curva(desde, b, c, d));
	desde = d;
}

/** La distancia de un rectángulo a un segmento, por muestreo: de sobra para apartar manzanas. */
function distancia({ x, y, w, h }, [ax, ay], [bx, by]) {
	const pasos = Math.max(1, Math.ceil(Math.hypot(bx - ax, by - ay) / 3));
	let menor = Infinity;
	for (let i = 0; i <= pasos; i++) {
		const px = ax + ((bx - ax) * i) / pasos;
		const py = ay + ((by - ay) * i) / pasos;
		const dx = Math.max(x - px, 0, px - x - w);
		const dy = Math.max(y - py, 0, py - y - h);
		menor = Math.min(menor, Math.hypot(dx, dy));
	}
	return menor;
}

const tramosDe = (puntos) => puntos.slice(1).map((p, i) => [puntos[i], p]);
const vias = tramosDe(LINEA.map(({ x, y }) => [x, y]));
const rio = tramosDe(cauce);
const pisa = (a, b, margen) =>
	a.x < b.x + b.w + margen && b.x < a.x + a.w + margen && a.y < b.y + b.h + margen && b.y < a.y + a.h + margen;

/** Si ahí se puede edificar: lejos del agua, de las dos vías, de los parques y de la explanada del Banco. */
function cabe(m) {
	if (m.x < 16 || m.x + m.w > ANCHO - 16 || m.y < 14 || m.y + m.h > 724) return false;
	if (m.x < 372 && m.y + m.h > 686) return false;
	if (m.x + m.w > 1010 && m.y + m.h > 672) return false;
	if (m.y - 9 < VIAS && m.y + m.h + 9 > VIAS) return false;
	if ([...PARQUES, PLAZA].some((p) => pisa(m, p, 7))) return false;
	return vias.every(([a, b]) => distancia(m, a, b) > 13) && rio.every(([a, b]) => distancia(m, a, b) > 32);
}

/** Una manzana que tropieza se parte en dos, y cada mitad, en otras dos: así las calles siguen el agua y la vía. */
function acomodar(m, veces = 2) {
	if (cabe(m)) return [m];
	if (veces === 0) return [];
	const partes =
		m.w > m.h
			? [
					{ ...m, w: m.w / 2 - 3 },
					{ ...m, x: m.x + m.w / 2 + 3, w: m.w / 2 - 3 }
				]
			: [
					{ ...m, h: m.h / 2 - 3 },
					{ ...m, y: m.y + m.h / 2 + 3, h: m.h / 2 - 3 }
				];
	return partes.filter((p) => p.w > 13 && p.h > 11).flatMap((p) => acomodar(p, veces - 1));
}

function manzanas() {
	const al = azar(1908);
	const todas = [];
	let y = 15;
	while (y < 724) {
		// Un ensanche: dos o tres filas que comparten sus calles de arriba abajo.
		const filas = Array.from({ length: 2 + Math.floor(al() * 2) }, () => 25 + al() * 16);
		const columnas = [];
		for (let x = 16; x < ANCHO - 20; ) {
			const w = 40 + al() * 46;
			columnas.push([x, w]);
			x += w + (al() < 0.16 ? 15 : 8);
		}
		for (const h of filas) {
			for (const [x, w] of columnas) todas.push(...acomodar({ x, y, w, h }));
			y += h + 7;
		}
		y += 5;
	}
	return todas;
}

/** Los árboles de los parques, al tresbolillo: cada fila es una línea de puntos, uno cada 18. */
function arboles() {
	const filas = [];
	for (const { x, y, w, h } of PARQUES) {
		for (let fila = 0; 12 + fila * 15 < h - 4; fila++) {
			const sangria = 12 + (fila % 2) * 9;
			filas.push(`M${x + sangria} ${y + 12 + fila * 15}h${Math.floor((w - 8 - sangria) / 18) * 18 + 1}`);
		}
	}
	return filas.join('');
}

const rect = ({ x, y, w, h }) => {
	const [a, b, c, d] = [x, y, w, h].map(Math.round);
	return `M${a} ${b}h${c}v${d}h-${c}z`;
};

// --- La vía ---------------------------------------------------------------------------------------------------------

/** De una parada a la siguiente, con las curvas redondeadas. */
function tramos() {
	const salida = [];
	const RADIO = 20;
	let d = '';
	LINEA.forEach((p, i) => {
		if (p.parada !== undefined) {
			if (d) salida.push(d + `L${p.x} ${p.y}`);
			d = `M${p.x} ${p.y}`;
			return;
		}
		const hacia = (q) => {
			const largo = Math.hypot(q.x - p.x, q.y - p.y);
			const r = Math.min(RADIO, largo / 2);
			return `${redondo(p.x + ((q.x - p.x) / largo) * r)} ${redondo(p.y + ((q.y - p.y) / largo) * r)}`;
		};
		d += `L${hacia(LINEA[i - 1])}Q${p.x} ${p.y} ${hacia(LINEA[i + 1])}`;
	});
	return salida;
}

const paradas = LINEA.filter((p) => p.parada !== undefined);
const texto = `// Generado por arte/svg/plano/generar.mjs: no se edita a mano.

export const ANCHO = ${ANCHO};
export const ALTO = ${ALTO};

export type Lado = 'abajo' | 'derecha' | 'izquierda';

/** Dónde está cada parada, en orden, y a qué lado del disco va su rótulo. */
export const LUGARES: { x: number; y: number; lado: Lado }[] = [
${paradas.map(({ x, y, lado = 'abajo' }) => `\t{ x: ${x}, y: ${y}, lado: '${lado}' }`).join(',\n')}
];

/** La vía de cada parada a la siguiente. */
export const TRAMOS = [
${tramos()
	.map((d) => `\t'${d}'`)
	.join(',\n')}
];

export const RIO = 'M${RIO[0].join(' ')}${RIO.slice(1)
	.map((c) => 'C' + c.map((p) => p.join(' ')).join(' '))
	.join('')}';
export const MAR = '${MAR}';
export const PARQUES = '${PARQUES.map(rect).join('')}';
export const ARBOLES = '${arboles()}';
export const MANZANAS =
	'${manzanas().map(rect).join('')}';
`;
writeFileSync(SALIDA, texto);
console.log(`ciudad.ts: ${texto.length} bytes, ${manzanas().length} manzanas`);

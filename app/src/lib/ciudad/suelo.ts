// Lo que hay entre los edificios de la maqueta: el río, el mar, la vía del tren, las calles y las casas de Herrumbre.
//
// Está donde dice el plan (1.10.1): la estación arriba, junto a la vía por la que se llega; el mar y los muelles, abajo; y
// el Banco Central, en medio. Las casas no están dibujadas una a una: se reparten por las manzanas, siempre igual, y se
// quita la que caiga en el agua o delante de un edificio.
import type { Parada } from '#lib/nucleo/motor.ts';
import { APLASTADO, enElDibujo, enElSuelo, trazo, type Punto } from './axonometria.ts';
import { edificioDe, ESCALA, type Edificio } from './edificios.ts';

export const ANCHO = 1600;
export const ALTO = 1000;

/** El sitio de cada parada: la esquina de su suelo, delante a la izquierda. */
export const SITIOS: Record<string, Punto> = {
	0: [84, 216],
	1: [330, 288],
	2: [600, 290],
	3: [478, 484],
	4: [1090, 250],
	5: [112, 860],
	6: [84, 524],
	7: [284, 606],
	8: [308, 806],
	9: [496, 684],
	10: [1392, 604],
	11: [1346, 806],
	12: [664, 842],
	13: [1238, 456],
	14: [1076, 626],
	15: [1062, 890],
	banco: [654, 572]
};

/** Lo que ocupa un edificio en el dibujo, y dónde empieza su letrero. */
export interface Hueco {
	x: number;
	y: number;
	ancho: number;
	alto: number;
	/** Dónde va su letrero: en el medio, debajo de lo que tenga delante. */
	letrero: Punto;
}

/** Lo que sube el dibujo desde su esquina, y lo que baja hasta la última línea de lo que tiene delante. */
const alturas = ({ ancho, fondo, alto, delante }: Edificio) => ({
	arriba: Math.max(alto * 0.88 + fondo * 0.2, fondo * 0.583 + 20) * ESCALA,
	abajo: (ancho * 0.17 + delante * 0.583) * ESCALA
});

export function huecoDe(parada: Parada): Hueco {
	const [x, y] = SITIOS[parada]!;
	const edificio = edificioDe(parada);
	const { ancho, fondo } = edificio;
	const { arriba, abajo } = alturas(edificio);
	return {
		x,
		y: y - arriba,
		ancho: (ancho * 0.94 + fondo * 0.342) * ESCALA,
		alto: arriba + abajo,
		// El de la derecha del todo se corre lo justo para no salirse con la maqueta encogida.
		letrero: [Math.min(x + ancho * 0.5 * ESCALA, ANCHO - 155), y + abajo]
	};
}

/** Lo que hay que enseñar de un edificio suelto, con sus farolas y su obra: por la izquierda y por arriba sobresalen. */
export function recuadroDe(edificio: Edificio) {
	const { arriba, abajo } = alturas(edificio);
	const [izquierda, encima] = [edificio.sale ?? 44, 16];
	return {
		x: -izquierda,
		y: Math.round(-arriba - encima),
		ancho: Math.round(izquierda + (edificio.ancho * 0.94 + edificio.fondo * 0.342) * ESCALA + 34),
		alto: Math.round(encima + arriba + abajo + 16)
	};
}

export const RIO = 'M905 -20C915 60 1030 120 1040 230C1050 340 1035 430 1020 520C1005 610 985 680 960 760C945 810 940 860 930 1010';
/** Por dónde va el centro del río a cada altura del dibujo. */
const CAUCE: Punto[] = [[905, -20], [958, 80], [1022, 160], [1040, 230], [1040, 380], [1020, 520], [994, 640], [960, 760], [942, 850], [930, 1010]];
const centroDelRio = (y: number) => {
	const i = Math.max(1, CAUCE.findIndex(([, hasta]) => y <= hasta));
	const [[x1, y1], [x2, y2]] = [CAUCE[i - 1]!, CAUCE[i]!];
	return x1 + ((x2 - x1) * (y - y1)) / (y2 - y1);
};

/** La orilla del mar, de izquierda a derecha: muelles rectos, en la dirección de las calles. */
const COSTA: Punto[] = [[-20, 838], [290, 908], [312, 872], [556, 927], [570, 903], [900, 977], [986, 836], [1262, 898], [1276, 874], [1620, 952]];
export const MAR = trazo([...COSTA, [1620, 1020], [-20, 1020]]);
/** El canto de piedra del muelle, que baja hasta el agua. */
export const MUELLE = trazo([...COSTA, ...COSTA.map(([x, y]): Punto => [x, y + 11]).reverse()]);
const costaEn = (x: number) => {
	const i = Math.max(1, COSTA.findIndex(([hasta]) => x <= hasta));
	const [[x1, y1], [x2, y2]] = [COSTA[i - 1]!, COSTA[i]!];
	return x1 === x2 ? y1 : y1 + ((y2 - y1) * (x - x1)) / (x2 - x1);
};

export const VIA = 'M-20 88L150 126C270 153 330 112 460 98C800 62 1200 74 1620 36';
/** Las dos avenidas que cruzan el río, con las vías del tranvía. */
export const AVENIDAS = 'M776 278L1620 469M836 652L1620 829';
/** Sus puentes, y el del tren: el tablero y el pretil que se ve. */
const puente = (x: number, y: number, largo: number, ancho: number) => {
	const [lx, ly] = [largo * 0.94, largo * 0.212];
	const [ax, ay] = [ancho * 0.342, -ancho * 0.583];
	return {
		tablero: trazo([[x, y], [x + lx, y + ly], [x + lx + ax, y + ly + ay], [x + ax, y + ay]]),
		pretil: trazo([[x, y - 5], [x + lx, y + ly - 5], [x + lx, y + ly + 6], [x, y + 6]])
	};
};
export const PUENTES = [puente(978, 336, 128, 36), puente(926, 685, 122, 36)];

export const BARCOS =
	'M352 966h38l-7 9h-26zM368 962v-30l16 30zM364 962v-22l-11 22zM700 966h60l-8 10h-44zM716 966v-9h24v9zM722 956v-12h7v12zM1330 962h36l-6 8h-24zM1345 958v-27l15 27z';

/** Lo que hay en una fila de manzanas, de atrás hacia delante. */
export interface Capa {
	/** Dónde está la fila en la ciudad: lo de más al sur va delante. */
	y: number;
	lado: string;
	frente: string;
	alto: string;
	teja: string;
	tejaLado: string;
	ventanas: string;
	copas: string;
}

/** Siempre el mismo azar: la ciudad es la misma en cada visita. */
function azar(semilla: number) {
	let s = semilla;
	return () => (s = (s * 16807) % 2147483647) / 2147483647;
}

const [MANZANA_X, MANZANA_Y, CALLE] = [94, 58, 25];
/** Dónde hay un parque: la manzana de esos puntos. */
const PARQUES: Punto[] = [[820, 760], [250, 380], [1460, 330], [905, 420]];

function trazarCiudad() {
	const paradas: Parada[] = [...Array.from({ length: 16 }, (_, i) => i), 'banco'];
	const huecos = paradas.map(huecoDe);
	const PARA_EL_LETRERO = 48;
	/** Está libre: ni lo tapa un edificio, ni tapa él a ninguno, ni a su letrero. */
	const libre = (x1: number, y1: number, x2: number, y2: number) =>
		huecos.every((h) => x2 < h.x - 8 || x1 > h.x + h.ancho + 8 || y2 < h.y - 4 || y1 > h.y + h.alto + PARA_EL_LETRERO);
	const enSeco = (x: number, y: number, margen: number) =>
		Math.abs(x - centroDelRio(y)) > 32 + margen && y < costaEn(x) - margen && !(y > 700 && x > 895 && x < 990);
	const enLaVia = (x: number, y: number) => Math.abs(y - (x < 200 ? 100 + (x + 20) * 0.2 : x < 460 ? 122 : 98 - (x - 460) * 0.05)) < 20;
	const enLaAvenida = (x: number, y: number) =>
		(x > 760 && Math.abs(y - (292 + (x - 838) * 0.2266)) < 22) || (x > 820 && Math.abs(y - (668 + (x - 905) * 0.2253)) < 22);

	const manzanas: string[] = [];
	const parques: string[] = [];
	const capas: Capa[] = [];
	for (let fila = -10; fila < 20; fila++) {
		const y = fila * (MANZANA_Y + CALLE);
		const capa: Capa = { y, lado: '', frente: '', alto: '', teja: '', tejaLado: '', ventanas: '', copas: '' };
		for (let columna = -2; columna < 20; columna++) {
			const suerte = azar(9000 + fila * 137 + columna * 31);
			for (let i = 0; i < 5; i++) suerte();
			// Una fila sí y otra no van corridas: las calles no cruzan la ciudad de una punta a otra.
			const x = columna * (MANZANA_X + CALLE) + (((fila % 3) + 3) % 3) * 34;
			const esquinas = [[x, y], [x + MANZANA_X, y], [x + MANZANA_X, y - MANZANA_Y], [x, y - MANZANA_Y]].map(([a, b]) => enElDibujo(a!, b!));
			const seVe = esquinas.some(([a, b]) => a > -60 && a < ANCHO + 60 && b > -60 && b < ALTO + 60);
			if (!seVe || !esquinas.every(([a, b]) => enSeco(a, b, 4))) continue;
			const [mx, my] = enElDibujo(x + MANZANA_X / 2, y - MANZANA_Y / 2);
			const cruza = [...esquinas, [mx, my] as const].some(([a, b]) => enLaVia(a, b) || enLaAvenida(a, b));
			if (PARQUES.some((p) => dentro(enElSuelo(p), x, y))) {
				parques.push(trazo(esquinas));
				for (let i = 0; i < 10; i++) {
					const [a, b] = enElDibujo(x + 8 + (i % 5) * 19 + suerte() * 6, y - 14 - Math.floor(i / 5) * 26 - suerte() * 6);
					if (libre(a - 8, b - 18, a + 8, b)) capa.copas += copa(a, b, 6.5 + suerte() * 2.5);
				}
				continue;
			}
			if (cruza) continue;
			manzanas.push(trazo(esquinas));
			const cuantas = 2 + Math.floor(suerte() * 2);
			for (let i = 0; i < cuantas; i++) {
				const paso = MANZANA_X / cuantas;
				const [w, d, h] = [paso - 5 - suerte() * 5, 26 + suerte() * 20, 13 + suerte() * 17];
				const u = x + 3 + i * paso;
				const v = y - 5 - suerte() * 6;
				const dosAguas = suerte() < 0.55;
				const casa = levantarCasa(u, v, w, d, h, dosAguas ? 8 + suerte() * 4 : 0);
				if (!libre(...casa.sitio)) continue;
				capa.lado += casa.lado;
				capa.frente += casa.frente;
				capa.alto += casa.alto;
				capa.teja += casa.teja;
				capa.tejaLado += casa.tejaLado;
				if (suerte() < 0.4) capa.ventanas += casa.ventana(suerte());
			}
			if (suerte() < 0.5) {
				const [a, b] = enElDibujo(x + MANZANA_X + 8, y - 6 - suerte() * 30);
				if (libre(a - 6, b - 16, a + 6, b) && enSeco(a, b, 8)) capa.copas += copa(a, b, 5.5);
			}
		}
		capas.push(capa);
	}
	return { manzanas: manzanas.join(''), parques: parques.join(''), capas: capas.filter((c) => c.frente || c.copas) };
}

const dentro = ([px, py]: Punto, x: number, y: number) =>
	px > x - CALLE / 2 && px < x + MANZANA_X + CALLE / 2 && py < y + CALLE / 2 && py > y - MANZANA_Y - CALLE / 2;

const r1 = (n: number) => Math.round(n * 10) / 10;
/** La copa de un árbol, con su sombra en el suelo aparte. */
const copa = (x: number, y: number, r: number) =>
	`M${r1(x - r)} ${r1(y - r)}a${r1(r)} ${r1(r)} 0 1 1 ${r1(2 * r)} 0a${r1(r)} ${r1(r)} 0 1 1 ${r1(-2 * r)} 0Z`;

function levantarCasa(x: number, y: number, w: number, d: number, h: number, cumbrera: number) {
	const p = (a: number, b: number, z: number): Punto => {
		const [sx, sy] = enElDibujo(a, b);
		return [sx, sy - z * 0.88];
	};
	const [x2, y2] = [x + w, y - d];
	const [, abajo] = p(x2, y, 0);
	const [derecha] = p(x2, y2, 0);
	const [izquierda] = p(x, y, 0);
	const [, arriba] = p(x, y2, h + cumbrera);
	const medio = (y + y2) / 2;
	return {
		sitio: [izquierda, arriba, derecha, abajo] as const,
		lado: trazo(cumbrera ? [p(x2, y, 0), p(x2, y, h), p(x2, medio, h + cumbrera), p(x2, y2, h), p(x2, y2, 0)] : [p(x2, y, 0), p(x2, y, h), p(x2, y2, h), p(x2, y2, 0)]),
		frente: trazo([p(x, y, 0), p(x, y, h), p(x2, y, h), p(x2, y, 0)]),
		alto: cumbrera ? '' : trazo([p(x, y, h), p(x2, y, h), p(x2, y2, h), p(x, y2, h)]),
		// Las dos aguas: la de delante, a la luz.
		teja: cumbrera ? trazo([p(x, y, h), p(x2, y, h), p(x2, medio, h + cumbrera), p(x, medio, h + cumbrera)]) : '',
		tejaLado: cumbrera ? trazo([p(x, y2, h), p(x2, y2, h), p(x2, medio, h + cumbrera), p(x, medio, h + cumbrera)]) : '',
		ventana: (cual: number) => {
			const u = x + 4 + cual * (w - 12);
			return trazo([p(u, y, h * 0.35), p(u, y, h * 0.75), p(u + 5, y, h * 0.75), p(u + 5, y, h * 0.35)]);
		}
	};
}

export const CIUDAD = trazarCiudad();

/** Dónde va cada edificio entre las filas de casas: detrás de las que tiene al sur. */
export const alSur = (parada: Parada): number => enElSuelo(SITIOS[parada]!)[1];

/** La rosa de los vientos, tumbada en el agua: el norte no cae justo arriba. */
export const rosa = (cx: number, cy: number, r: number) => {
	const en = (grados: number, radio: number): Punto => {
		const [x, y] = enElDibujo(radio * Math.sin((grados * Math.PI) / 180), -radio * Math.cos((grados * Math.PI) / 180));
		return [cx + x, cy + y];
	};
	return {
		cerco: `M${r1(cx - r)} ${cy}a${r} ${r1(r * APLASTADO)} 0 1 1 ${2 * r} 0a${r} ${r1(r * APLASTADO)} 0 1 1 ${-2 * r} 0Z`,
		punta: trazo([0, 45, 90, 135, 180, 225, 270, 315].map((g) => en(g, g % 90 ? r * 0.3 : r * 1.25))),
		canto: [0, 90, 180, 270].map((g) => trazo([[cx, cy], en(g, r * 1.25), en(g + 45, r * 0.3)])).join(''),
		norte: en(0, r * 1.75)
	};
};

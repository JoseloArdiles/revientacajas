// Los 17 edificios de la maqueta (ART-T06 y T08, plan 4.5.1): los mismos del plano (`plano/edificios.ts`), con sus
// medidas y sus adornos, levantados en axonometría. Y, en cada uno, su obra (plan 3.11.4): lo que hay antes de pagarla y
// lo que se ve después.
//
// Todos se apoyan en (0, 0), la esquina del suelo de delante a la izquierda.
import type { Parada } from '#lib/nucleo/motor.ts';
import { arco, cuadro, Delineante, portal, rejilla, type Pieza, type Punto } from './axonometria.ts';

/** Lo que mide en el dibujo una unidad de un edificio. */
export const ESCALA = 1.75;

export interface Edificio {
	piezas: readonly Pieza[];
	/** Lo de su obra: antes de pagarla, si se nota algo, y ya pagada. */
	sin: readonly Pieza[];
	con: readonly Pieza[];
	/** Dónde sale la mancha de herrumbre, en el tejado. */
	oxido: Punto;
	/** Lo que ocupa: el ancho de la fachada, el fondo, lo más alto y lo que sale por delante de ella. */
	ancho: number;
	fondo: number;
	alto: number;
	delante: number;
	/** Lo que sobresale su obra por la izquierda: el faro está al final del muelle. */
	sale?: number;
	/** El farol del faro, para que su luz gire alrededor. */
	foco?: Punto;
}

interface Receta {
	ancho?: number;
	fondo: number;
	alto: number;
	delante?: number;
	sale?: number;
	foco?: readonly [number, number, number];
	oxido: readonly [number, number, number];
	levantar: (d: Delineante) => void;
	sin?: (d: Delineante) => void;
	con: (d: Delineante) => void;
}

const serie = (n: number) => Array.from({ length: n }, (_, i) => i);
/** Una bandera en su mástil. */
const bandera = (d: Delineante, u: number, v: number, z: number, alto = 12) =>
	d
		.cable('hilo', [[u, v, z], [u, v, z + alto]])
		.cara('granate frente', [[u, v, z + alto], [u + 10, v, z + alto - 0.5], [u + 7, v, z + alto - 3], [u + 10, v, z + alto - 6], [u, v, z + alto - 6]]);
/** Las agujas de un reloj a las diez y diez. */
const agujas = (u: number, z: number, r: number): Punto[] => [
	[u - r * 0.62, z + r * 0.36],
	[u, z],
	[u + r * 0.5, z + r * 0.5]
];
/** Una cúpula de cebolla, vista de pie: la misma de cualquier lado. */
const CEBOLLA: Punto[] = [
	[-7, 0], [-9.5, -4], [-9.8, -8], [-8, -12], [-4, -16], [-1.4, -21], [0, -27],
	[1.4, -21], [4, -16], [8, -12], [9.8, -8], [9.5, -4], [7, 0]
];
const cebolla = (d: Delineante, u: number, v: number, z: number, t: number) => {
	const crece = (p: Punto): Punto => [p[0] * t, p[1] * t];
	d.dePie('tejado frente', u, v, z, [CEBOLLA.map(crece)]);
	d.dePie('sombra', u, v, z, [[[2, 0], [3.4, -5], [3, -10], [1.6, -15], [0.4, -20], [0, -27], [1.4, -21], [4, -16], [8, -12], [9.8, -8], [9.5, -4], [7, 0]].map((p) => crece(p as [number, number]))]);
	d.dePie('oro', u, v, z, [[[0, -26 * t], [0, -26 * t - 5]]], false);
};
/** Un arbolito en su maceta. */
const maceta = (d: Delineante, u: number, v: number, z: number) =>
	d.caja('ladrillo', u - 1.5, v, z, 3, 3, 3).bola('planta', [u, v + 1.5, z + 5.5, 2.8]);

const RECETAS: Record<string, Receta> = {
	// La nave de la estación, con su abanico de cristal; detrás pasa la vía del tren nocturno.
	0: {
		fondo: 58,
		alto: 60,
		delante: 20,
		oxido: [52, 40, 46],
		levantar(d) {
			d.caja('piedra', 4, 4, 0, 72, 40, 22).caja('tejado', 2, 2, 22, 76, 44, 3);
			d.ventanas(4, ...rejilla(7, 5, 1, 2, 8, 5, 0, 8.5), ...rejilla(65, 5, 1, 2, 8, 5, 0, 8.5));
			d.ventanasDelLado(76, ...rejilla(9, 5, 3, 2, 7, 5, 12, 8.5));
			d.prisma('teja', [[18, 0], ...arco(40, 28, 22, 22, 180, 0, 14), [62, 0]], 0, 56);
			d.enFrente('claro frente', 0, [[20, 0], ...arco(40, 28, 20, 20, 180, 0, 14), [60, 0]]);
			// El abanico: gajos de cristal alrededor del centro.
			d.ventanas(
				0,
				...serie(6).map((i): Punto[] => [
					[40 + 2 * Math.cos((Math.PI * (i + 0.5)) / 6), 27 + 2 * Math.sin((Math.PI * (i + 0.5)) / 6)],
					...arco(40, 27, 16.5, 16.5, i * 30 + 2, i * 30 + 28, 3)
				]),
				...rejilla(24, 15, 3, 1, 10, 9, 11.2, 0)
			);
			d.enFrente('hueco', 0, portal(34, 0, 12, 12));
			d.linea('oro', 0, [[18, 28], ...arco(40, 28, 22, 22, 180, 0, 14), [62, 28]]);
			d.prisma('piedra', [[34, 48], [34, 55], ...arco(40, 55, 6, 5, 180, 0, 6), [46, 48]], -1, 5);
			d.enFrente('marfil', -1, arco(40, 54, 4, 4, 0, 360, 16)).linea('aguja', -1, agujas(40, 54, 4));
		},
		// Los cristales limpios de la marquesina, con su luz sobre el andén.
		con(d) {
			d.cara('charco', [[-2, -20, 0], [84, -20, 0], [84, 0, 0], [-2, 0, 0]]);
			d.cable('columna', ...[4, 22, 58, 76].map((u) => [[u, -14, 0], [u, -14, 15]] as [number, number, number][]));
			d.caja('oroviejo', 0, -16, 15, 80, 17, 2);
			d.cara('vidriera', [[0, -16, 17], [80, -16, 17], [80, 1, 17], [0, 1, 17]]);
			d.cable('oro', ...serie(9).map((i) => [[i * 10, -16, 17], [i * 10, 1, 17]] as [number, number, number][]));
			d.bola('bombilla', ...[13, 31, 49, 67].map((u) => [u, -16, 13.4, 1.6] as const));
		}
	},
	// La oficina de apartados: una fachada que es toda casilleros.
	1: {
		fondo: 42,
		alto: 52,
		delante: 16,
		oxido: [52, 22, 52],
		levantar(d) {
			d.caja('muro', 12, 0, 0, 56, 38, 44);
			d.ventanas(0, ...rejilla(17, 16, 6, 3, 5.5, 6.5, 8.1, 9));
			d.ventanasDelLado(68, ...rejilla(5, 16, 3, 3, 6, 6.5, 11, 9));
			d.ventanas(0, cuadro(17, 4, 12, 6), cuadro(51, 4, 12, 6));
			d.enFrente('hueco', 0, cuadro(33, 0, 14, 11));
			d.linea('oro', 0, [[12, 13], [68, 13]]);
			d.prisma('tejado', [[8, 44], [13, 51], [67, 51], [72, 44]], -3, 44);
			d.linea('oro', -3, [[8, 44], [72, 44]]);
		},
		sin(d) {
			d.caja('oxidado', 16, -14, 0, 5, 4, 7).caja('oxidado', 24, -14, 0, 5, 4, 5.5);
		},
		con(d) {
			for (const i of serie(7)) {
				const u = 12 + i * 8.4;
				d.prisma(i % 2 ? 'marfilado' : 'granate', [[u, 2], [u, 9], ...arco(u + 3, 9, 3, 2.4, 180, 0, 6), [u + 6, 2]], -16, 6);
				d.enFrente('hueco', -16, cuadro(u + 1.2, 8, 3.6, 1.2));
			}
			d.linea('oro', -16, [[11, 2], [70, 2]]);
		}
	},
	// Los puestos del mercado y, encima, la balanza.
	2: {
		fondo: 48,
		alto: 62,
		delante: 20,
		oxido: [60, 30, 32],
		levantar(d) {
			d.caja('ladrillo', 8, 0, 0, 64, 44, 22);
			d.enFrente('hueco', 0, cuadro(12, 0, 17, 14), cuadro(51, 0, 17, 14));
			d.ventanas(0, cuadro(34, 0, 12, 17), cuadro(12, 5, 17, 9), cuadro(51, 5, 17, 9));
			d.ventanasDelLado(72, ...rejilla(5, 8, 3, 1, 8, 8, 12.5, 0));
			d.prisma('teja', [[4, 22], [22, 36], [40, 24], [58, 36], [76, 22]], -3, 50);
			d.enFrente('claro frente', -3, [[11, 23.5], [22, 32], [33, 24.5], [33, 23.5]], [[47, 23.5], [47, 24.5], [58, 32], [69, 23.5]]);
			d.linea('oro', -3, [[40, 24], [40, 54]], [[25, 50], [55, 50]], [[25, 50], [20, 41], [30, 41], [25, 50]], [[55, 50], [50, 41], [60, 41], [55, 50]]);
			d.enFrente('oroviejo frente', -3, [[19, 41], [22, 38.6], [28, 38.6], [31, 41]], [[49, 41], [52, 38.6], [58, 38.6], [61, 41]]);
		},
		// Los puestos, con unas lonas que ya no tienen color.
		sin(d) {
			for (const u of [8, 48]) {
				d.caja('madera', u + 2, -16, 0, 20, 7, 5);
				d.cara('lona frente', [[u, -20, 11], [u + 24, -20, 11], [u + 24, 0, 17], [u, 0, 17]]);
			}
		},
		con(d) {
			for (const u of [8, 48]) {
				d.caja('madera', u + 2, -16, 0, 20, 7, 5);
				d.bola('fruta', [u + 6, -13, 6.5, 2], [u + 11, -13, 6.5, 2], [u + 16, -13, 6.5, 2]);
				for (const i of serie(6)) {
					const [a, b] = [u + i * 4, u + i * 4 + 4];
					const color = i % 2 ? 'marfilado' : 'granate';
					d.cara(`${color} claro`, [[a, -20, 11], [b, -20, 11], [b, 0, 17], [a, 0, 17]]);
					d.cara(`${color} lado`, [[a, -20, 11], [b, -20, 11], [b - 0.6, -20, 8.6], [a + 2, -20, 7.8], [a + 0.6, -20, 8.6]]);
				}
			}
		}
	},
	// Tres talleres pegados, cada uno con su chimenea.
	3: {
		fondo: 40,
		alto: 50,
		oxido: [44, 24, 40],
		levantar(d) {
			const taller = (material: string, tejado: string, u: number, ancho: number, alto: number, v: number) => {
				d.caja(material, u, v, 0, ancho, 38 - v, alto);
				d.caja('tejado', u + 3, 24, alto, 5, 5, 16);
				d.prisma(tejado, [[u - 2, alto - 0.5], [u + ancho / 2, alto + 12], [u + ancho + 2, alto - 0.5]], v - 2, 42 - v);
				d.enFrente(`${material} frente`, v - 2, [[u + 1, alto - 0.5], [u + ancho / 2, alto + 9.6], [u + ancho - 1, alto - 0.5]]);
			};
			taller('muro', 'teja', 4, 23, 24, 2);
			taller('piedra', 'tejado', 28, 25, 32, 0);
			taller('ladrillo', 'teja', 54, 22, 22, 2);
			d.ventanas(2, cuadro(8, 14, 6, 6), cuadro(17, 14, 6, 6), cuadro(17, 3, 7, 7), cuadro(58, 13, 5.5, 5.5), cuadro(67, 13, 5.5, 5.5), cuadro(67, 3, 6, 6));
			d.ventanas(0, cuadro(32, 20, 6, 8), cuadro(43, 20, 6, 8), cuadro(31, 3, 7, 9));
			d.ventanasDelLado(76, cuadro(9, 11, 7, 6), cuadro(23, 11, 7, 6));
			d.enFrente('hueco', 2, cuadro(8, 0, 6, 10), cuadro(58, 0, 6, 9)).enFrente('hueco', 0, portal(41, 0, 8, 13));
		},
		con(d) {
			for (const [u, z, ancho, v, color] of [[6, 10.6, 19, 1, 'granate'], [30, 14, 21, -1, 'cobalto'], [56, 9.8, 18, 1, 'granate']] as const) {
				d.enFrente(color, v, cuadro(u, z, ancho, 4.6)).linea('oro', v, [...cuadro(u + 0.7, z + 0.7, ancho - 1.4, 3.2), [u + 0.7, z + 0.7]]);
				d.linea('fileteado', v, [[u + 3, z + 2.3], [u + ancho - 3, z + 2.3]]);
			}
			// Y las muestras, colgadas de la pared.
			for (const [u, z, v] of [[26.5, 20, 2], [53, 24, 0], [76, 17, 2]] as const) {
				d.cable('hilo', [[u, v, z + 5], [u, v - 9, z + 5]]);
				d.enElLado('oroviejo frente', u, arco(v - 6, z, 3.6, 3.6, 0, 360, 14)).enElLado('granate', u, arco(v - 6, z, 2.3, 2.3, 0, 360, 12));
			}
		}
	},
	// Las cocheras, con su tejado en sierra y sus dos portones.
	4: {
		fondo: 52,
		alto: 42,
		delante: 33,
		oxido: [32, 26, 33],
		levantar(d) {
			d.caja('ladrillo', 4, 0, 0, 72, 50, 28);
			d.prisma('tejado', [[4, 28], [4, 40], [22, 29], [22, 40], [40, 29], [40, 40], [58, 29], [58, 40], [76, 28]], -1, 52);
			d.enFrente('hueco', 0, portal(10, 0, 26, 25), portal(44, 0, 28, 25));
			d.enFrente('claro frente', 0, portal(12, 0, 22, 23));
			d.ventanas(0, ...rejilla(14.5, 6, 3, 2, 5, 6, 6.2, 8));
			d.ventanas(-1, ...[5.5, 23.5, 41.5, 59.5].map((u): Punto[] => [[u, 29.5], [u, 36], [u + 9, 30.2], [u + 9, 29.5]]));
			d.ventanasDelLado(76, ...rejilla(6, 8, 3, 2, 8, 6, 14, 9));
			for (const u of [23, 58]) d.cable('carril', [[u - 4, 0, 0], [u - 4, -34, 0]], [[u + 4, 0, 0], [u + 4, -34, 0]]);
		},
		// Un tranvía viejo y despintado asoma del portón.
		sin(d) {
			tranvia(d, 'oxidado', 'lona', false);
		},
		con(d) {
			// Otro va ya de camino, por el puente de la avenida.
			const [u, v] = [-38, -90];
			d.caja('hueco', u + 1, v + 1, 0, 40, 9, 2).caja('esmaltado', u, v, 1.6, 42, 11, 6).caja('marfilado', u, v, 7.6, 42, 11, 7.4);
			d.caja('esmaltado', u - 1, v - 1, 15, 44, 13, 2);
			d.enFrente('encendida', v, ...serie(5).map((i) => cuadro(u + 2.6 + i * 7.8, 8.8, 5.6, 5))).enElLado('encendida', u + 42, cuadro(v + 1.4, 8.8, 3.6, 5), cuadro(v + 6, 8.8, 3.6, 5));
			d.linea('oro', v, [[u, 7.6], [u + 42, 7.6]]).cable('hilo', [[u + 20, v + 5, 17], [u + 26, v + 5, 24]], [[u + 26, v, 24], [u + 26, v + 10, 24]]);
			tranvia(d, 'esmaltado', 'marfilado', true);
		}
	},
	// El muelle: el tinglado, la grúa y un carguero.
	5: {
		fondo: 40,
		alto: 62,
		delante: 40,
		sale: 104,
		foco: [-34, -26, 47.4],
		oxido: [60, 24, 24],
		levantar(d) {
			d.caja('ladrillo', 30, 6, 0, 46, 28, 16);
			d.alero('teja', [[3, 16], [20, 26], [37, 16]], 28, 50);
			d.ventanas(6, ...rejilla(35, 5, 4, 1, 6, 7, 10, 0));
			d.ventanasDelLado(76, cuadro(11, 5, 7, 7), cuadro(22, 5, 7, 7));
			// La grúa, con la pluma encima del barco.
			d.cable('viga', [[4, 6, 0], [11, 10, 46]], [[18, 6, 0], [11, 10, 46]], [[4, 16, 0], [11, 10, 46]], [[18, 16, 0], [11, 10, 46]]);
			d.cable('hilo', [[6.2, 6, 14], [15.8, 6, 14]], [[8, 7, 26], [14, 7, 26]], [[6.2, 6, 14], [14, 7, 26]], [[15.8, 6, 14], [8, 7, 26]]);
			d.caja('oroviejo', 6, 6, 44, 10, 9, 7);
			d.cable('viga', [[14, 8, 50], [40, -30, 60]], [[11, 10, 56], [40, -30, 60]], [[11, 10, 50], [11, 10, 56]], [[11, 10, 56], [4, 20, 46]]);
			d.cable('hilo', [[40, -30, 60], [40, -30, 24]]);
			d.caja('ladrillo', 35, -34, 17, 10, 8, 7);
			carguero(d);
		},
		con(d) {
			faro(d, -34, -26);
		}
	},
	// El Archivo es un archivador: cajones con su tirador y su etiqueta.
	6: {
		fondo: 40,
		alto: 56,
		delante: 10,
		oxido: [50, 18, 56],
		levantar(d) {
			d.caja('tejado', 12, -2, 0, 56, 42, 4).caja('muro', 16, 0, 4, 48, 38, 46);
			d.enFrente('claro frente', 0, ...rejilla(20, 7, 2, 4, 18.5, 8.4, 21.5, 10.7));
			d.ventanas(0, ...rejilla(24, 10.6, 2, 4, 10.5, 3.2, 21.5, 10.7));
			d.linea('oro', 0, ...serie(8).map((i): Punto[] => [[26.6 + (i % 2) * 21.5, 8.7 + Math.floor(i / 2) * 10.7], [31.8 + (i % 2) * 21.5, 8.7 + Math.floor(i / 2) * 10.7]]));
			d.ventanasDelLado(64, ...rejilla(6, 9, 2, 4, 9, 5, 15, 10.7));
			d.caja('tejado', 12, -3, 50, 56, 44, 5);
		},
		// Las lámparas de lectura: la luz verde de las bibliotecas.
		con(d) {
			d.enFrente('verdoso', 0, ...rejilla(24, 10.6, 2, 4, 10.5, 3.2, 21.5, 10.7)).enElLado('verdoso', 64, ...rejilla(6, 9, 2, 4, 9, 5, 15, 10.7));
			for (const u of [18, 62]) {
				d.cable('columna', [[u, -8, 0], [u, -8, 14]]).dePie('verdoso', u, -8, 14, [[[-4.4, 2.4], [-2.4, -1.6], [2.4, -1.6], [4.4, 2.4]]]);
				d.redondel('charco verde', u, -8, 0, 11);
			}
		}
	},
	// La Jefatura: rejas en las ventanas, bandera y farol en la puerta.
	7: {
		fondo: 42,
		alto: 62,
		delante: 7,
		oxido: [64, 22, 36],
		levantar(d) {
			d.caja('piedra', 8, 0, 0, 64, 38, 32).caja('tejado', 6, -2, 32, 68, 42, 4);
			d.ventanas(0, ...rejilla(12, 6, 2, 2, 5.5, 8, 8, 12.5), ...rejilla(55, 6, 2, 2, 5.5, 8, 8, 12.5));
			d.ventanasDelLado(72, ...rejilla(5, 6, 3, 2, 6, 8, 11, 12.5));
			d.linea('reja', 0, ...[13.8, 15.7, 21.8, 23.7, 56.8, 58.7, 64.8, 66.7].flatMap((u): Punto[][] => [[[u, 6], [u, 14]], [[u, 18.5], [u, 26.5]]]));
			d.caja('piedra', 27, -5, 0, 26, 30, 40).caja('tejado', 25, -7, 40, 30, 34, 4);
			d.ventanas(-5, cuadro(31.5, 17, 6, 9), cuadro(42.5, 17, 6, 9));
			d.enFrente('hueco', -5, cuadro(35, 0, 10, 13)).linea('oro', -5, [[33.5, 14.5], [46.5, 14.5]]);
			d.bola('farol', [31, -6, 11, 1.7], [49, -6, 11, 1.7]);
			bandera(d, 40, 8, 44, 17);
		},
		sin(d) {
			d.enFrente('tejado frente', -5, arco(40, 33, 5, 5, 0, 360, 18));
		},
		con(d) {
			d.enFrente('oroviejo frente', -5, arco(40, 33, 6.2, 6.2, 0, 360, 22)).enFrente('encendida', -5, arco(40, 33, 5, 5, 0, 360, 20));
			d.linea('aguja', -5, agujas(40, 33, 5));
		}
	},
	// Las cúpulas del Casino.
	8: {
		fondo: 46,
		alto: 66,
		oxido: [64, 30, 24],
		levantar(d) {
			d.caja('muro', 8, 4, 0, 64, 40, 24).caja('tejado', 7, 3, 24, 66, 42, 1.6);
			cebolla(d, 16, 34, 25, 0.62);
			cebolla(d, 64, 34, 25, 0.62);
			d.ventanas(4, portal(12, 6, 7, 11), portal(61, 6, 7, 11));
			d.ventanasDelLado(72, ...[9, 21, 33].map((v) => portal(v, 6, 7, 11)));
			d.caja('claro', 26, 0, 0, 28, 30, 29);
			d.cilindro('claro', 40, 15, 29, 11, 4);
			cebolla(d, 40, 15, 33, 1.3);
			cebolla(d, 16, 10, 25, 0.8);
			cebolla(d, 64, 10, 25, 0.8);
			d.ventanas(0, portal(33, 0, 14, 19), portal(28, 8, 3.4, 9), portal(48.6, 8, 3.4, 9));
			d.linea('oro', 0, [[26, 28.6], [54, 28.6]]).linea('oro', 4, [[8, 24], [26, 24]], [[54, 24], [72, 24]]);
		},
		con(d) {
			// El letrero va de pie en la cornisa, con sus tirantes detrás.
			d.cable('hilo', ...[24, 40, 56].map((u) => [[u, -1, 29], [u, -1, 33]] as [number, number, number][]));
			d.enFrente('hueco', -1, cuadro(18, 31, 44, 11.5));
			d.linea('neon halo', -1, ...LETRERO).linea('neon', -1, ...LETRERO);
			d.linea('neon dorado', -1, [...cuadro(19.2, 32.2, 41.6, 9.1), [19.2, 32.2]]);
		}
	},
	// El Ayuntamiento: soportales, reloj y balcón.
	9: {
		fondo: 44,
		alto: 60,
		delante: 23,
		oxido: [66, 26, 32],
		levantar(d) {
			d.caja('piedra', 4, 2, 0, 72, 40, 28).caja('tejado', 2, 0, 28, 76, 44, 3.4);
			d.enFrente('hueco', 2, portal(7, 0, 8, 12), portal(17, 0, 8, 12), portal(55, 0, 8, 12), portal(65, 0, 8, 12));
			d.ventanas(2, cuadro(8, 16, 6, 8), cuadro(18, 16, 6, 8), cuadro(56, 16, 6, 8), cuadro(66, 16, 6, 8));
			d.ventanasDelLado(76, ...rejilla(6, 16, 3, 1, 6, 8, 12, 0), ...rejilla(6, 3, 3, 1, 6, 8, 12, 0));
			d.caja('piedra', 26, -3, 0, 28, 34, 40);
			d.prisma('tejado', [[22, 40], [40, 54], [58, 40]], -5, 38);
			d.enFrente('piedra frente', -5, [[28, 41.6], [40, 51], [52, 41.6]]);
			d.enFrente('marfil', -3, arco(40, 33, 5, 5, 0, 360, 18)).linea('aguja', -3, agujas(40, 33, 5));
			d.ventanas(-3, portal(35, 0, 10, 13), cuadro(29, 18, 5, 8), cuadro(37.5, 18, 5, 8), cuadro(46, 18, 5, 8));
			d.caja('oroviejo', 28, -7, 15, 24, 4, 1.4);
			d.linea('oro', -7, [[28, 20], [52, 20]], ...serie(7).map((i): Punto[] => [[28 + i * 4, 16], [28 + i * 4, 20]]));
			bandera(d, 40, 12, 53, 13);
		},
		con(d) {
			for (const i of serie(4)) {
				const [u, v, ancho, z] = [18 + i * 2.5, -23 + i * 4, 44 - i * 5, 1.8 * (i + 1)];
				d.caja('marfilado', u, v, 0, ancho, 20 - i * 4, z).cable('hilo', [[u, v, z], [u + ancho, v, z], [u + ancho, v + 4, z]]);
			}
			for (const [u, v, z] of [[20, -21, 1.8], [60, -21, 1.8], [25, -13, 5.4], [55, -13, 5.4]] as const) maceta(d, u, v, z);
		}
	},
	// El Gran Hotel, con su mansarda.
	10: {
		fondo: 42,
		alto: 58,
		delante: 22,
		oxido: [50, 20, 53],
		levantar(d) {
			d.caja('piedra', 14, 0, 0, 52, 38, 39);
			d.ventanas(0, ...rejilla(18, 12.5, 6, 3, 4.4, 6.4, 7.9, 8.8), cuadro(17, 2, 9, 6.5), cuadro(54, 2, 9, 6.5));
			d.ventanasDelLado(66, ...rejilla(5, 12.5, 4, 3, 4.4, 6.4, 8, 8.8), cuadro(6, 2, 10, 6.5), cuadro(22, 2, 10, 6.5));
			d.enFrente('hueco', 0, cuadro(33, 0, 14, 9.5));
			d.linea('oro', 0, [[14, 37], [66, 37]], [[14, 11], [66, 11]]);
			d.tronco('teja', 11, -3, 39, 58, 44, 13, 6, 7);
			for (const u of [23, 32.3, 41.6, 50.9]) {
				d.caja('claro', u - 0.8, -1, 41, 6.4, 6, 8);
				d.ventanas(-1, cuadro(u + 0.6, 42, 3.6, 5.6));
			}
			d.linea('oro', 4, [[17, 52], [63, 52]]);
			bandera(d, 22, 12, 52, 11);
			bandera(d, 58, 12, 52, 11);
		},
		con(d) {
			d.cara('granate alto', [[34, -22, 0], [46, -22, 0], [46, 0, 0], [34, 0, 0]]);
			d.cable('columna', [[27, -15, 0], [27, -15, 10]], [[53, -15, 0], [53, -15, 10]]);
			d.caja('oroviejo', 24, -17, 10, 32, 17, 3.4);
			d.bola('bombilla', ...serie(9).map((i) => [26 + i * 3.5, -17, 11.7, 1.15] as const));
			d.bola('bombilla', ...serie(4).map((i) => [56, -14 + i * 4, 11.7, 1] as const));
		}
	},
	// Correos, con la antena del telégrafo.
	11: {
		fondo: 44,
		alto: 66,
		oxido: [62, 28, 32],
		levantar(d) {
			d.caja('muro', 8, 0, 0, 64, 40, 28).caja('tejado', 6, -2, 28, 68, 44, 4);
			d.ventanas(0, ...rejilla(12, 5, 1, 2, 9.5, 7, 0, 11), ...rejilla(59, 5, 1, 2, 9.5, 7, 0, 11));
			d.ventanasDelLado(72, ...rejilla(5, 5, 3, 2, 7, 7, 12, 11));
			// El sobre, que es la fachada.
			d.enFrente('marfil', 0, cuadro(26, 3, 28, 19)).linea('sobre', 0, [[26, 22], [40, 11], [54, 22]], [[26, 3], [36, 14]], [[54, 3], [44, 14]]);
			d.enFrente('granate', 0, arco(40, 11.5, 2.4, 2.4, 0, 360, 12));
			d.cable('viga', [[33, 14, 32], [40, 20, 60]], [[47, 14, 32], [40, 20, 60]], [[33, 28, 32], [40, 20, 60]], [[47, 28, 32], [40, 20, 60]]);
			d.cable('hilo', [[35.4, 16, 42], [44.6, 16, 42]], [[37.4, 18, 50], [42.6, 18, 50]], [[35.4, 16, 42], [42.6, 18, 50]], [[44.6, 16, 42], [37.4, 18, 50]]);
			d.dePie('oro', 40, 20, 60, [[[-5, -3], [-7, 0], [-5, 3]], [[-9, -5], [-12, 0], [-9, 5]], [[5, -3], [7, 0], [5, 3]], [[9, -5], [12, 0], [9, 5]]], false);
		},
		con(d) {
			const tubos: [number, number, number][][] = [
				[[10, -1, 0], [10, -1, 24], [23.5, -1, 24], [23.5, -1, 36], [23.5, 16, 36]],
				[[57, -1, 0], [57, -1, 25.5], [30, -1, 25.5]],
				[[70, -1, 0], [70, -1, 24], [62, -1, 24], [62, -1, 36], [62, 16, 36]],
				[[73, 2, 10], [73, 34, 10], [73, 34, 30]]
			];
			d.cable('tubo sombreado', ...tubos).cable('tubo', ...tubos);
			d.bola('oroviejo frente', [10, -1, 1.5, 2.2], [57, -1, 1.5, 2.2], [70, -1, 1.5, 2.2]);
		}
	},
	// Las fraguas de los Gremios.
	12: {
		fondo: 42,
		alto: 50,
		oxido: [22, 20, 26],
		levantar(d) {
			d.caja('ladrillo', 6, 2, 0, 31, 36, 22).caja('tejado', 4, 0, 22, 34, 40, 3.4);
			for (const [u, alto] of [[14, 24], [26, 17]] as const) {
				d.cilindro('ladrillo', u, 24, 25, 3.4, alto, 2.7);
				d.cable('oro', [[u - 3, 23, 25 + alto - 3], [u + 3, 23, 25 + alto - 3]]);
			}
			d.ventanas(2, ...rejilla(10, 12, 3, 1, 5.5, 6.5, 8.5, 0));
			d.enFrente('ascua', 2, portal(14, 0, 14, 9.5));
			d.caja('piedra', 37, 0, 0, 39, 38, 30);
			d.prisma('tejado', [[36, 30], [46, 40], [46, 30], [56, 40], [56, 30], [66, 40], [66, 30], [77, 40], [77, 30]], -1, 41);
			d.ventanas(0, portal(41, 0, 10, 13), cuadro(56, 2, 7, 6), cuadro(66, 2, 7, 6));
			d.ventanasDelLado(76, ...rejilla(5, 6, 3, 2, 6, 7, 11, 11));
			// La rueda de los gremios.
			d.linea('oro', 0, arco(64, 19, 6.5, 6.5, 0, 360, 20), [[57.5, 19], [70.5, 19]], [[64, 12.5], [64, 25.5]], [[59.4, 14.4], [68.6, 23.6]], [[68.6, 14.4], [59.4, 23.6]]);
		},
		con(d) {
			for (const [u, color] of [[39, 'granate'], [50, 'cobalto'], [71.5, 'granate']] as const) {
				d.cable('oro', [[u - 1, -2, 29], [u + 6, -2, 29]]);
				d.enFrente(`${color} frente`, -2, [[u, 29], [u + 5, 29], [u + 5, 12], [u + 2.5, 15], [u, 12]]);
				d.enFrente('oroviejo frente', -2, arco(u + 2.5, 23, 1.5, 1.5, 0, 360, 10));
			}
			for (const [u, color] of [[7.5, 'cobalto'], [30.5, 'granate']] as const) {
				d.cable('oro', [[u - 1, 0, 21], [u + 6, 0, 21]]);
				d.enFrente(`${color} frente`, 0, [[u, 21], [u + 5, 21], [u + 5, 7], [u + 2.5, 9.6], [u, 7]]);
				d.enFrente('oroviejo frente', 0, arco(u + 2.5, 16.5, 1.4, 1.4, 0, 360, 10));
			}
		}
	},
	// La torre de la plaza mayor.
	13: {
		fondo: 44,
		alto: 92,
		oxido: [60, 24, 17],
		levantar(d) {
			d.caja('piedra', 12, 0, 0, 56, 40, 14).caja('tejado', 10, -2, 14, 60, 44, 3);
			d.ventanas(0, cuadro(17, 4, 7, 6.5), cuadro(56, 4, 7, 6.5));
			d.ventanasDelLado(68, ...rejilla(5, 4, 3, 1, 7, 6.5, 12, 0));
			d.caja('piedra', 28, 6, 0, 24, 24, 66);
			d.enFrente('hueco', 6, portal(36, 17, 8, 10)).linea('oro', 6, [[28, 44], [52, 44]], [[28, 64.6], [52, 64.6]]);
			d.ventanas(6, portal(33, 31, 5, 9), portal(42, 31, 5, 9));
			d.ventanasDelLado(52, portal(10, 31, 5, 9), portal(20, 31, 5, 9));
			d.enFrente('hueco', 0, portal(36, 0, 8, 10));
			d.caja('tejado', 26, 4, 66, 28, 28, 2.4).tronco('teja', 27, 5, 68.4, 26, 26, 22);
			d.cable('oro', [[40, 18, 90], [40, 18, 97]]);
		},
		// La esfera vieja: picada, sin luz y con una aguja caída.
		sin(d) {
			d.enFrente('oxidado frente', 6, arco(40, 54.5, 8.4, 8.4, 0, 360, 24)).enElLado('oxidado lado', 52, arco(18, 54.5, 8.4, 8.4, 0, 360, 24));
			d.linea('aguja', 6, [[36, 58], [40, 54.5], [40, 48.5]]);
		},
		con(d) {
			d.enFrente('oroviejo frente', 6, arco(40, 54.5, 9.6, 9.6, 0, 360, 28)).enFrente('encendida', 6, arco(40, 54.5, 8.2, 8.2, 0, 360, 26));
			d.enElLado('oroviejo lado', 52, arco(18, 54.5, 9.6, 9.6, 0, 360, 28)).enElLado('encendida', 52, arco(18, 54.5, 8.2, 8.2, 0, 360, 26));
			d.linea('hora', 6, ...serie(12).map((i): Punto[] => [6.6, 7.6].map((r) => [40 + r * Math.cos((i * Math.PI) / 6), 54.5 + r * Math.sin((i * Math.PI) / 6)] as const)));
			d.linea('aguja', 6, agujas(40, 54.5, 8)).cable('aguja', [[52, 15.6, 60], [52, 18, 54.5], [52, 22, 58]]);
		}
	},
	// Un taller con la ciudad entera dentro, debajo de una bóveda de cristal.
	14: {
		fondo: 44,
		alto: 52,
		oxido: [18, 6, 16],
		levantar(d) {
			d.caja('muro', 8, 0, 0, 64, 42, 13);
			d.ventanas(0, ...rejilla(12, 3, 5, 1, 7.5, 6.5, 12, 0));
			d.ventanasDelLado(72, ...rejilla(5, 3, 3, 1, 8, 6.5, 12, 0));
			d.caja('tejado', 6, -2, 13, 68, 46, 2.4).linea('oro', -2, [[6, 15.4], [74, 15.4]]);
		},
		sin(d) {
			boveda(d, () =>
				d.enFrente('hueco', 6, cuadro(22, 15.4, 6, 8), cuadro(30, 15.4, 6, 14), cuadro(38, 15.4, 5, 20), cuadro(45, 15.4, 6, 11), cuadro(53, 15.4, 6, 6))
			);
		},
		// El Banco Central en miniatura, con su plaza y sus casas.
		con(d) {
			boveda(d, () => {
				d.enFrente('hueco', 14, cuadro(18, 15.4, 6, 9), cuadro(26, 15.4, 5, 15), cuadro(50, 15.4, 5, 14), cuadro(57, 15.4, 6, 8));
				d.caja('marfilado', 28, 3, 15.4, 24, 10, 2).caja('marfilado', 30, 4, 17.4, 20, 8, 9);
				d.enFrente('hueco', 4, arco(40, 21.5, 3, 3, 0, 360, 14)).linea('oro', 4, arco(40, 21.5, 3, 3, 0, 360, 14));
				d.prisma('oroviejo', [[28, 26.4], [40, 33], [52, 26.4]], 3, 10);
			});
		}
	},
	// La conservera, sobre los pilotes del muelle, con su lata y su pescado.
	15: {
		fondo: 44,
		alto: 66,
		delante: 8,
		oxido: [58, 26, 40],
		levantar(d) {
			d.cable('pilote', ...serie(6).map((i) => [[6 + i * 14, -4, 9], [6 + i * 14, -4, -4]] as [number, number, number][]));
			d.cable('pilote', ...serie(3).map((i) => [[78, 8 + i * 14, 9], [78, 8 + i * 14, -4]] as [number, number, number][]));
			d.caja('madera', 2, -5, 8, 76, 47, 3);
			d.caja('ladrillo', 8, 0, 11, 64, 36, 20);
			d.prisma('teja', [[4, 30], [22, 43], [22, 33], [40, 43], [40, 33], [57, 43], [76, 30]], -2, 40);
			d.ventanas(0, cuadro(11, 16, 7, 10), cuadro(21, 16, 7, 10));
			d.ventanasDelLado(72, ...rejilla(5, 16, 3, 1, 7, 9, 10.5, 0));
			d.enFrente('marfil', 0, cuadro(33, 14, 35, 14));
			const pez: Punto[] = [[38, 21], [42, 24.6], [48, 25.4], [55, 22.4], [61, 25.4], [61, 16.6], [55, 19.6], [48, 16.6], [42, 17.4]];
			d.enFrente('oroviejo frente', 0, pez).enFrente('hueco', 0, arco(42.6, 21.6, 0.9, 0.9, 0, 360, 8));
		},
		sin(d) {
			d.cilindro('oxidado', 62, 30, 34, 4, 22, 3.2);
		},
		con(d) {
			d.cilindro('ladrillo', 62, 30, 34, 4.4, 30, 3.4);
			d.cable('oro', [[58.6, 29, 59], [65.6, 29, 59]], [[58.4, 29, 55], [65.8, 29, 55]]);
			d.bola('humo', [64, 30, 68, 4], [69, 30, 74, 5.6], [77, 30, 81, 7], [87, 30, 87, 8.4]);
			d.enFrente('persiana', 0, ...[11, 21].flatMap((u) => serie(4).map((i) => cuadro(u, 16.4 + i * 2.5, 7, 1.4))));
			d.enElLado('persiana', 72, ...serie(3).flatMap((c) => serie(4).map((i) => cuadro(5 + c * 10.5, 16.4 + i * 2.3, 7, 1.3))));
		}
	},
	// El Banco Central, en medio de todo: se ve desde cualquier parada.
	banco: {
		ancho: 160,
		fondo: 78,
		alto: 124,
		delante: 11,
		oxido: [118, 40, 72],
		levantar(d) {
			d.caja('marfilado', 2, -10, 0, 156, 88, 3).caja('marfilado', 7, -6, 3, 146, 82, 3).caja('marfilado', 11, -3, 6, 138, 77, 3);
			d.caja('piedra', 18, 4, 9, 124, 64, 53);
			d.ventanas(4, ...rejilla(35, 17, 1, 2, 8, 14, 0, 20), ...rejilla(117, 17, 1, 2, 8, 14, 0, 20));
			d.ventanasDelLado(142, ...rejilla(10, 17, 5, 2, 6.5, 14, 11, 20));
			// La puerta redonda, con su volante.
			d.enFrente('oroviejo frente', 4, arco(80, 34, 23.5, 23.5, 0, 360, 36)).enFrente('hueco', 4, arco(80, 34, 21.5, 21.5, 0, 360, 34));
			d.enFrente('acero frente', 4, arco(80, 34, 18, 18, 0, 360, 32));
			d.linea('oro', 4, arco(80, 34, 12, 12, 0, 360, 26), ...serie(4).map((i): Punto[] => [0, 180].map((g) => [80 + 15 * Math.cos(((g + i * 45) * Math.PI) / 180), 34 + 15 * Math.sin(((g + i * 45) * Math.PI) / 180)] as const)));
			d.enFrente('hueco', 4, arco(80, 34, 5, 5, 0, 360, 16));
			for (const u of [22, 46, 104, 128]) {
				d.cilindro('marfilado', u + 5, 0, 9, 4.8, 53, 4.2);
				d.caja('marfilado', u, -5, 60, 10, 9, 2);
			}
			d.caja('piedra', 13, -5, 62, 134, 76, 9);
			d.linea('oro', -5, [[13, 66], [147, 66]]);
			// La cúpula, detrás del frontón.
			d.cilindro('piedra', 80, 46, 71, 24, 9).cupula('tejado', 80, 46, 80, 23, 24);
			d.dePie('oro', 80, 46, 80, [-16, -8, 0, 8, 16].map((x): Punto[] => arco(0, 0, Math.abs(x) || 0.01, 22.5, x < 0 ? 180 : 0, 90, 8).map(([a, b]) => [a, -b])), false);
			d.cilindro('claro', 80, 46, 102, 5, 6).cupula('oroviejo', 80, 46, 108, 5, 6);
			bandera(d, 80, 46, 113, 14);
			d.prisma('piedra', [[11, 71], [80, 97], [149, 71]], -7, 26);
			d.linea('oro', -7, [[11, 71], [80, 97], [149, 71], [11, 71]]);
		},
		sin(d) {
			const estrella = serie(10).map((i): Punto => {
				const [a, r] = [Math.PI / 2 + (i * Math.PI) / 5, i % 2 ? 3 : 7];
				return [80 + r * Math.cos(a), 81.5 + r * Math.sin(a)];
			});
			d.enFrente('oroviejo frente', -7, estrella);
		},
		// La vidriera: el dial de Ferrán, con cristales de colores.
		con(d) {
			const [cu, cz] = [80, 82];
			d.enFrente('oroviejo frente', -7, arco(cu, cz, 10.4, 10.4, 0, 360, 28));
			for (const i of serie(12)) {
				d.enFrente(`vidrio ${['ambar', 'rubi', 'mar', 'marfil'][i % 4]}`, -7, [...arco(cu, cz, 9.4, 9.4, i * 30 + 2, i * 30 + 28, 3), ...arco(cu, cz, 4.4, 4.4, i * 30 + 27, i * 30 + 3, 3)]);
			}
			d.enFrente('encendida', -7, arco(cu, cz, 3.7, 3.7, 0, 360, 16)).linea('aguja', -7, [[cu, cz], [cu + 2, cz + 2.6]]);
		}
	}
};

/** El Casino, letra a letra: los tubos de su letrero. */
const LETRAS: Record<string, Punto[][]> = {
	C: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [3, 0], [4, 1]]],
	A: [[[0, 0], [2, 6], [4, 0]], [[0.8, 2], [3.2, 2]]],
	S: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 4], [4, 2], [4, 1], [3, 0], [1, 0], [0, 1]]],
	I: [[[2, 0], [2, 6]]],
	N: [[[0, 0], [0, 6], [4, 0], [4, 6]]],
	O: [[[1, 0], [0, 1], [0, 5], [1, 6], [3, 6], [4, 5], [4, 1], [3, 0], [1, 0]]]
};
const LETRERO: Punto[][] = [...'CASINO'].flatMap((letra, i) => LETRAS[letra]!.map((l) => l.map(([u, z]): Punto => [21.6 + i * 6.4 + u, 33.7 + z])));

/** La bóveda de cristal de La Maqueta, con lo que tenga dentro. */
function boveda(d: Delineante, dentro: () => void) {
	d.cara('cristal lado', [[12, 40, 15.4], [68, 40, 15.4], [68, 2, 15.4], [12, 2, 15.4]]);
	dentro();
	d.prisma('cristal', [[12, 15.4], ...arco(40, 15.4, 28, 31, 180, 0, 14), [68, 15.4]], 2, 38);
	const nervio = (v: number) => arco(40, 15.4, 28, 31, 180, 0, 14).map(([u, z]) => [u, v, z] as const);
	d.cable('hilo', nervio(14.5), nervio(27), nervio(40));
	d.linea('oro', 2, arco(40, 15.4, 28, 31, 180, 0, 14));
	d.cable('oro', [[40, 2, 46.4], [40, 40, 46.4]]);
}

/** Un tranvía saliendo del porton de la derecha. */
function tranvia(d: Delineante, chapa: string, franja: string, encendido: boolean) {
	d.caja('hueco', 50, -30, 1.6, 16, 44, 2).caja(chapa, 49, -32, 3, 18, 44, 7).caja(franja, 49, -32, 10, 18, 44, 7.6).caja(chapa, 48, -33, 17.6, 20, 46, 2);
	const cristal = encendido ? 'encendida' : 'hueco';
	d.enFrente(cristal, -32, cuadro(50.6, 11, 6.6, 5.6), cuadro(58.8, 11, 6.6, 5.6)).enElLado(cristal, 67, ...serie(4).map((i) => cuadro(-29.6 + i * 8, 11, 6, 5.6)));
	if (!encendido) return;
	d.linea('oro', -32, [[49, 10], [67, 10]]).cable('oro', [[67, -32, 10], [67, 0, 10]]);
	d.bola('bombilla', [58, -32, 6.4, 1.6]);
	d.cable('hilo', [[58, -20, 19.6], [58, -10, 27]], [[53, -10, 27], [63, -10, 27]]);
}

/** El carguero del muelle, visto por estribor. */
function carguero(d: Delineante) {
	const cubierta: [number, number, number][] = [[14, -44, 7], [66, -44, 7], [80, -35, 8.6], [66, -26, 7], [14, -26, 7]];
	d.cara('granate frente', [[14, -44, 7], [66, -44, 7], [80, -35, 8.6], [72, -36, -3], [62, -42, -3], [17, -42, -3]]);
	d.cara('hueco', [[17, -42, -3], [62, -42, -3], [72, -36, -3], [73, -35.8, -1.6], [62.6, -42.2, -1.4], [16.4, -42.2, -1.4]]);
	d.cara('madera alto', cubierta).cable('oro', [...cubierta.slice(0, 3)]);
	d.caja('marfilado', 17, -41, 7, 14, 12, 8).ventanas(-41, cuadro(19, 9.6, 3.6, 3.2), cuadro(25, 9.6, 3.6, 3.2));
	d.cilindro('granate', 24, -34, 15, 2.8, 8);
	d.caja('muro', 48, -40, 7, 12, 9, 5);
}

/** El faro del muelle, a rayas, con su haz de luz: gira despacio una vez, si se le deja. */
function faro(d: Delineante, u: number, v: number) {
	d.cilindro('piedra', u, v, -4, 9, 7, 8);
	for (const i of serie(5)) d.cilindro(i % 2 ? 'marfilado' : 'granate', u, v, 3 + i * 8, 5.6 - i * 0.5, 8, 5.1 - i * 0.5);
	d.cilindro('hueco', u, v, 43, 5, 1.6).cilindro('linterna', u, v, 44.6, 2.8, 5.4).cupula('granate', u, v, 50, 3.6, 4);
	d.dePie('haz', u, v, 47.4, [[[0, 0], [92, -20], [96, 14]]]).dePie('haz corto', u, v, 47.4, [[[0, 0], [-40, 8], [-42, -7]]]);
}

const levantar = (receta: Receta): Edificio => {
	const con = (que?: (d: Delineante) => void) => {
		const d = new Delineante(ESCALA);
		que?.(d);
		return d.piezas;
	};
	return {
		piezas: con(receta.levantar),
		sin: con(receta.sin),
		con: con(receta.con),
		oxido: new Delineante(ESCALA).punto(...receta.oxido),
		ancho: receta.ancho ?? 80,
		fondo: receta.fondo,
		alto: receta.alto,
		delante: receta.delante ?? 2,
		sale: receta.sale,
		foco: receta.foco && new Delineante(ESCALA).punto(...receta.foco)
	};
};

const levantados = new Map<Parada, Edificio>();
/** El edificio de una parada. Se levanta la primera vez que se pide. */
export function edificioDe(parada: Parada): Edificio {
	const ya = levantados.get(parada);
	if (ya) return ya;
	const nuevo = levantar(RECETAS[parada]!);
	levantados.set(parada, nuevo);
	return nuevo;
}

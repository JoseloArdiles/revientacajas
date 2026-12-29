// Cómo suena cada efecto (tabla 5.13.3 del plan). Cada receta devuelve una grabación: recibe el azar de esa
// variación y su número, contando desde 0.
//
// Todo son piezas de verdad, o casi: pletinas de acero, latón, baquelita, papel. Un golpe hace vibrar la pieza en
// sus notas (`golpear`) y lleva el chasquido del choque; lo que se arrastra es ruido con forma. No hay ni un tono
// limpio: por eso no suenan a pitido.
import {
	aPico,
	BARRA,
	barrer,
	cerrar,
	conForma,
	COPA,
	DISCO,
	enUnaMesa,
	entreFrecuencias,
	filtrar,
	golpear,
	golpeSeco,
	latiendo,
	Lienzo,
	modosDe,
	porPuntos,
	resonar,
	RITMO,
	ruido,
	saturar,
	tirones,
	vacio
} from './sintesis.mjs';

/** Un trozo de ruido entre dos frecuencias y con una forma. */
const soplo = (azar, segundos, desde, hasta, forma) =>
	conForma(entreFrecuencias(ruido(azar, segundos), desde, hasta), forma);

/** Un golpe sordo: lo que se nota más que se oye. La nota cae un poco, como al hundirse. */
function sordo(segundos, hercios, cola) {
	const salida = vacio(segundos);
	let fase = 0;
	for (let i = 0; i < salida.length; i++) {
		const t = i / RITMO;
		fase += (2 * Math.PI * hercios * (1 + 0.6 * Math.exp(-t / 0.012))) / RITMO;
		// Un poco saturada, para que tenga algo que un altavoz pequeño pueda dar.
		salida[i] = Math.tanh(1.8 * Math.sin(fase)) * golpeSeco(0.002, cola)(t);
	}
	return salida;
}

// --- La trompeta con sordina y el vibráfono -----------------------------------------------------------------------

/**
 * Una nota de trompeta con sordina: los armónicos entran tarde y se van pronto, como en el metal soplado, y la sordina
 * los deja casi todos entre 1000 y 2500 hercios, con ese sonido de nariz.
 */
function trompeta(azar, hercios, segundos, fuerza = 1) {
	const salida = vacio(segundos + 0.09);
	const forma = porPuntos([[0, 0], [0.022, 1], [0.07, 0.78], [segundos, 0.66], [segundos + 0.085, 0]]);
	const armonicos = Array.from({ length: 16 }, (_, i) => i + 1).filter((n) => n * hercios < 6500);
	const fases = armonicos.map(() => azar.entre(0, 2 * Math.PI));
	let giro = 0;
	let temblor = 0;
	for (let i = 0; i < salida.length; i++) {
		const t = i / RITMO;
		const volumen = forma(t);
		// Los labios no dan la nota clavada: llega de un poco más abajo, tiembla y, si es larga, vibra.
		temblor += (azar.uno() - 0.5 - temblor) * 0.004;
		const vibrato = Math.min(1, Math.max(0, t - 0.16) / 0.15) * 0.0045 * Math.sin(2 * Math.PI * 5.3 * t);
		giro += (hercios * (1 - 0.022 * Math.exp(-t / 0.018) + vibrato + temblor * 0.05)) / RITMO;
		let suma = 0;
		for (let k = 0; k < armonicos.length; k++) {
			const n = armonicos[k];
			// Cuanto más fuerte se sopla, más armónicos: los altos crecen con el cuadrado del volumen, y más.
			const brillo = volumen ** (1 + n * 0.16);
			const sordina =
				0.12 +
				Math.exp(-(((n * hercios - 1500) / 700) ** 2)) +
				0.45 * Math.exp(-(((n * hercios - 2900) / 800) ** 2));
			suma += Math.sin(2 * Math.PI * n * giro + fases[k]) * brillo * sordina * n ** -0.35;
		}
		salida[i] = suma * fuerza * 0.2;
	}
	const aire = soplo(azar, segundos + 0.09, 1200, 4500, (t) => forma(t) * 0.05 * fuerza);
	return salida.map((m, i) => m + aire[i]);
}

/** Una lámina de vibráfono con baqueta blanda: la nota, su doble octava y un motor que la hace ondular. */
function vibrafono(azar, hercios, cola, fuerza = 1) {
	const nota = golpear(
		azar,
		[
			[hercios, 1, cola],
			[hercios * 1.0009, 0.35, cola * 0.8],
			[hercios * 3.98, 0.17, cola * 0.22],
			[hercios * 9.9, 0.035, 0.05]
		],
		{ blando: 1.6, varia: 0 }
	);
	const empieza = azar.entre(0, 6);
	return conForma(
		nota,
		(t) => fuerza * Math.min(1, t / 0.004) * (0.84 + 0.16 * Math.cos(2 * Math.PI * 4.6 * t + empieza))
	);
}

const DO = 261.63;
/** La nota que está a esos semitonos del do central. */
const nota = (semitonos) => DO * 2 ** (semitonos / 12);

// --- Cada efecto --------------------------------------------------------------------------------------------------

/** Una bisagra que cede: `[ritmo, fuerza]` y las notas de la chapa. */
function bisagra(azar, segundos, ritmo, forma, modos) {
	const chirrido = resonar(tirones(azar, segundos, ritmo, 0.35), modos);
	return conForma(filtrar(chirrido, 'graves', 2600), forma);
}

/** El aire que se mueve al abrir. */
const aire = (azar, segundos, frecuencia, forma) =>
	conForma(filtrar(barrer(ruido(azar, segundos), frecuencia, 1.1), 'agudos', 120), forma);

/** Las tres puertas que hay. La ligera es de chapa; la pesada, de un palmo de acero. */
const PUERTAS = [
	function ligera(azar) {
		const l = new Lienzo(0.75);
		const chapa = [[312, 1, 0.13], [548, 0.8, 0.11], [905, 0.6, 0.08], [1480, 0.45, 0.06], [2350, 0.3, 0.035]];
		l.poner(golpear(azar, chapa, { blando: 0.35, roce: 0.8, tono: 2600 }), 0.002, 0.6);
		l.poner(golpear(azar, chapa, { blando: 0.6, roce: 0.3, tono: 2000 }), 0.034, 0.3);
		const giro = porPuntos([[0, 0], [0.07, 0], [0.16, 1], [0.34, 0.7], [0.5, 0]]);
		l.poner(bisagra(azar, 0.55, (t) => 74 + 70 * t, giro, [[640, 1, 0.02], [1130, 0.8, 0.016], [1890, 0.5, 0.012]]), 0, 0.42);
		l.poner(aire(azar, 0.7, (t) => 420 + 500 * t, porPuntos([[0, 0], [0.08, 0], [0.3, 1], [0.7, 0]])), 0, 0.5);
		l.poner(golpear(azar, chapa, { blando: 0.9, roce: 0.15, tono: 1500 }), 0.52, 0.2);
		return enUnaMesa(l.datos, 0.2);
	},
	function deCajaFuerte(azar) {
		const l = new Lienzo(1);
		const hoja = [[142, 1, 0.24], [236, 0.8, 0.2], [418, 0.55, 0.15], [735, 0.4, 0.1], [1290, 0.22, 0.06]];
		l.poner(golpear(azar, hoja, { blando: 0.8, roce: 0.6, tono: 1700 }), 0.002, 0.7);
		const giro = porPuntos([[0, 0], [0.09, 0], [0.25, 1], [0.5, 0.65], [0.76, 0]]);
		l.poner(bisagra(azar, 0.8, (t) => 46 + 34 * t, giro, [[285, 1, 0.035], [520, 0.7, 0.026], [980, 0.4, 0.018]]), 0, 0.42);
		l.poner(aire(azar, 1, (t) => 240 + 420 * t, porPuntos([[0, 0], [0.1, 0], [0.42, 1], [1, 0]])), 0, 0.75);
		l.poner(golpear(azar, hoja, { blando: 2.2, roce: 0.12, tono: 900 }), 0.74, 0.3);
		return enUnaMesa(l.datos, 0.2);
	},
	function acorazada(azar) {
		const l = new Lienzo(1.2);
		const hoja = [[84, 1, 0.34], [131, 0.9, 0.3], [228, 0.7, 0.24], [395, 0.45, 0.16], [690, 0.3, 0.1], [1180, 0.15, 0.06]];
		l.poner(golpear(azar, hoja, { blando: 1.2, roce: 0.6, tono: 1200 }), 0.002, 0.7);
		const giro = porPuntos([[0, 0], [0.12, 0], [0.35, 1], [0.7, 0.7], [1, 0]]);
		l.poner(bisagra(azar, 1.05, (t) => 27 + 17 * t, giro, [[166, 1, 0.05], [310, 0.8, 0.035], [610, 0.45, 0.022]]), 0, 0.36);
		// Un vacío que se llena: el aire entra de golpe y luego se calma.
		l.poner(aire(azar, 1.2, (t) => 160 + 480 * Math.min(1, t * 1.4), porPuntos([[0, 0], [0.1, 0], [0.38, 1], [1.2, 0]])), 0, 0.95);
		l.poner(golpear(azar, hoja, { blando: 3, roce: 0.1, tono: 700 }), 0.93, 0.32);
		return enUnaMesa(l.datos, 0.22);
	}
];

/** Las tres notas de cada insignia, en semitonos desde el do central, y las voces que llevan debajo. */
const INSIGNIAS = [
	{ notas: [2, 5, 9], debajo: [] }, // hierro: re, fa, la
	{ notas: [5, 9, 12], debajo: [] }, // latón: fa, la, do
	{ notas: [9, 12, 17], debajo: [-4] }, // plata: la, do, fa, con otra trompeta por debajo
	{ notas: [12, 17, 21], debajo: [-3, -8] } // pan de oro: do, fa, la, a tres voces
];

/** Un trazo de lápiz o de pluma: ruido con el grano del papel, que raspa más donde se aprieta. */
function trazo(azar, segundos, desde, hasta, volumen) {
	const grano = filtrar(ruido(azar, segundos), 'graves', 190);
	const forma = porPuntos([[0, 0], [segundos * 0.2, 1], [segundos * 0.7, 0.7], [segundos, 0]]);
	return soplo(azar, segundos, desde, hasta, forma).map(
		(m, i) => m * volumen * Math.min(1.6, 0.25 + 14 * Math.abs(grano[i]))
	);
}

const TIC = (azar, base, volumen, cola = 1) =>
	golpear(
		azar,
		[
			[base * 0.42, 0.55, 0.02 * cola],
			[base, 1, 0.013 * cola],
			[base * 1.63, 0.7, 0.01 * cola],
			[base * 2.35, 0.45, 0.007 * cola],
			[base * 3.3, 0.2, 0.005 * cola]
		],
		{ roce: 0.7, tono: base * 1.4, varia: 0.05 }
	).map((m) => m * volumen);

/**
 * Las recetas. `pico` es lo más fuerte que llega a sonar, en decibelios (5.13.6: los de la interfaz, por debajo de
 * -12; los demás, de -6). Lo que se oye cientos de veces va más bajo, y lo que dura, también: suena más que un golpe.
 */
export const EFECTOS = {
	// Una tecla de baquelita: el dedo la hunde y toca fondo.
	ui_tecla: {
		dura: 0.045,
		pico: -13,
		hacer(azar) {
			const tecla = [[480, 1, 0.022], [930, 0.8, 0.016], [1720, 0.5, 0.01], [2900, 0.25, 0.006]];
			const base = azar.entre(0.93, 1.07);
			const suya = tecla.map(([f, v, c]) => [f * base, v, c]);
			const l = new Lienzo(0.045);
			l.poner(golpear(azar, suya, { blando: 0.3, roce: 0.35, tono: 2400 }), 0.001, 0.45);
			l.poner(golpear(azar, suya, { blando: 0.4, roce: 0.5, tono: 1900 }), azar.entre(0.011, 0.015));
			return l.datos;
		}
	},
	// La palanca vence al muelle y cae al otro lado.
	ui_interruptor: {
		dura: 0.09,
		pico: -14,
		hacer(azar, cual) {
			const base = cual === 0 ? 1 : 0.86;
			const l = new Lienzo(0.09);
			l.poner(TIC(azar, 2100 * base, 0.35), 0.001);
			l.poner(soplo(azar, 0.018, 900, 3500, porPuntos([[0, 0], [0.012, 1], [0.018, 0]])), 0.002, 0.16);
			const palanca = [[390, 1, 0.05], [760, 0.8, 0.035], [1540, 0.7, 0.022], [2700, 0.45, 0.014], [4300, 0.2, 0.008]];
			l.poner(golpear(azar, palanca.map(([f, v, c]) => [f * base, v, c]), { blando: 0.2, roce: 0.8, tono: 2600 }), 0.019);
			return l.datos;
		}
	},
	// La muesca de un mando de radio: una bolita que cae en su sitio.
	ui_regulador: {
		dura: 0.03,
		pico: -18,
		hacer(azar) {
			const l = new Lienzo(0.03);
			l.poner(TIC(azar, azar.cerca(1750, 0.06), 1, 0.8), 0.001);
			return filtrar(l.datos, 'graves', 5200);
		}
	},
	// El trinquete: la uña salta el diente y cae en el siguiente. Son dos golpes, separados dos milésimas.
	dial_trinquete: {
		dura: 0.04,
		pico: -12,
		hacer(azar) {
			const base = azar.cerca(2350, 0.07);
			const l = new Lienzo(0.04);
			l.poner(TIC(azar, base * 1.12, azar.entre(0.3, 0.45)), 0.001);
			l.poner(TIC(azar, base, 1, 1.15), azar.entre(0.003, 0.0045));
			// El eje de latón en el que va la rueda.
			l.poner(golpear(azar, [[azar.cerca(690, 0.05), 1, 0.03]], { blando: 0.5 }), 0.004, 0.35);
			return l.datos;
		}
	},
	// La muesca de la rueda llega debajo de la cerca: acero contra latón macizo, con un poco de cuerpo.
	rueda_alineada: {
		dura: 0.25,
		pico: -8,
		hacer(azar) {
			const rueda = [
				[247, 0.9, 0.17], [431, 1, 0.19], [788, 0.75, 0.15], [1310, 0.5, 0.1], [2060, 0.35, 0.06], [3350, 0.2, 0.03]
			];
			const afina = azar.entre(0.95, 1.05);
			const suya = rueda.map(([f, v, c]) => [f * afina, v, c]);
			const l = new Lienzo(0.25);
			l.poner(TIC(azar, 2100, 0.3), 0.001);
			l.poner(golpear(azar, suya, { blando: 0.35, roce: 0.6, tono: 2200 }), 0.02);
			l.poner(sordo(0.12, 118, 0.09), 0.02, 0.32);
			return enUnaMesa(l.datos);
		}
	},
	// La cerca cae en las muescas de todas las ruedas a la vez. Es el golpe más importante del juego.
	cerca_cae: {
		dura: 0.34,
		pico: -7,
		// Es corto: se aprieta más, para que suene fuerte sin pasar del pico.
		aprieta: 2.4,
		hacer(azar) {
			const barra = [
				[126, 0.9, 0.24], [204, 1, 0.24], [352, 0.85, 0.19], [597, 0.65, 0.13], [1015, 0.45, 0.08], [1730, 0.3, 0.045],
				[2850, 0.15, 0.025]
			];
			const l = new Lienzo(0.34);
			l.poner(golpear(azar, barra, { blando: 0.4, roce: 0.6, tono: 1800 }), 0.001, 0.38);
			l.poner(golpear(azar, barra, { blando: 0.5, roce: 0.9, tono: 1500 }), 0.026);
			l.poner(sordo(0.24, 74, 0.17), 0.026, 0.5);
			l.poner(golpear(azar, barra, { blando: 0.8, roce: 0.2, tono: 1300 }), 0.071, 0.16);
			return enUnaMesa(l.datos, 0.2);
		}
	},
	// Un pasador que se desliza en su guía y hace tope.
	pestillo: {
		dura: 0.17,
		pico: -9,
		hacer(azar) {
			const l = new Lienzo(0.17);
			const tarda = azar.entre(0.062, 0.078);
			const desliza = filtrar(barrer(ruido(azar, tarda), (t) => 1000 + (1300 * t) / tarda, 1.6), 'graves', 4200);
			const rasca = tirones(azar, tarda, () => 260, 0.5);
			const forma = porPuntos([[0, 0], [0.012, 0.7], [tarda * 0.8, 1], [tarda, 0.2]]);
			l.poner(conForma(desliza, forma), 0.001, 0.6);
			l.poner(conForma(resonar(rasca, [[1480, 1, 0.006], [2600, 0.6, 0.004]]), forma), 0.001, 0.13);
			const tope = modosDe(azar.cerca(415, 0.06), [1, 1.58, 2.41, 3.9, 6.2], 1, 0.075, { baja: 0.55 });
			l.poner(golpear(azar, tope, { blando: 0.25, roce: 0.7, tono: 2300 }), tarda);
			l.poner(sordo(0.07, 128, 0.05), tarda, 0.3);
			return enUnaMesa(l.datos);
		}
	},
	// Hay tres grabaciones para los seis tipos de caja: la chapa, el acero y la puerta acorazada.
	puerta_abre: {
		dura: [0.7, 0.95, 1.15],
		pico: -9,
		grabaciones: [0, 0, 1, 1, 2, 2],
		hacer: (azar, cual) => PUERTAS[cual](azar)
	},
	// Se enciende la luz de dentro: un acorde abierto de vibráfono, casi a la vez, que se va apagando.
	luz_dentro: {
		dura: 1.4,
		pico: -11,
		hacer(azar) {
			const l = new Lienzo(1.5);
			[-7, 0, 4, 9, 14].forEach((semitonos, i) => {
				l.poner(vibrafono(azar, nota(semitonos), 1.9 - i * 0.2, 1 - i * 0.13), 0.002 + i * 0.034);
			});
			return cerrar(l.datos, 0.5);
		}
	},
	// Un sello de goma: el mango de madera, la goma en el papel y la mesa. Y se despega.
	sello_conforme: {
		dura: 0.22,
		pico: -9,
		hacer(azar) {
			const l = new Lienzo(0.22);
			l.poner(sordo(0.11, azar.cerca(104, 0.05), 0.075), 0.001, 0.8);
			l.poner(golpear(azar, [[212, 1, 0.05], [365, 0.7, 0.035], [640, 0.4, 0.02]], { blando: 1.6 }), 0.001, 0.8);
			l.poner(soplo(azar, 0.05, 700, 4200, golpeSeco(0.001, 0.035)), 0.001, 0.7);
			l.poner(soplo(azar, 0.03, 1100, 3800, porPuntos([[0, 0], [0.018, 1], [0.03, 0]])), azar.entre(0.138, 0.15), 0.16);
			return enUnaMesa(l.datos, 0.1);
		}
	},
	// El Escribano lee: un reloj de bolsillo por dentro y la plumilla que va tomando notas. En bucle.
	escribano_lee: {
		dura: 1.6,
		pico: -17,
		bucle: true,
		hacer(azar) {
			const l = new Lienzo(1.6, { circular: true });
			for (let i = 0; i < 8; i++) {
				const fuerte = i % 2 === 0;
				l.poner(TIC(azar, fuerte ? 2500 : 2050, fuerte ? 0.6 : 0.45, 0.9), i * 0.2);
				// La rueda de escape: un segundo contacto más flojo.
				l.poner(TIC(azar, 3300, 0.14, 0.7), i * 0.2 + 0.013);
			}
			// Una palabra, otra más corta y un tachón. Entre medias, la pluma está en el aire.
			for (const [cuando, dura] of [
				[0.08, 0.11], [0.22, 0.07], [0.31, 0.13], [0.47, 0.06], [0.55, 0.12], [0.9, 0.09], [1.02, 0.14], [1.22, 0.21]
			]) {
				l.poner(trazo(azar, dura, 1900, 5600, azar.entre(0.5, 0.8)), cuando);
			}
			return l.datos;
		}
	},
	// La máquina de escribir llega al final de la línea: el tipo golpea, avisa la campanilla y vuelve el carro.
	escribano_rechaza: {
		dura: 0.62,
		pico: -11,
		hacer(azar, cual) {
			const l = new Lienzo(0.62);
			l.poner(golpear(azar, [[330, 1, 0.04], [720, 0.8, 0.03], [1650, 0.6, 0.018], [3100, 0.3, 0.01]], { blando: 0.25, roce: 0.9, tono: 2300 }), 0.001, 0.75);
			l.poner(sordo(0.08, 122, 0.05), 0.001, 0.35);
			const base = cual === 0 ? 1865 : 1765;
			const campanilla = latiendo(modosDe(base, COPA, 1, 0.62, { baja: 0.9, apaga: 0.9 }), 0.0042);
			l.poner(golpear(azar, campanilla, { blando: 0.2, roce: 0.16, tono: 3000, varia: 0.004 }), 0.045, 0.62);
			// El carro corre por su cremallera y frena contra el tope.
			const desde = 0.2;
			const corre = 0.27;
			for (let t = 0, i = 0; t < corre; i++, t += azar.cerca(0.0125 + 0.004 * (t / corre), 0.08)) {
				l.poner(TIC(azar, 1550, 0.14 + 0.08 * Math.sin((Math.PI * t) / corre), 0.7), desde + t);
			}
			l.poner(soplo(azar, corre, 500, 2300, porPuntos([[0, 0], [0.06, 1], [corre * 0.85, 0.8], [corre, 0]])), desde, 0.09);
			l.poner(golpear(azar, [[210, 1, 0.07], [385, 0.8, 0.055], [820, 0.5, 0.035], [1700, 0.25, 0.018]], { blando: 0.5, roce: 0.5, tono: 1700 }), desde + corre, 0.6);
			return enUnaMesa(l.datos, 0.14);
		}
	},
	// Un lápiz que apunta algo deprisa: tres trazos y el punto.
	nota_margen: {
		dura: 0.28,
		pico: -14,
		hacer(azar) {
			const l = new Lienzo(0.28);
			let cuando = 0.002;
			for (const dura of [0.06, 0.045, 0.075]) {
				l.poner(trazo(azar, azar.cerca(dura, 0.15), 1300, 4300, azar.entre(0.8, 1)), cuando);
				cuando += dura * 1.2 + 0.006;
			}
			l.poner(golpear(azar, [[340, 1, 0.02], [910, 0.7, 0.012], [1900, 0.3, 0.007]], { blando: 0.6, roce: 0.3, tono: 1800 }), cuando + 0.012, 0.5);
			return l.datos;
		}
	},
	// La campanilla de un mostrador, dos veces. Suave: avisa, no asusta.
	alarma_suave: {
		dura: 0.75,
		pico: -13,
		hacer(azar) {
			const l = new Lienzo(0.75);
			// La copa de latón, y el zumbido grave de la peana.
			const campanilla = latiendo(
				[[612, 0.5, 0.3], [1175, 0.8, 0.85], [1930, 0.45, 0.4], [3290, 0.5, 0.34], [5900, 0.12, 0.12]],
				0.0036
			);
			for (const [cuando, volumen] of [[0.001, 1], [0.17, 0.85]]) {
				l.poner(golpear(azar, campanilla, { blando: 0.3, roce: 0.12, tono: 2600, varia: 0.004 }), cuando, volumen);
				// El botón, que baja y hace tope.
				l.poner(golpear(azar, [[420, 1, 0.03], [890, 0.6, 0.02]], { blando: 0.5, roce: 0.3, tono: 1800 }), cuando, 0.25);
			}
			return cerrar(l.datos, 0.3);
		}
	},
	// Un timbre eléctrico: un martillo que pega 21 veces por segundo en una campana de hierro. Nada pasa de 4 kHz.
	alarma_general: {
		dura: 1.3,
		pico: -12,
		hacer(azar) {
			const l = new Lienzo(1.5);
			const campana = latiendo(
				[[655, 0.8, 0.3], [1240, 1, 0.26], [1890, 0.6, 0.18], [2770, 0.35, 0.1], [3500, 0.15, 0.06]],
				0.006
			);
			for (let t = 0.002; t < 1.06; t += azar.cerca(1 / 21, 0.05)) {
				l.poner(golpear(azar, campana, { blando: 0.35, roce: 0.3, tono: 1900, varia: 0.006 }), t, azar.entre(0.8, 1));
			}
			const caja = filtrar(filtrar(l.datos, 'graves', 3300), 'graves', 3600);
			return conForma(caja, porPuntos([[0, 0.35], [0.12, 1], [1.02, 0.9], [1.3, 0]]));
		}
	},
	// Se enciende una linterna y se acercan dos pasos.
	linterna: {
		dura: 0.62,
		pico: -10,
		hacer(azar) {
			const l = new Lienzo(0.62);
			l.poner(TIC(azar, 1900, 0.5), 0.001);
			l.poner(golpear(azar, [[610, 1, 0.03], [1320, 0.8, 0.022], [2500, 0.5, 0.013]], { blando: 0.2, roce: 0.6, tono: 2700 }), 0.016, 0.6);
			for (const [cuando, volumen] of [[0.17, 0.8], [0.43, 1]]) {
				l.poner(sordo(0.12, azar.cerca(92, 0.05), 0.07), cuando, volumen * 0.8);
				l.poner(golpear(azar, [[230, 1, 0.04], [410, 0.6, 0.03], [980, 0.3, 0.014]], { blando: 1.1, roce: 0.4, tono: 1400 }), cuando, volumen * 0.8);
				// La suela, que acaba de posarse.
				l.poner(soplo(azar, 0.07, 500, 2400, porPuntos([[0, 0], [0.03, 1], [0.07, 0]])), cuando + 0.035, volumen * 0.12);
			}
			return enUnaMesa(l.datos, 0.22);
		}
	},
	// La cerradura por dentro, a través del estetoscopio: un latido y, muy lejos, el mecanismo.
	estetoscopio: {
		dura: 0.8,
		pico: -8,
		hacer(azar) {
			const l = new Lienzo(0.8);
			l.poner(sordo(0.24, 63, 0.2), 0.004);
			l.poner(golpear(azar, [[118, 1, 0.12], [186, 0.6, 0.08]], { blando: 5 }), 0.004, 0.55);
			l.poner(sordo(0.2, 74, 0.15), 0.31, 0.62);
			l.poner(golpear(azar, [[138, 1, 0.1], [215, 0.5, 0.07]], { blando: 4 }), 0.31, 0.38);
			for (const cuando of [0.16, 0.47, 0.6]) l.poner(TIC(azar, 900, 0.16, 2), cuando);
			return cerrar(filtrar(filtrar(l.datos, 'graves', 520), 'graves', 900), 0.1);
		}
	},
	// Un puñado de monedas cae en una bolsa de tela: chocan entre ellas y la tela las calla.
	monedas: {
		dura: 0.5,
		pico: -13,
		hacer(azar) {
			const l = new Lienzo(0.6);
			const cuantas = 9 + Math.floor(azar.entre(0, 4));
			l.poner(soplo(azar, 0.09, 160, 1300, golpeSeco(0.004, 0.08)), 0.004, 0.35);
			l.poner(sordo(0.08, 150, 0.05), 0.004, 0.25);
			for (let i = 0; i < cuantas; i++) {
				const cuando = 0.002 + 0.3 * (i / cuantas) ** 1.3 + azar.entre(0, 0.018);
				const moneda = modosDe(azar.entre(1950, 3300), DISCO, 1, azar.entre(0.05, 0.11), { baja: 0.5, apaga: 0.5 });
				l.poner(
					golpear(azar, moneda, { blando: 0.16, roce: 0.35, tono: 4200, varia: 0.02 }),
					cuando,
					azar.entre(0.45, 1) * (1 - 0.6 * (i / cuantas))
				);
			}
			return filtrar(enUnaMesa(l.datos), 'graves', 7200);
		}
	},
	// El alfiler entra en el terciopelo y suenan tres notas de trompeta con sordina.
	insignia: {
		dura: 0.92,
		pico: -12,
		hacer(azar, cual) {
			const { notas, debajo } = INSIGNIAS[cual];
			const l = new Lienzo(1);
			l.poner(TIC(azar, 2600, 0.22), 0.001);
			l.poner(soplo(azar, 0.05, 200, 1500, golpeSeco(0.003, 0.05)), 0.006, 0.4);
			const compas = [[0.09, 0.1], [0.23, 0.1], [0.37, 0.4]];
			notas.forEach((semitonos, i) => {
				const [cuando, dura] = compas[i];
				l.poner(trompeta(azar, nota(semitonos), dura), cuando);
				// Las otras trompetas entran con la última nota, la larga.
				if (i === 2) for (const d of debajo) l.poner(trompeta(azar, nota(semitonos + d), dura, 0.6), cuando + 0.006);
			});
			return cerrar(enUnaMesa(l.datos, 0.25), 0.08);
		}
	},
	// Ferro camina: patas de hojalata y un muelle dentro. Cuatro pasos por segundo, en bucle.
	ferro_pasos: {
		dura: 1,
		pico: -15,
		bucle: true,
		hacer(azar) {
			const l = new Lienzo(1, { circular: true });
			for (let paso = 0; paso < 4; paso++) {
				const cuando = paso * 0.25;
				const base = paso % 2 === 0 ? 1 : 0.88;
				const pata = [[720, 0.8, 0.03], [1360, 1, 0.026], [2430, 0.6, 0.018], [3900, 0.3, 0.01]];
				l.poner(golpear(azar, pata.map(([f, v, c]) => [f * base, v, c]), { blando: 0.2, roce: 0.5, tono: 2800 }), cuando);
				l.poner(TIC(azar, 2700 * base, 0.4), cuando + 0.062);
			}
			for (let i = 0; i < 32; i++) l.poner(TIC(azar, 3000, 0.07, 0.6), i / 32 + azar.entre(0, 0.003));
			return l.datos;
		}
	},
	// Una ficha de papel que se desliza sobre la mesa.
	ficha_papel: {
		dura: 0.17,
		pico: -18,
		hacer(azar) {
			const l = new Lienzo(0.17);
			const dura = azar.entre(0.13, 0.155);
			const roza = barrer(ruido(azar, dura), (t) => 1500 + (2300 * t) / dura, 0.8);
			const forma = porPuntos([[0, 0], [0.018, 0.55], [dura * 0.45, 0.35], [dura * 0.72, 1], [dura, 0]]);
			l.poner(conForma(roza, forma), 0.001);
			// Las fibras: chasquidos sueltos, pequeños y desiguales.
			for (let i = 0; i < 16; i++) {
				const cuando = azar.entre(0.004, dura);
				l.poner(soplo(azar, 0.004, 1800, 7000, golpeSeco(0.0002, 0.003)), cuando, azar.entre(0.2, 0.9) * forma(cuando));
			}
			return filtrar(l.datos, 'graves', 7500);
		}
	},
	// La campana del tranvía, que se toca con el pie: talán, talán.
	tranvia: {
		dura: 0.95,
		pico: -13,
		hacer(azar) {
			const l = new Lienzo(0.95);
			const gong = latiendo(
				[[534, 0.6, 1], [823, 0.8, 0.9], [1258, 0.75, 0.6], [1810, 0.5, 0.42], [2470, 0.35, 0.3], [3480, 0.2, 0.18], [4700, 0.08, 0.1]],
				0.0031
			);
			for (const [cuando, volumen] of [[0.001, 1], [0.24, 0.82]]) {
				l.poner(golpear(azar, gong, { blando: 0.35, roce: 0.4, tono: 2100, varia: 0.004 }), cuando, volumen);
			}
			return cerrar(enUnaMesa(l.datos), 0.4);
		}
	},
	// Una llave que entra a tirones en una cerradura con herrumbre, y no gira.
	llave_oxidada: {
		dura: 0.34,
		pico: -12,
		hacer(azar) {
			const l = new Lienzo(0.34);
			const raspa = porPuntos([[0, 0], [0.02, 1], [0.1, 0.5], [0.14, 0.9], [0.2, 0]]);
			const hierro = [[860, 1, 0.012], [1510, 0.8, 0.009], [2480, 0.5, 0.006]];
			l.poner(conForma(resonar(tirones(azar, 0.2, (t) => 125 - 230 * t, 0.45), hierro), raspa), 0.002, 0.42);
			l.poner(soplo(azar, 0.2, 900, 3800, raspa), 0.002, 0.3);
			for (const [i, cuando] of [0.03, 0.062, 0.09, 0.127].entries()) {
				l.poner(TIC(azar, 1900 - i * 90, 0.5), cuando + azar.entre(0, 0.006));
			}
			const tope = modosDe(azar.cerca(290, 0.04), [1, 1.71, 2.9, 5.2], 1, 0.085, { baja: 0.6 });
			l.poner(golpear(azar, tope, { blando: 0.6, roce: 0.5, tono: 1500 }), 0.215);
			return enUnaMesa(l.datos);
		}
	},
	// Una pasada de lija en una llave con óxido: el grano muerde, el chirrido de la llave oxidada sale al revés, hacia
	// arriba, y al final se oye el latón limpio.
	lija: {
		dura: 0.42,
		pico: -13,
		hacer(azar) {
			const l = new Lienzo(0.42);
			const pasa = 0.3;
			const muerde = porPuntos([[0, 0], [0.008, 0.45], [0.03, 0.75], [pasa * 0.6, 1], [pasa * 0.85, 0.8], [pasa, 0]]);
			// El grano de la lija: ruido que se atraganta muchas veces por segundo, y sube con la mano, que va más deprisa.
			const grano = filtrar(ruido(azar, pasa), 'graves', 240);
			const roza = barrer(ruido(azar, pasa), (t) => 1700 + (1900 * t) / pasa, 0.9);
			l.poner(conForma(roza, muerde).map((m, i) => m * Math.min(1.7, 0.3 + 12 * Math.abs(grano[i]))), 0.001, 0.75);
			const hierro = [[930, 1, 0.012], [1620, 0.8, 0.009], [2600, 0.45, 0.006]];
			const chirrido = resonar(tirones(azar, 0.24, (t) => 85 + 420 * t, 0.35), hierro);
			l.poner(conForma(chirrido, porPuntos([[0, 0], [0.05, 0.7], [0.19, 1], [0.24, 0]])), 0.05, 0.3);
			const laton = latiendo(modosDe(azar.cerca(1480, 0.02), BARRA.slice(0, 3), 1, 0.11, { baja: 0.8, apaga: 0.7 }), 0.004);
			l.poner(golpear(azar, laton, { blando: 0.35, roce: 0.1, tono: 2600, varia: 0.01 }), 0.292, 0.5);
			return cerrar(enUnaMesa(filtrar(l.datos, 'graves', 6500), 0.12), 0.05);
		}
	},
	// Un interruptor de pared, de porcelana: seco, con la pared detrás.
	modo_luz: {
		dura: 0.13,
		pico: -13,
		hacer(azar, cual) {
			const base = cual === 0 ? 1 : 0.88;
			const l = new Lienzo(0.13);
			l.poner(TIC(azar, 2500 * base, 0.3), 0.001);
			const porcelana = modosDe(880 * base, BARRA.slice(0, 3), 1, 0.045, { baja: 0.45, apaga: 0.7 });
			l.poner(golpear(azar, porcelana, { blando: 0.16, roce: 0.9, tono: 3100 }), 0.024);
			l.poner(golpear(azar, [[232, 1, 0.055], [402, 0.7, 0.04]], { blando: 0.8 }), 0.024, 0.75);
			return enUnaMesa(l.datos, 0.2);
		}
	}
};

/** Una pieza suelta que da un golpe: sus notas, movidas todas a la vez un poco cada vez. */
const pieza = (azar, notas, opciones) => {
	const base = azar.cerca(1, 0.05);
	return golpear(azar, notas.map(([f, v, c]) => [f * base, v, c]), opciones);
};

/**
 * Los sonidos del dial que se venden en el Mercado (plan 3.11.2), por su `id` en `contenido/cosmeticos.toml`. Duran lo mismo
 * que el de serie, `dial_trinquete`, y no suenan más fuerte: se pagan por cómo son, no por cuánto se oyen.
 */
export const DIALES = {
	// Dar cuerda a un reloj de bolsillo: la uña salta dos dientes muy finos, uno detrás de otro, y el muelle los aguanta.
	sonido_cuerda_de_reloj(azar) {
		const l = new Lienzo(0.04);
		const diente = [[1720, 0.5, 0.012], [3150, 1, 0.009], [4600, 0.5, 0.006], [6100, 0.2, 0.004]];
		const muelle = [[540, 1, 0.026], [1090, 0.5, 0.016]];
		for (const [cuando, cuanto] of [[0.001, 0.5], [azar.entre(0.0085, 0.0105), 1], [azar.entre(0.019, 0.021), 0.34]]) {
			l.poner(pieza(azar, diente, { blando: 0.1, roce: 0.45, tono: 3600 }), cuando, cuanto);
		}
		l.poner(pieza(azar, muelle, { blando: 0.6 }), 0.01, 0.5);
		return l.datos;
	},
	// La ruedecilla de un candado: cinc, más grueso y más apagado, y detrás el arco, que baila un poco en su agujero.
	sonido_candado(azar) {
		const l = new Lienzo(0.04);
		const rueda = [[410, 0.8, 0.03], [870, 1, 0.022], [1510, 0.6, 0.014], [2480, 0.25, 0.008]];
		const arco = [[1240, 1, 0.012], [2900, 0.6, 0.007]];
		l.poner(pieza(azar, rueda, { blando: 0.45, roce: 0.5, tono: 1700 }), 0.001);
		l.poner(pieza(azar, arco, { blando: 0.2, roce: 0.3, tono: 2600 }), azar.entre(0.014, 0.018), 0.3);
		return l.datos;
	},
	// Un ábaco: la cuenta corre por la varilla y da en la de al lado. Boj contra boj, sin nada de metal.
	sonido_abaco(azar) {
		const l = new Lienzo(0.04);
		const cuenta = [[690, 0.5, 0.02], [1180, 1, 0.017], [2240, 0.4, 0.009], [3300, 0.12, 0.005]];
		l.poner(pieza(azar, cuenta, { blando: 0.5, roce: 0.12, tono: 1900 }), 0.001);
		// La siguiente, que recibe el empujón.
		l.poner(pieza(azar, cuenta.map(([f, v, c]) => [f * 1.14, v, c]), { blando: 0.6, roce: 0.08, tono: 1900 }), azar.entre(0.009, 0.012), 0.45);
		return l.datos;
	},
	// La tecla de un telégrafo: la palanca cierra el contacto, y al soltarla da en el tope de arriba. La base es de madera.
	sonido_telegrafo(azar) {
		const l = new Lienzo(0.04);
		const contacto = [[760, 0.6, 0.02], [1640, 1, 0.014], [2750, 0.5, 0.009], [4200, 0.2, 0.005]];
		const base = [[215, 1, 0.03], [390, 0.6, 0.022]];
		l.poner(pieza(azar, contacto, { blando: 0.18, roce: 0.6, tono: 2300 }), 0.001);
		l.poner(pieza(azar, base, { blando: 1.2 }), 0.001, 0.75);
		l.poner(pieza(azar, contacto.map(([f, v, c]) => [f * 1.2, v, c * 0.8]), { blando: 0.2, roce: 0.35, tono: 2600 }), azar.entre(0.02, 0.022), 0.5);
		return l.datos;
	}
};

/** Una grabación terminada: la receta, sin nada por debajo de lo que se oye, cerrada y a su volumen. */
export function grabar(azar, { dura, pico, aprieta = 1.15, bucle = false, hacer }, cual) {
	const segundos = Array.isArray(dura) ? dura[cual] : dura;
	let sonido = hacer(azar, cual).slice(0, Math.round(segundos * RITMO));
	sonido = filtrar(sonido, 'agudos', 45, { circular: bucle });
	if (!bucle) sonido = cerrar(sonido);
	// Un golpe tiene un pico altísimo y muy corto. Redondearlo un poco deja subir lo demás sin que se note.
	return aPico(saturar(aPico(sonido, 0), aprieta), pico);
}

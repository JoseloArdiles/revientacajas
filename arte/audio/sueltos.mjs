// Los sonidos sueltos de cada sitio (tabla 5.13.2 del plan): lo que se reconoce y, por eso, no puede ir en un bucle. El juego
// toca uno cada 8 a 25 segundos por encima del ambiente, sin repetir, a veces más cerca y a veces por un lado o por el otro
// (`app/src/lib/audio/sueltos.ts`). Así un silbato sorprende la primera vez y no cansa la décima.
//
// Van en un solo canal, porque dónde suenan lo decide el juego, y casi todos, lejos: sin agudos y con el eco de su sitio.
// Los que tienen notas están en la tonalidad de la música, que suena a la vez, y a esos no se les cambia el tono.
import { bandoneon, clarinete, enMorse, hercios } from './instrumentos.mjs';
import { enAgua, enChapa, hoja, sello, silaba, varias } from './lugares.mjs';
import { sonoridad } from './medidas.mjs';
import {
	BARRA,
	barrer,
	cerrar,
	conForma,
	COPA,
	db,
	DISCO,
	eco,
	entreFrecuencias,
	filtrar,
	golpear,
	latiendo,
	Lienzo,
	modosDe,
	pico,
	porPuntos,
	resonar,
	RITMO,
	ruido,
	saturar,
	Sitio,
	tirones,
	vacio
} from './sintesis.mjs';

/** Lo que más fuerte puede llegar a sonar uno, en decibelios: encima del bucle, que llega a -4, los dos juntos caben. */
const TOPE = -9;

// --- Lo que suena -------------------------------------------------------------------------------------------------

/**
 * El silbato de un tren que se va: tres tubos con las notas de fa mayor, que es el acorde de la música de la Estación. Cada uno
 * llega a su nota desde abajo, porque la presión tarda, y al cerrarse la válvula se cae.
 */
function silbato(azar, donde, cuando, segundos) {
	const aire = porPuntos([[0, 0], [0.09, 0.8], [0.3, 1], [segundos - 0.2, 0.9], [segundos, 0]]);
	const sube = porPuntos([[0, 0.93], [0.16, 1], [segundos - 0.22, 1], [segundos, 0.94]]);
	const salida = vacio(segundos);
	for (const [nota, volumen] of [['fa4', 1], ['la4', 0.8], ['do5', 0.62]]) {
		const suya = hercios(nota) * azar.cerca(1, 0.004);
		let giro = azar.entre(0, 6);
		for (let i = 0; i < salida.length; i++) {
			const t = i / RITMO;
			giro += (2 * Math.PI * suya * sube(t) * (1 + 0.003 * Math.sin(2 * Math.PI * 6.1 * t))) / RITMO;
			salida[i] += volumen * aire(t) * (Math.sin(giro) + 0.3 * Math.sin(2 * giro) + 0.14 * Math.sin(3 * giro));
		}
	}
	const soplo = conForma(entreFrecuencias(ruido(azar, segundos), 500, 1800), aire);
	donde.poner(salida.map((m, i) => m + soplo[i] * 0.5), cuando);
}

/** Una locomotora que purga: el vapor sale de golpe, ancho y sordo, y se va deshaciendo en el andén. */
function purga(azar, donde, cuando, segundos) {
	const nube = barrer(ruido(azar, segundos), (t) => 380 + 700 * Math.exp((-2.6 * t) / segundos), 0.6);
	donde.poner(conForma(nube, porPuntos([[0, 0], [0.12, 1], [segundos * 0.3, 0.6], [segundos * 0.7, 0.2], [segundos, 0]])), cuando);
	donde.poner(golpear(azar, [[140, 1, 0.12], [262, 0.7, 0.08], [510, 0.3, 0.04]], { blando: 2, varia: 0.05 }), cuando, 0.5);
}

/**
 * Un perro que ladra dos calles más allá. Las cuerdas dan unos cientos de golpes por segundo, suben y se caen en una décima, y la
 * boca se abre y se cierra encima: por eso es «guau» y no un bocinazo.
 */
function ladrido(azar, donde, cuando, { nota, volumen }) {
	const dura = azar.entre(0.17, 0.22);
	const tono = porPuntos([[0, 0.72], [dura * 0.3, 1.22], [dura, 0.62]]);
	const garganta = tirones(azar, dura, (t) => nota * tono(t), 0.05);
	const ronca = entreFrecuencias(ruido(azar, dura), 500, 1900);
	const boca = resonar(garganta.map((m, i) => m + ronca[i] * 0.05), [[430, 0.8, 0.012], [820, 1, 0.011], [1420, 0.55, 0.008], [2300, 0.2, 0.005]]);
	donde.poner(conForma(boca, porPuntos([[0, 0], [0.018, 1], [dura * 0.55, 0.7], [dura, 0]])), cuando, volumen);
}

/**
 * Una radio detrás de una ventana: cuatro compases de algo que se bailaba, en el re menor del barrio. De un altavoz pequeño solo
 * salen los medios, y entre la nota y el aire se oye la emisora. Cada nota es `[cuándo, cuál, cuánto, con qué fuerza]`.
 */
function radioVieja(azar, { canta, acordes, segundos }) {
	const banda = new Lienzo(segundos + 0.6);
	for (const [cuando, nota, dura, fuerza = 0.6] of canta) banda.poner(clarinete(azar, hercios(nota), dura, fuerza), cuando, 1);
	for (const [cuando, notas, dura] of acordes) {
		for (const nota of notas.split('+')) banda.poner(bandoneon(azar, hercios(nota), dura, 0.4), cuando, 0.4);
	}
	const emisora = entreFrecuencias(ruido(azar, segundos + 0.6), 500, 2200);
	const altavoz = saturar(entreFrecuencias(banda.datos, 330, 2100).map((m, i) => m + emisora[i] * 0.012), 2);
	// Alguien abre la ventana y la vuelve a cerrar.
	return conForma(altavoz, porPuntos([[0, 0], [0.7, 1], [segundos - 0.8, 1], [segundos + 0.5, 0]]));
}

/** El plato de una báscula, que va tocando su tope cada vez más flojo y más seguido, hasta que se queda quieto. */
function plato(azar, donde, cuando, volumen, nota) {
	let t = cuando;
	for (let i = 0; i < 6; i++) {
		donde.poner(golpear(azar, modosDe(nota, DISCO, 1, 0.42, { baja: 1.1, apaga: 1 }), { blando: 1.1, roce: 0.1, tono: 1500, varia: 0.012 }), t, volumen * 0.66 ** i);
		t += 0.46 * 0.8 ** i;
	}
}

/**
 * Una gaviota que protesta: varios gritos seguidos, cada uno más corto y más bajo que el de antes. La nota sube como un gallo y se
 * deja caer, y tiembla tan deprisa que raspa.
 */
function gaviota(azar, donde, cuando, gritos, nota) {
	let t = cuando;
	for (let i = 0; i < gritos; i++) {
		const queda = 1 - (0.45 * i) / gritos;
		const dura = azar.entre(0.36, 0.46) * queda;
		const tono = porPuntos([[0, 0.72], [dura * 0.28, 1.18], [dura * 0.55, 1.05], [dura, 0.7]]);
		const forma = porPuntos([[0, 0], [dura * 0.2, 1], [dura * 0.6, 0.75], [dura, 0]]);
		const base = nota * (1 - (0.13 * i) / gritos) * azar.cerca(1, 0.03);
		let giro = 0;
		const grita = vacio(dura).map((_, k) => {
			const x = k / RITMO;
			giro += (2 * Math.PI * base * tono(x)) / RITMO;
			const raspa = 1 - 0.45 * (0.5 + 0.5 * Math.sin(2 * Math.PI * 31 * x));
			return forma(x) * raspa * (Math.sin(giro) + 0.62 * Math.sin(2 * giro) + 0.3 * Math.sin(3 * giro) + 0.12 * Math.sin(4 * giro));
		});
		donde.poner(grita, t, azar.entre(0.75, 1) * queda);
		t += dura + azar.entre(0.07, 0.16);
	}
}

/**
 * Una farola que no acaba de encender. Zumba en la, como los cables, y el tubo parpadea: se corta, chasquea y vuelve. Cuando se
 * queda fija ya no se oye.
 */
function farola(azar, segundos) {
	const cortes = varias(5, () => azar.entre(0.15, segundos * 0.7)).sort((a, b) => a - b);
	const luce = (t) => (cortes.some((c) => t > c && t < c + 0.07) ? 0.08 : 1);
	const forma = porPuntos([[0, 0], [0.05, 1], [segundos * 0.6, 0.75], [segundos, 0]]);
	const giro = (2 * Math.PI * hercios('la2')) / RITMO;
	const l = new Lienzo(segundos + 0.1);
	const zumba = vacio(segundos).map((_, i) =>
		[1, 0.9, 0.7, 0.55, 0.34, 0.22, 0.15].reduce((s, v, n) => s + v * Math.sin((n + 1) * giro * i + n), 0) * luce(i / RITMO));
	l.poner(conForma(filtrar(zumba, 'graves', 900), forma), 0, 0.16);
	for (const c of [0.004, ...cortes, ...cortes.map((c) => c + 0.07)]) {
		l.poner(golpear(azar, [[azar.entre(900, 1500), 1, 0.008], [azar.entre(1900, 2600), 0.5, 0.005]], { blando: 0.25, roce: 0.3, tono: 2200 }), c, azar.entre(0.25, 0.6));
	}
	return l.datos;
}

/** Unos pasos que cruzan el mármol del fondo: llegan, pasan por delante y se van. */
function cruzar(azar, donde, cuantos, cada) {
	const suela = varias(5, () => golpear(azar, [[156, 1, 0.05], [330, 0.6, 0.035], [790, 0.3, 0.018]], { blando: 1, roce: 0.2, tono: 1500, varia: 0.05 }));
	for (let i = 0; i < cuantos; i++) {
		donde.poner(suela[i % 5], 0.05 + i * cada + azar.entre(0, 0.05), Math.sin((Math.PI * (i + 0.8)) / (cuantos + 0.6)));
	}
}

/** Unas pasadas de lima, sin prisa: los dientes, uno detrás de otro, en un hierro sujeto a un banco. */
function limar(azar, donde, cuando, pasadas) {
	for (let i = 0; i < pasadas; i++) {
		const dura = azar.entre(0.3, 0.4);
		const dientes = tirones(azar, dura, (t) => 170 + (120 * t) / dura, 0.3);
		const hierro = resonar(dientes, [[610, 0.6, 0.02], [1270, 1, 0.012], [1980, 0.6, 0.007]]);
		donde.poner(conForma(hierro, porPuntos([[0, 0], [dura * 0.3, 0.8], [dura * 0.8, 1], [dura, 0]])), cuando, azar.entre(0.7, 1));
		cuando += azar.entre(0.72, 0.86);
	}
}

/** Una costura a pedal: arranca despacio, coge su paso y afloja al llegar al final de la tela. */
function coser(azar, donde, cuando, segundos) {
	const puntadas = varias(5, () =>
		golpear(azar, [[118, 1, 0.045], [236, 0.6, 0.03], [590, 0.35, 0.014], [1240, 0.15, 0.008]], { blando: 1.1, roce: 0.12, tono: 1500, varia: 0.03 }));
	const ritmo = porPuntos([[0, 3.5], [segundos * 0.3, 8.6], [segundos * 0.8, 8.2], [segundos, 3]]);
	for (let t = 0, i = 0; t < segundos; t += azar.cerca(1 / ritmo(t), 0.03), i++) {
		donde.poner(puntadas[i % 5], cuando + t, (i % 2 ? 0.75 : 1) * azar.entre(0.85, 1));
	}
}

/**
 * Un tranvía que toma la curva, lejos: rueda sordo, pasa las juntas de dos en dos y las pestañas de las ruedas gimen
 * contra el raíl. El gemido no llega a ser una nota: sube, tiembla y baja.
 */
function enLaCurva(azar, donde, cuando, segundos) {
	const pasa = porPuntos([[0, 0], [segundos * 0.45, 1], [segundos * 0.7, 0.8], [segundos, 0]]);
	const rueda = entreFrecuencias(ruido(azar, segundos), 70, 260);
	donde.poner(conForma(rueda, pasa), cuando, 1.1);
	const golpes = varias(4, () => golpear(azar, [[104, 1, 0.13], [187, 0.7, 0.09], [342, 0.4, 0.06], [760, 0.15, 0.04]], { blando: 1.5, varia: 0.03 }));
	for (let t = 0.5, i = 0; t < segundos - 0.5; t += 0.94, i++) {
		for (const [mas, cuanto] of [[0, 1], [0.13, 0.7]]) donde.poner(golpes[(2 * i + (mas ? 1 : 0)) % 4], cuando + t + mas, 0.9 * cuanto * pasa(t));
	}
	const gime = barrer(ruido(azar, segundos), (t) => 610 + 130 * Math.sin((Math.PI * t) / segundos) + 14 * Math.sin(2 * Math.PI * 5.3 * t), 34);
	const roza = porPuntos([[0, 0], [segundos * 0.3, 0], [segundos * 0.5, 1], [segundos * 0.62, 0.45], [segundos * 0.74, 0.9], [segundos * 0.92, 0]]);
	donde.poner(conForma(gime, roza), cuando, 2.6);
}

/** La cadena de una grúa que recoge: eslabones que pasan por la polea, de dos en dos, y al parar uno que se queda bailando. */
function cadena(azar, donde, cuando, eslabones) {
	const hierro = varias(7, () => golpear(azar, modosDe(azar.cerca(690, 0.12), BARRA, 1, 0.13, { baja: 0.9, apaga: 0.8 }), { blando: 0.5, roce: 0.2, tono: 1900 }));
	let t = cuando;
	for (let i = 0; i < eslabones; i++) {
		donde.poner(hierro[i % 7], t, (i % 2 ? 0.55 : 1) * azar.entre(0.6, 1));
		t += i < eslabones - 3 ? azar.cerca(i % 2 ? 0.24 : 0.13, 0.15) : 0.3 + 0.16 * (i - eslabones + 4);
	}
}

/** La sirena de niebla: dos bocinas casi iguales, muy graves, que se dejan caer al quedarse sin aire. */
function sirena(segundos, nota) {
	const aire = porPuntos([[0, 0], [0.3, 0.9], [segundos * 0.5, 1], [segundos - 0.45, 0.85], [segundos, 0]]);
	const cae = porPuntos([[0, 0.985], [0.25, 1], [segundos - 0.6, 1], [segundos, 0.93]]);
	const salida = vacio(segundos);
	for (const [suya, volumen] of [[nota, 1], [nota * 1.006, 0.6]]) {
		let giro = 0;
		for (let i = 0; i < salida.length; i++) {
			const t = i / RITMO;
			giro += (2 * Math.PI * suya * cae(t)) / RITMO;
			for (let n = 1; n <= 7; n++) salida[i] += Math.sin(n * giro) * n ** -0.8 * volumen * aire(t);
		}
	}
	return salida;
}

/** Un teléfono de baquelita: el macillo va y viene entre sus dos campanas. Al segundo timbrazo, si `cogen`, descuelgan. */
function telefono(azar, donde, cuando, cogen) {
	const campanas = [1015, 1262].map((nota) =>
		varias(3, () => golpear(azar, latiendo([[nota, 1, 0.75], [nota * 2.74, 0.3, 0.3], [nota * 0.51, 0.25, 0.2]], 0.003), { blando: 0.6, varia: 0.004 })));
	const caja = varias(3, () => golpear(azar, [[340, 1, 0.03], [690, 0.5, 0.016]], { blando: 1.2, varia: 0.05 }));
	for (const [desde, dura] of [[0, 1.25], [3, cogen ? 0.7 : 1.25]]) {
		for (let t = 0, i = 0; t < dura; t += azar.cerca(0.043, 0.03), i++) {
			const llega = Math.min(1, 0.5 + t / 0.2);
			donde.poner(campanas[i % 2][i % 3], cuando + desde + t, 0.3 * llega);
			donde.poner(caja[i % 3], cuando + desde + t, 0.2);
		}
	}
	if (cogen) donde.poner(golpear(azar, [[210, 1, 0.07], [455, 0.7, 0.04], [980, 0.3, 0.015]], { blando: 1.2 }), cuando + 3.95, 1.1);
}

/**
 * La radio de la policía: el chasquido al abrir, una voz que da un aviso y el chasquido al cerrar. Solo se sabe que alguien
 * habla, no lo que dice: una frase que se entendiera la estaría leyendo también quien lee código.
 */
function aviso(azar, donde, cuando, silabas) {
	const chasquido = (t, volumen) =>
		donde.poner(conForma(entreFrecuencias(ruido(azar, 0.16), 700, 2300), porPuntos([[0, 0], [0.004, 1], [0.1, 0.6], [0.16, 0]])), t, volumen);
	chasquido(cuando, 0.32);
	let t = cuando + 0.24;
	const voz = azar.entre(104, 122);
	for (let i = 0; i < silabas; i++) {
		const dura = azar.entre(0.12, 0.19) * (i === silabas - 1 ? 1.5 : 1);
		// La frase va cayendo, y cada tres o cuatro sílabas una sube.
		const nota = voz * (1.12 - (0.22 * i) / silabas) * (i % 4 === 1 ? 1.12 : 1);
		donde.poner(silaba(azar, dura, nota), t, 0.5);
		if (azar.uno() < 0.45) donde.poner(conForma(entreFrecuencias(ruido(azar, 0.05), 1200, 2600), porPuntos([[0, 0], [0.02, 1], [0.05, 0]])), t - 0.03, 0.22);
		t += dura + azar.entre(0.015, 0.05) + (azar.uno() < 0.14 ? 0.16 : 0);
	}
	// Mientras el canal está abierto, se oye el aire.
	const abierto = t + 0.12 - cuando;
	donde.poner(conForma(entreFrecuencias(ruido(azar, abierto), 700, 2200), porPuntos([[0, 0], [0.05, 1], [abierto - 0.05, 1], [abierto, 0]])), cuando, 0.045);
	chasquido(t + 0.1, 0.26);
}

/**
 * Una tirada de ruleta: la bola corre por el canto de madera, cada vuelta un poco más despacio, y se la oye pasar. Al caer
 * tropieza con los topes de latón, salta de un sitio a otro, cada vez menos, y se queda en uno.
 */
function tirada(azar, sitio, cuando, { gira, volumen, lado }) {
	const [deprisa, despacio] = [1.75, 0.7];
	const vueltas = (t) => deprisa * t + ((despacio - deprisa) * t * t) / (2 * gira);
	const madera = resonar(ruido(azar, gira), [[430, 0.5, 0.014], [860, 1, 0.009], [1490, 0.7, 0.006], [2300, 0.25, 0.004]]);
	const corre = porPuntos([[0, 0], [0.5, 1], [gira * 0.7, 0.75], [gira - 0.15, 0.55], [gira, 0]]);
	// Dos veces, una por cada lado de la rueda: cuando se aleja del uno, llega al otro.
	for (const [fase, separa] of [[0, -0.14], [0.5, 0.14]]) {
		const pasa = (t) => (0.5 + 0.5 * Math.cos(2 * Math.PI * (vueltas(t) + fase))) ** 2;
		sitio.poner(conForma(madera, (t) => corre(t) * (0.18 + 0.82 * pasa(t))), cuando, volumen * 0.045, lado + separa);
	}
	const topes = varias(3, () => golpear(azar, [[640, 0.7, 0.03], [1270, 1, 0.022], [2180, 0.5, 0.013]], { blando: 0.35, roce: 0.15, tono: 2000, varia: 0.06 }));
	const saltos = varias(6, () => golpear(azar, [[480, 0.8, 0.026], [930, 1, 0.018], [1720, 0.45, 0.01]], { blando: 0.5, roce: 0.12, tono: 1700, varia: 0.09 }));
	let t = cuando + gira - 0.1;
	for (const cuanto of [1, 0.75]) {
		sitio.poner(topes[Math.floor(azar.entre(0, 3))], t, volumen * 1.7 * cuanto, lado + azar.entre(-0.1, 0.1));
		t += azar.entre(0.16, 0.26);
	}
	for (let espera = 0.21, i = 0; espera > 0.034; espera *= azar.entre(0.76, 0.9), i++) {
		sitio.poner(saltos[i % 6], t, volumen * (0.4 + 5 * espera) * azar.entre(0.7, 1), lado + azar.entre(-0.06, 0.06));
		t += espera;
	}
	sitio.poner(golpear(azar, [[290, 1, 0.05], [560, 0.6, 0.03], [1150, 0.2, 0.012]], { blando: 1.1 }), t + 0.05, volumen, lado);
}

/** Unas fichas que alguien va dejando caer una sobre otra, en un paño: son de barro, no de metal, y no tintinean. */
function fichas(azar, sitio, cuando, cuantas, { cada, volumen, lado }) {
	let t = cuando;
	for (let i = 0; i < cuantas; i++) {
		const barro = golpear(azar, [[790, 0.5, 0.014], [1540, 1, 0.011], [2460, 0.6, 0.008]], { blando: 0.4, roce: 0.2, tono: 2200, varia: 0.05 });
		sitio.poner(barro, t, volumen * azar.entre(0.55, 1), lado);
		t += azar.cerca(cada, 0.35);
	}
	sitio.poner(golpear(azar, [[128, 1, 0.05], [236, 0.6, 0.035]], { blando: 4, varia: 0.05 }), t + 0.05, volumen * 0.6, lado);
}

/** Un vaso que se deja en la barra, con algo dentro: casi todo es madera. Sin brindis: sonaría a campanilla, y aquí esa avisa. */
function vaso(azar, sitio, cuando, volumen, lado) {
	const cristal = golpear(azar, [[1320, 0.6, 0.12], [2110, 0.3, 0.07], [3050, 0.12, 0.04]], { blando: 0.7, varia: 0.05 });
	const barra = golpear(azar, [[176, 1, 0.08], [338, 0.6, 0.05], [702, 0.25, 0.025]], { blando: 1.6, varia: 0.05 });
	sitio.poner(barra, cuando, volumen, lado);
	sitio.poner(cristal, cuando + 0.004, volumen * 0.5, lado);
}

/** Todo por triplicado: tres veces el tampón y tres veces el papel, y la última con más ganas. */
function triplicado(azar, donde, cuando, volumen, lado) {
	for (const [i, cuanto] of [0.8, 0.85, 1].entries()) sello(azar, donde, cuando + i * 0.94, volumen * cuanto, lado);
}

/** Una ventanilla de guillotina: salta el pestillo, el bastidor sube a tirones, con su cristal temblando, y da arriba. */
function ventanilla(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[620, 1, 0.03], [1390, 0.6, 0.018], [2240, 0.25, 0.01]], { blando: 0.5, roce: 0.1, tono: 2000 }), cuando, volumen * 0.5, lado);
	const dura = 0.8;
	const guias = tirones(azar, dura, (t) => 42 + 95 * Math.sin((Math.PI * t) / dura), 0.35);
	const bastidor = resonar(guias, [[174, 1, 0.035], [342, 0.8, 0.026], [655, 0.45, 0.016], [1480, 0.22, 0.02], [2130, 0.1, 0.014]]);
	donde.poner(conForma(bastidor, porPuntos([[0, 0], [0.2, 0.7], [0.62, 1], [dura, 0]])), cuando + 0.3, volumen * 0.15, lado);
	const tope = [[118, 1, 0.13], [231, 0.8, 0.09], [447, 0.4, 0.05], [1510, 0.12, 0.05]];
	donde.poner(golpear(azar, tope, { blando: 1.5, varia: 0.05 }), cuando + 1.07, volumen, lado);
}

/**
 * El ascensor de reja. Alguien cierra la reja, que traquetea y se aprieta al llegar al tope; arranca el motor, que zumba en
 * la, como los cables; pasa un piso tras otro, cada vez más lejos, y se para. `sube` son los segundos de viaje. Lo de `aqui`
 * se oye al lado, y lo de `arriba`, por el hueco.
 */
function ascensor(azar, aqui, arriba, cuando, { sube, volumen, lado }) {
	const reja = (donde, desde, dura, cuanto) => {
		const tijeras = tirones(azar, dura, (t) => 17 + (30 * t) / dura, 0.3);
		const laton = resonar(tijeras, [[410, 0.8, 0.034], [830, 1, 0.026], [1420, 0.6, 0.017], [2210, 0.3, 0.01]]);
		donde.poner(conForma(laton, porPuntos([[0, 0], [dura * 0.2, 0.7], [dura * 0.85, 1], [dura, 0]])), desde, volumen * 0.14 * cuanto, lado);
		const tope = [[146, 1, 0.13], [305, 0.8, 0.09], [670, 0.45, 0.06], [1260, 0.2, 0.05]];
		donde.poner(golpear(azar, tope, { blando: 1.3, varia: 0.05 }), desde + dura - 0.02, volumen * cuanto, lado);
	};
	reja(aqui, cuando, 0.85, 1);
	const sale = cuando + 1.7;
	const rele = (donde, desde, cuanto) =>
		donde.poner(golpear(azar, [[92, 1, 0.16], [184, 0.9, 0.11], [372, 0.5, 0.06], [790, 0.2, 0.03]], { blando: 2, varia: 0.04 }), desde, volumen * cuanto, lado);
	rele(aqui, sale, 0.7);
	// El motor coge su nota al arrancar y la suelta al frenar. Mientras, la cabina se aleja.
	const nota = porPuntos([[0, 0.55], [0.9, 1], [sube - 0.8, 1], [sube, 0.5]]);
	const suena = porPuntos([[0, 0], [0.4, 1], [sube * 0.6, 0.7], [sube - 0.5, 0.5], [sube, 0]]);
	const motor = vacio(sube);
	let giro = 0;
	for (let i = 0; i < motor.length; i++) {
		const t = i / RITMO;
		giro += (2 * Math.PI * 110 * nota(t)) / RITMO;
		const late = 1 + 0.16 * Math.sin(2 * Math.PI * 6.3 * t);
		motor[i] = suena(t) * late * [1, 0.8, 0.5, 0.34, 0.2, 0.12].reduce((s, v, n) => s + v * Math.sin((n + 1) * giro), 0);
	}
	aqui.poner(filtrar(motor, 'graves', 620), sale, volumen * 0.13, lado);
	// Las guías rozan, y en cada piso hay un tope que suena al pasar.
	aqui.poner(conForma(entreFrecuencias(ruido(azar, sube), 160, 620), suena), sale, volumen * 0.2, lado);
	for (let t = 1.5; t < sube - 0.7; t += 1.6) {
		const piso = golpear(azar, [[205, 1, 0.06], [440, 0.7, 0.04], [1010, 0.25, 0.022]], { blando: 1, varia: 0.05 });
		aqui.poner(piso, sale + t, volumen * 0.55 * suena(t), lado);
	}
	rele(arriba, sale + sube - 0.05, 0.9);
	reja(arriba, sale + sube + 0.9, 0.95, 0.8);
}

/**
 * El timbre de recepción: el botón, que baja, y la copa. Uno solo y sin brillo. En la caja, dos seguidos son la alarma, y uno
 * agudo quiere decir «no compila»: este es más grave que los dos y viene de la otra punta del vestíbulo.
 */
function timbre(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[310, 1, 0.03], [640, 0.5, 0.018]], { blando: 1.2, varia: 0.05 }), cuando, volumen * 0.5, lado);
	const copa = latiendo(modosDe(698, COPA, 1, 0.8, { baja: 1.5, apaga: 1 }), 0.003);
	donde.poner(golpear(azar, copa, { blando: 0.9, varia: 0.003 }), cuando + 0.012, volumen, lado);
}

/**
 * Alguien que transmite. Un punto dura `punto` segundos, y lo demás sale de ahí, pero es una mano: ninguna señal mide justo
 * lo que tiene que medir. Es un pitido grave, que entra y sale en unos milisegundos para no chasquear. Devuelve cuándo acaba.
 */
function transmitir(azar, donde, cuando, palabra, { punto, nota, volumen, lado }) {
	let acaba = cuando;
	for (const [desde, cuanto] of enMorse(palabra)) {
		const dura = cuanto * punto * azar.cerca(1, 0.06);
		const giro = (2 * Math.PI * hercios(nota)) / RITMO;
		const onda = vacio(dura).map((_, i) => Math.sin(giro * i) + 0.16 * Math.sin(2 * giro * i) + 0.05 * Math.sin(3 * giro * i));
		const empieza = cuando + (desde + azar.entre(-0.1, 0.1)) * punto;
		donde.poner(conForma(onda, porPuntos([[0, 0], [0.012, 1], [dura - 0.016, 0.94], [dura, 0]])), empieza, volumen, lado);
		acaba = empieza + dura;
	}
	return acaba;
}

/**
 * Un cartucho que viaja por el tubo neumático: el aire lo empuja, silba grave en el latón y pasa las uniones, y se le oye
 * cruzar el techo. Si llega aquí, levanta la tapa, cae en su bandeja y el tubo se queda soplando.
 */
function porElTubo(azar, donde, cuando, { viaja, volumen, llega = true }) {
	const poner = (sonido, luego, cuanto) => donde.poner(sonido, cuando + luego, volumen * cuanto);
	const cerca = llega ? porPuntos([[0, 0], [viaja * 0.5, 0.45], [viaja * 0.92, 1], [viaja, 0]]) : porPuntos([[0, 0], [0.12, 1], [viaja * 0.4, 0.5], [viaja, 0]]);
	const aire = ruido(azar, viaja);
	// Dos notas del mismo tubo, que suben y bajan con la prisa que lleva.
	const prisa = (t) => 0.75 + 0.45 * Math.sin((Math.PI * t) / viaja);
	for (const [nota, cuanto, q] of [[330, 1, 3], [690, 0.45, 4]]) poner(conForma(barrer(aire, (t) => nota * prisa(t), q), cerca), 0, 1.5 * cuanto);
	const roza = resonar(tirones(azar, viaja, (t) => 55 * prisa(t), 0.4), [[410, 1, 0.02], [835, 0.7, 0.013], [1430, 0.3, 0.008]]);
	poner(conForma(roza, cerca), 0, 0.08);
	for (let t = 0.3; t < viaja - 0.15; t += 0.42) {
		poner(golpear(azar, [[268, 1, 0.07], [540, 0.6, 0.05], [1090, 0.25, 0.03]], { blando: 1.2, varia: 0.05 }), t, 0.5 * cerca(t));
	}
	if (!llega) return;
	poner(golpear(azar, [[320, 0.8, 0.05], [655, 1, 0.04], [1240, 0.45, 0.025]], { blando: 0.8, roce: 0.08, tono: 1800, varia: 0.04 }), viaja, 0.8);
	for (const [luego, cuanto] of [[0.2, 1], [0.37, 0.4], [0.47, 0.2]]) {
		poner(golpear(azar, [[128, 1, 0.11], [251, 0.8, 0.09], [585, 0.4, 0.1], [1015, 0.2, 0.08]], { blando: 1.8, varia: 0.04 }), viaja + luego, cuanto);
	}
	poner(conForma(barrer(ruido(azar, 0.9), (t) => 420 - 220 * t, 1.6), porPuntos([[0, 0], [0.06, 0.8], [0.9, 0]])), viaja, 0.55);
}

/**
 * Unos martillazos. El golpe bueno cae en el hierro caliente, que es blando y casi no suena; lo que canta es el rebote, que
 * da en el yunque pelado, cada vez más flojo y más seguido. El yunque está en la, con su octava y su quinta: la nota que cabe
 * en casi cualquier acorde de la música.
 */
function martillazos(azar, donde, cuando, golpes, { volumen, lado }) {
	const hierro = (cuanto) => [[440, 0.7, 0.95], [441.3, 0.42, 0.7], [880, 0.62, 0.6], [1319, 0.34, 0.34], [1862, 0.08, 0.1]].map(([f, v, c]) => [f, v * cuanto, c]);
	let t = cuando;
	for (const fuerza of golpes) {
		const golpe = golpear(azar, [[84, 1, 0.13], [151, 0.8, 0.09], [268, 0.45, 0.06], [530, 0.2, 0.04]], { blando: 4.5, varia: 0.03 });
		donde.poner(golpe, t, volumen * 0.8 * fuerza, lado);
		donde.poner(golpear(azar, hierro(1), { blando: 1.2, varia: 0.001 }), t, volumen * 0.2 * fuerza, lado);
		for (const [luego, cuanto] of [[0.205, 0.42], [0.335, 0.24], [0.42, 0.13], [0.475, 0.07]]) {
			donde.poner(golpear(azar, hierro(1), { blando: 0.8, varia: 0.001 }), t + azar.cerca(luego, 0.03), volumen * cuanto * fuerza, lado);
		}
		t += azar.cerca(1.08, 0.03);
	}
}

/**
 * Una paloma que arrulla: «cu-curru-cuu». Es casi solo una nota, porque canta con el pico cerrado, y la del medio va ronca, con
 * el buche temblando. Nunca se queda en un tono: sube y cae.
 */
function arrullo(azar, donde, cuando, { nota, volumen, lado }) {
	for (const [desde, dura, puntos, ronca] of [
		[0, 0.2, [0.84, 0.94, 0.9], 0], [0.28, 0.66, [0.92, 1.09, 0.94], 0.6], [1.04, 0.38, [0.93, 0.88, 0.78], 0.15]
	]) {
		const largo = azar.cerca(dura, 0.06);
		const tono = porPuntos([[0, puntos[0]], [largo * 0.35, puntos[1]], [largo, puntos[2]]]);
		const forma = porPuntos([[0, 0], [largo * 0.25, 0.9], [largo * 0.6, 1], [largo, 0]]);
		let giro = 0;
		const canta = vacio(largo).map((_, i) => {
			const t = i / RITMO;
			giro += (2 * Math.PI * nota * tono(t)) / RITMO;
			const buche = 1 - ronca * (0.5 + 0.5 * Math.sin(2 * Math.PI * 23 * t));
			return forma(t) * buche * (Math.sin(giro) + 0.24 * Math.sin(2 * giro) + 0.07 * Math.sin(3 * giro));
		});
		const soplo = conForma(entreFrecuencias(ruido(azar, largo), nota * 0.8, nota * 2.2), forma);
		donde.poner(canta.map((m, i) => m + soplo[i] * 0.16), cuando + desde, volumen, lado);
	}
}

/** Una que cambia de viga: las dos primeras palmadas, que dan una con otra, y luego el aire, cada vez más despacio y más lejos. */
function aleteo(azar, donde, cuando, { palmadas, volumen, de, a }) {
	const pluma = varias(6, () => conForma(entreFrecuencias(ruido(azar, 0.1), 200, 1500), porPuntos([[0, 0], [0.02, 1], [0.055, 0.35], [0.1, 0]])));
	for (let i = 0, t = cuando; i < palmadas; i++, t += azar.cerca(0.098 + 0.004 * i, 0.06)) {
		const camino = i / (palmadas - 1);
		const [lado, suena] = [de + (a - de) * camino, volumen * (1 - 0.75 * camino) * azar.entre(0.8, 1)];
		donde.poner(pluma[i % 6], t, suena, lado);
		if (i < 2) donde.poner(golpear(azar, [[310, 1, 0.02], [720, 0.7, 0.013], [1480, 0.25, 0.007]], { blando: 1, varia: 0.08 }), t, suena * 0.7, lado);
	}
}

/**
 * Una campana grande, en otra torre: un golpe solo, que es un cuarto y no dice qué hora es. Está en re, con su tercera menor, fa,
 * y su quinta, la: las notas del acorde de casa, porque la música suena encima. Desde tan lejos el golpe no llega, solo lo de después.
 */
function campanada(azar, donde, cuando, volumen, lado) {
	const re = hercios('re3');
	const bronce = [[re / 2, 0.3, 7], [re, 0.8, 5.5], [re * 1.189, 0.5, 4.2], [re * 1.5, 0.22, 3], [re * 2, 1, 3.6], [re * 3, 0.36, 1.9], [re * 4, 0.16, 1.2]];
	const toca = golpear(azar, latiendo(bronce, 0.0018), { blando: 4, varia: 0.0008 });
	donde.poner(conForma(toca, (t) => Math.min(1, t / 0.05)), cuando, volumen, lado);
}

/**
 * Una gota gorda en el cubo de una gotera. Lo que se oye es el agua, que ya cubre el fondo; el cinc contesta detrás, bajo y corto, y
 * enseguida cae la salpicadura, que es otra gota más pequeña.
 */
function enElCubo(azar, nota) {
	const suena = new Lienzo(0.75);
	suena.poner(enAgua(azar, nota, azar.entre(0.08, 0.11)), 0, 0.75);
	suena.poner(golpear(azar, [[286, 0.7, 0.3], [447, 1, 0.34], [742, 0.45, 0.2], [1130, 0.16, 0.1]], { blando: 1.3, varia: 0.012 }), 0.004, 0.3);
	suena.poner(enAgua(azar, nota * azar.entre(1.3, 1.5), 0.05), azar.entre(0.13, 0.19), azar.entre(0.1, 0.24));
	return suena.datos;
}

/**
 * Una tiza que raya el cemento: cada trazo empieza al apoyarla, roza a tirones muy seguidos y acaba en cuanto se levanta. Es sorda,
 * porque la tiza es blanda y el suelo, basto: nada del chirrido de una pizarra. `trazos` dice lo que dura cada uno.
 */
function rayar(azar, donde, cuando, trazos, volumen, lado) {
	for (const dura of trazos) {
		donde.poner(golpear(azar, [[340, 1, 0.012], [820, 0.6, 0.008], [1650, 0.25, 0.004]], { blando: 0.9, roce: 0.12, tono: 1500, varia: 0.08 }), cuando, volumen * 0.8, lado);
		const granos = tirones(azar, dura, (t) => 210 + 130 * Math.sin((Math.PI * t) / dura), 0.55);
		const raya = resonar(granos, [[690, 0.5, 0.007], [1240, 1, 0.005], [2050, 0.55, 0.003]]);
		const polvo = entreFrecuencias(ruido(azar, dura), 900, 2600);
		const forma = porPuntos([[0, 0.3], [dura * 0.3, 1], [dura * 0.85, 0.8], [dura, 0]]);
		donde.poner(raya.map((m, i) => (m * 0.16 + polvo[i] * 0.3) * forma(i / RITMO)), cuando + 0.012, volumen, lado);
		cuando += dura + azar.entre(0.24, 0.42);
	}
}

/**
 * Un escape de vapor. La válvula se levanta, sopla y vuelve a su asiento. No asusta porque no empieza de golpe: tarda dos décimas en
 * coger fuerza, baja de tono según pierde presión y se va apagando sola.
 */
function vapor(azar, donde, cuando, { sopla, volumen, lado }) {
	const valvula = (cuanto) => golpear(azar, [[338, 1, 0.04], [702, 0.7, 0.03], [1390, 0.3, 0.018]], { blando: 1.4, varia: 0.05 }).map((m) => m * cuanto);
	donde.poner(valvula(0.5), cuando, volumen, lado);
	const aire = barrer(ruido(azar, sopla), (t) => 640 + 1150 * Math.exp((-2.2 * t) / sopla), 0.8);
	donde.poner(conForma(aire, porPuntos([[0, 0], [0.22, 1], [sopla * 0.4, 0.62], [sopla * 0.75, 0.2], [sopla, 0]])), cuando + 0.03, volumen, lado);
	donde.poner(valvula(0.8), cuando + sopla * 0.93, volumen, lado);
}

/** Unas latas vacías que se alcanzan en la cinta y se dan unas con otras: cada una, su nota, corta y hueca, y la fila se aprieta. */
function latas(azar, donde, cuando, cuantas, { volumen, de, a }) {
	for (let i = 0, t = cuando; i < cuantas; i++, t += azar.entre(0.13, 0.34)) {
		const nota = azar.entre(470, 690);
		const chapa = golpear(azar, [[nota * 0.58, 0.55, 0.05], [nota, 1, 0.11], [nota * 1.62, 0.6, 0.07], [nota * 2.7, 0.3, 0.035]], { blando: 0.8, roce: 0.08, tono: 1900, varia: 0.02 });
		const suena = volumen * azar.entre(0.5, 1) * (1 - 0.4 * (i / cuantas));
		donde.poner(chapa, t, suena, de + ((a - de) * i) / Math.max(1, cuantas - 1));
		if (azar.uno() < 0.5) donde.poner(chapa, t + azar.entre(0.045, 0.07), suena * 0.35, de);
	}
}

/**
 * El gran mecanismo del Banco, detrás de un metro de acero: no se oye, se nota. Caen quince pestillos a la vez, que es un solo
 * peso, y al momento se asientan, más abajo y más flojo. La puerta entera se queda sonando un poco.
 */
function latido(azar, donde, cuando, volumen) {
	const peso = (base, blando) => golpear(azar, [[62, 0.6, 0.6], [93, 0.8, 0.5], [139, 1, 0.4], [208, 0.75, 0.28], [317, 0.42, 0.17], [476, 0.16, 0.09], [790, 0.06, 0.05]].map(([f, v, c]) => [f * base, v, c]), { blando, varia: 0.006 });
	donde.poner(peso(1, 2.4), cuando, volumen);
	donde.poner(peso(0.86, 3.2), cuando + 0.5, volumen * 0.6);
	// Los que llegan un suspiro tarde.
	for (const luego of [0.05, 0.085, 0.55]) {
		donde.poner(golpear(azar, [[226, 1, 0.12], [371, 0.8, 0.09], [742, 0.35, 0.05], [1310, 0.12, 0.03]], { blando: 1, varia: 0.05 }), cuando + azar.cerca(luego, 0.1), volumen * 0.4);
	}
}

// --- Los sitios ---------------------------------------------------------------------------------------------------

/**
 * Lo pone lejos, o detrás de algo: `hasta` son los hercios que atraviesan, y `cola`, `brillo` y `cuanto`, el eco del sitio. Es
 * el mismo de su ambiente, junto en un canal: si no, sonaría pegado encima.
 */
function lejos(seco, { hasta, cola, brillo, cuanto }) {
	const largo = new Float64Array(seco.length + Math.round(cola * RITMO));
	largo.set(filtrar(filtrar(seco, 'graves', hasta), 'graves', hasta * 1.4));
	const [izquierda, derecha] = eco(largo, { cola, brillo });
	return largo.map((m, i) => m + ((izquierda[i] + derecha[i]) / 2) * cuanto);
}

/** Lo que no se oye, fuera: lo que queda por detrás, 45 decibelios por debajo del pico, y con eso se acaba sin corte. */
function recortar(sonido) {
	const umbral = pico(sonido) * db(-45);
	let final = sonido.length - 1;
	while (final > 0 && Math.abs(sonido[final]) < umbral) final--;
	return cerrar(sonido.slice(0, final + 1), Math.min(0.6, final / RITMO / 3));
}

/** Uno terminado, a su volumen: `nivel` son los LUFS que da él solo, por el altavoz que le toque. */
export function grabarSuelto(azar, { nivel, sitio, hacer }, cual) {
	const sonido = recortar(filtrar(lejos(hacer(azar, cual), sitio), 'agudos', 45));
	const volumen = db(nivel - sonoridad([sonido]));
	const tope = db(TOPE);
	return sonido.map((m) => {
		const a = Math.abs(m * volumen);
		return Math.sign(m) * (a <= tope / 2 ? a : (tope / 2) * (1 + Math.tanh((2 * a) / tope - 1)));
	});
}

/** Pone lo que haga `hacer` en un lienzo de esos segundos. */
const en = (segundos, hacer) => {
	const l = new Lienzo(segundos);
	hacer(l);
	return l.datos;
};
/** Lo que se hace con izquierda y derecha, oído desde un lado: así lo que da vueltas se sigue acercando y alejando. */
const desdeUnLado = (segundos, hacer) => {
	const s = new Sitio(segundos);
	hacer(s);
	return s.canales[0];
};

/**
 * Los de cada sitio. `cuantas` son las grabaciones distintas; `nivel`, los LUFS (el bucle está a -24, y encima va la música);
 * `veces`, las que sale por cada vez que salen los demás (1 si no se dice), y con `afinado` no se le cambia el tono.
 */
export const SUELTOS = {
	plano: {
		nombre: 'comun_ambiente-plano-sueltos',
		subtitulo: 'un tranvía, a lo lejos',
		opus: '20k',
		sonidos: {
			// Pasa por la avenida, al otro lado del cristal. La segunda vez, solo se oye la campana.
			tranvia: {
				cuantas: 2, nivel: -28, sitio: { hasta: 620, cola: 1.6, brillo: 900, cuanto: 0.6 },
				hacer: (azar, cual) => en(6, (l) => {
					if (cual === 0) enLaCurva(azar, l, 0, 5);
					const gong = latiendo([[534, 0.8, 1.6], [823, 0.8, 1.2], [1258, 0.5, 0.8], [1810, 0.2, 0.5]], 0.0031);
					for (const [cuando, cuanto] of cual === 0 ? [[1.7, 0.5], [2.1, 0.4]] : [[0, 1], [0.41, 0.8]]) l.poner(golpear(azar, gong, { blando: 0.9, varia: 0.004 }), cuando, cuanto);
				})
			},
			farola: { cuantas: 2, nivel: -30, sitio: { hasta: 1300, cola: 0.7, brillo: 1200, cuanto: 0.4 }, hacer: (azar, cual) => farola(azar, cual === 0 ? 2.6 : 1.7) }
		}
	},
	p00: {
		nombre: 'p00_sueltos',
		subtitulo: 'el silbato de un tren y vapor, a lo lejos',
		sonidos: {
			silbato: {
				cuantas: 2, nivel: -28, afinado: true, sitio: { hasta: 900, cola: 3.2, brillo: 1100, cuanto: 0.9 },
				hacer: (azar, cual) => en(3, (l) => {
					for (const [cuando, dura] of cual === 0 ? [[0, 1.7]] : [[0, 0.5], [0.75, 1.2]]) silbato(azar, l, cuando, dura);
				})
			},
			vapor: { cuantas: 2, nivel: -28, sitio: { hasta: 1900, cola: 1.7, brillo: 1700, cuanto: 0.6 }, hacer: (azar, cual) => en(3, (l) => purga(azar, l, 0, cual === 0 ? 2.7 : 1.9)) }
		}
	},
	p01: {
		nombre: 'p01_sueltos',
		subtitulo: 'una radio y un perro, a lo lejos',
		sonidos: {
			radio: {
				cuantas: 2, nivel: -29, afinado: true, sitio: { hasta: 1100, cola: 1, brillo: 1300, cuanto: 0.7 },
				hacer: (azar, cual) => radioVieja(azar, cual === 0
					? { segundos: 5.2, canta: [[0.3, 'la4', 0.9], [1.2, 'sol4', 0.4], [1.65, 'fa4', 0.4], [2.1, 're4', 1.5], [3.9, 'fa4', 0.4], [4.35, 'la4', 0.9]], acordes: [[0.3, 're3+fa3+la3', 0.5], [1.2, 're3+fa3+la3', 0.4], [2.1, 're3+fa3+la3', 0.5], [3, 're3+fa3+la3', 0.4], [3.9, 'do3+fa3+la3', 0.5]] }
					: { segundos: 4.6, canta: [[0.3, 're5', 0.6], [0.95, 'do5', 0.35], [1.4, 'la4', 1.3], [2.9, 'sol4', 0.35], [3.35, 'la4', 1.1]], acordes: [[0.3, 'sol3+re4', 0.5], [1.4, 're3+la3', 0.5], [2.4, 're3+la3', 0.4], [3.35, 're3+fa3+la3', 0.6]] })
			},
			perro: {
				cuantas: 2, nivel: -28, sitio: { hasta: 1300, cola: 1.3, brillo: 1300, cuanto: 0.7 },
				hacer: (azar, cual) => en(2.2, (l) => {
					for (const [cuando, volumen] of cual === 0 ? [[0, 0.9], [0.36, 1], [1.15, 0.8]] : [[0, 1], [0.46, 0.75]]) ladrido(azar, l, cuando, { nota: cual === 0 ? 265 : 285, volumen });
				})
			}
		}
	},
	p02: {
		nombre: 'p02_sueltos',
		subtitulo: 'una báscula que se asienta',
		sonidos: {
			// Solo hay básculas, y por eso son tres: el plato que tiembla, una pesa que alguien deja y una báscula más grande.
			bascula: {
				cuantas: 3, nivel: -26, sitio: { hasta: 2000, cola: 1.4, brillo: 1900, cuanto: 0.6 },
				hacer: (azar, cual) => en(3.4, (l) => {
					if (cual === 0) return plato(azar, l, 0, 1, 410);
					if (cual === 2) return plato(azar, l, 0, 1, 305);
					for (const [cuando, nota] of [[0, 520], [0.62, 640]]) {
						l.poner(golpear(azar, modosDe(nota, [1, 1.72, 2.9, 4.3], 1, 0.14, { baja: 0.9 }), { blando: 0.7, roce: 0.12, tono: 1700, varia: 0.02 }), cuando, 0.9);
						l.poner(golpear(azar, [[118, 1, 0.09], [226, 0.7, 0.06]], { blando: 2, varia: 0.04 }), cuando, 1);
					}
					plato(azar, l, 0.66, 0.45, 455);
				})
			}
		}
	},
	p03: {
		nombre: 'p03_sueltos',
		subtitulo: 'una lima y una máquina de coser',
		sonidos: {
			// El taller de al lado y el de más allá, detrás de la pared: solo pasan los graves y un poco de roce.
			lima: { cuantas: 2, nivel: -29, sitio: { hasta: 1500, cola: 0.9, brillo: 1200, cuanto: 0.5 }, hacer: (azar, cual) => en(4.5, (l) => limar(azar, l, 0, cual === 0 ? 5 : 3)) },
			coser: { cuantas: 2, nivel: -29, sitio: { hasta: 800, cola: 0.9, brillo: 1200, cuanto: 0.5 }, hacer: (azar, cual) => en(3.8, (l) => coser(azar, l, 0, cual === 0 ? 3.3 : 2.1)) }
		}
	},
	p04: {
		nombre: 'p04_sueltos',
		subtitulo: 'un tranvía en la curva y su campana, a lo lejos',
		sonidos: {
			// Fuera, detrás de los portones: solo pasan los graves y un poco del gemido.
			curva: { cuantas: 2, nivel: -27, sitio: { hasta: 1100, cola: 2.4, brillo: 1300, cuanto: 0.6 }, hacer: (azar, cual) => en(7, (l) => enLaCurva(azar, l, 0, cual === 0 ? 6.2 : 4.8)) },
			campana: {
				cuantas: 2, nivel: -29, sitio: { hasta: 1300, cola: 2.4, brillo: 1300, cuanto: 0.6 },
				hacer: (azar, cual) => en(3, (l) => {
					const gong = latiendo([[534, 0.8, 1.6], [823, 0.8, 1.2], [1258, 0.5, 0.8], [1810, 0.2, 0.5]], 0.0031);
					for (const [cuando, volumen] of cual === 0 ? [[0, 1], [0.41, 0.8]] : [[0, 1], [0.38, 0.75], [0.8, 0.85]]) l.poner(golpear(azar, gong, { blando: 0.9, varia: 0.004 }), cuando, volumen);
				})
			}
		}
	},
	p05: {
		nombre: 'p05_sueltos',
		subtitulo: 'gaviotas y una sirena de niebla, a lo lejos',
		sonidos: {
			// La niebla se come los agudos y deja mucha cola.
			gaviotas: { cuantas: 3, veces: 2, nivel: -29, sitio: { hasta: 1900, cola: 2.2, brillo: 1500, cuanto: 0.6 }, hacer: (azar, cual) => en(3.6, (l) => gaviota(azar, l, 0, [4, 2, 5][cual], [940, 860, 1010][cual])) },
			sirena: { cuantas: 1, nivel: -28, afinado: true, sitio: { hasta: 420, cola: 3.6, brillo: 1100, cuanto: 0.4 }, hacer: () => en(3.2, (l) => l.poner(sirena(3.1, 110))) },
			cadena: { cuantas: 2, nivel: -29, sitio: { hasta: 1700, cola: 3, brillo: 1100, cuanto: 0.4 }, hacer: (azar, cual) => en(4.6, (l) => cadena(azar, l, 0, cual === 0 ? 14 : 9)) }
		}
	},
	p06: {
		nombre: 'p06_sueltos',
		subtitulo: 'pasos y páginas',
		sonidos: {
			pasos: { cuantas: 2, nivel: -29, sitio: { hasta: 1700, cola: 2.6, brillo: 1500, cuanto: 0.9 }, hacer: (azar, cual) => en(6.4, (l) => cruzar(azar, l, cual === 0 ? 9 : 7, cual === 0 ? 0.61 : 0.7)) },
			// A unas mesas de aquí: el papel de cerca es todo siseo, y despertaría a cualquiera.
			hojas: {
				cuantas: 3, veces: 2, nivel: -30, sitio: { hasta: 2100, cola: 1.9, brillo: 1700, cuanto: 0.4 },
				hacer: (azar, cual) => en(2.8, (l) => {
					hoja(azar, l, 0, 1);
					if (cual === 2) hoja(azar, l, 1.3, 0.7);
				})
			}
		}
	},
	p07: {
		nombre: 'p07_sueltos',
		subtitulo: 'un teléfono y una radio, a lo lejos',
		sonidos: {
			// En otro despacho. A veces lo cogen al segundo timbrazo, y a veces se cansan de llamar.
			telefono: { cuantas: 2, nivel: -29, sitio: { hasta: 1150, cola: 1.4, brillo: 1200, cuanto: 0.6 }, hacer: (azar, cual) => en(5, (l) => telefono(azar, l, 0, cual === 0)) },
			// La radio sale por un altavoz pequeño, que no da graves y satura un poco.
			radio: { cuantas: 2, nivel: -29, sitio: { hasta: 1500, cola: 1.4, brillo: 1200, cuanto: 0.6 }, hacer: (azar, cual) => saturar(entreFrecuencias(en(4.6, (l) => aviso(azar, l, 0.02, cual === 0 ? 13 : 7)), 420, 1900), 2.5) }
		}
	},
	p08: {
		nombre: 'p08_sueltos',
		subtitulo: 'la ruleta gira y se para; fichas y vasos',
		sonidos: {
			// La mesa, a unos pasos: el paño, la alfombra y las cortinas se comen lo que chasquea.
			ruleta: { cuantas: 2, nivel: -27, sitio: { hasta: 2400, cola: 1, brillo: 1500, cuanto: 0.5 }, hacer: (azar, cual) => desdeUnLado(11, (s) => tirada(azar, s, 0.02, { gira: cual === 0 ? 6.8 : 5.2, volumen: 1, lado: 0.5 })) },
			fichas: { cuantas: 3, nivel: -28, sitio: { hasta: 2400, cola: 1, brillo: 1500, cuanto: 0.5 }, hacer: (azar, cual) => en(2, (l) => fichas(azar, l, 0.01, [5, 11, 7][cual], { cada: [0.13, 0.055, 0.1][cual], volumen: 1 })) },
			vaso: { cuantas: 2, nivel: -29, sitio: { hasta: 2600, cola: 1, brillo: 1500, cuanto: 0.5 }, hacer: (azar, cual) => en(1, (l) => (cual === 0 ? vaso(azar, l, 0.01, 1) : (vaso(azar, l, 0.01, 0.8), vaso(azar, l, 0.37, 1)))) }
		}
	},
	p09: {
		nombre: 'p09_sueltos',
		subtitulo: 'sellos de goma y una ventanilla',
		sonidos: {
			sellos: { cuantas: 2, nivel: -27, sitio: { hasta: 2500, cola: 3.1, brillo: 1800, cuanto: 0.7 }, hacer: (azar, cual) => en(3.4, (l) => (cual === 0 ? triplicado(azar, l, 0, 1) : sello(azar, l, 0, 1))) },
			ventanilla: { cuantas: 2, nivel: -27, sitio: { hasta: 2500, cola: 3.1, brillo: 1800, cuanto: 0.7 }, hacer: (azar) => en(1.6, (l) => ventanilla(azar, l, 0, 1)) }
		}
	},
	p10: {
		nombre: 'p10_sueltos',
		subtitulo: 'el ascensor de reja sube y se para; un timbre',
		sonidos: {
			// Al fondo del vestíbulo, y lo que baja por el hueco, que llega sin casi nada.
			ascensor: {
				cuantas: 2, nivel: -27, sitio: { hasta: 1500, cola: 0.95, brillo: 1500, cuanto: 0.6 },
				hacer(azar, cual) {
					const [fondo, hueco] = [new Lienzo(13), new Lienzo(13)];
					ascensor(azar, fondo, hueco, 0, { sube: cual === 0 ? 6.6 : 4.4, volumen: 1 });
					fondo.poner(filtrar(filtrar(hueco.datos, 'graves', 620), 'graves', 1000));
					return fondo.datos;
				}
			},
			timbre: { cuantas: 2, nivel: -30, afinado: true, sitio: { hasta: 1500, cola: 0.95, brillo: 1500, cuanto: 0.6 }, hacer: (azar) => en(1.4, (l) => timbre(azar, l, 0, 1)) }
		}
	},
	p11: {
		nombre: 'p11_sueltos',
		subtitulo: 'un telégrafo y los tubos neumáticos',
		sonidos: {
			// Por los auriculares que alguien ha dejado en la mesa. Y quien contesta, a muchos kilómetros: «R, R», recibido.
			telegrafo: {
				cuantas: 2, nivel: -32, afinado: true, sitio: { hasta: 1100, cola: 1.1, brillo: 1200, cuanto: 0.35 },
				hacer: (azar, cual) => entreFrecuencias(en(9, (l) => {
					if (cual === 0) return transmitir(azar, l, 0.02, 'HERRUMBRE', { punto: 0.086, nota: 'la4', volumen: 1 });
					const acaba = transmitir(azar, l, 0.02, 'R', { punto: 0.1, nota: 'la4', volumen: 0.8 });
					transmitir(azar, l, acaba + 0.6, 'R', { punto: 0.1, nota: 'la4', volumen: 0.8 });
				}), 260, 1300)
			},
			tubo: { cuantas: 2, nivel: -28, sitio: { hasta: 2100, cola: 1.25, brillo: 1500, cuanto: 0.5 }, hacer: (azar, cual) => en(4.2, (l) => porElTubo(azar, l, 0, { viaja: cual === 0 ? 2.9 : 2.2, volumen: 1, llega: cual === 0 })) }
		}
	},
	p12: {
		nombre: 'p12_sueltos',
		subtitulo: 'un yunque, a lo lejos',
		sonidos: {
			// Está al otro lado del patio.
			yunque: { cuantas: 3, nivel: -28, afinado: true, sitio: { hasta: 1800, cola: 1.05, brillo: 1500, cuanto: 0.6 }, hacer: (azar, cual) => en(4.4, (l) => martillazos(azar, l, 0, [[0.9, 1, 0.8], [0.9, 0.75], [1]][cual], { volumen: 1 })) }
		}
	},
	p13: {
		nombre: 'p13_sueltos',
		subtitulo: 'palomas en las vigas y una campana, a lo lejos',
		sonidos: {
			palomas: {
				cuantas: 4, veces: 3, nivel: -30, sitio: { hasta: 1300, cola: 2.4, brillo: 1500, cuanto: 0.7 },
				hacer: (azar, cual) => en(3.6, (l) => {
					if (cual === 3) return aleteo(azar, l, 0, { palmadas: 13, volumen: 1, de: 0, a: 1 });
					arrullo(azar, l, 0, { nota: [415, 372, 366][cual], volumen: 1 });
					if (cual === 0) arrullo(azar, l, 1.8, { nota: 409, volumen: 0.85 });
				})
			},
			// La otra campana, al otro lado del cristal y de media ciudad.
			campanada: { cuantas: 1, nivel: -30, afinado: true, sitio: { hasta: 520, cola: 4, brillo: 1000, cuanto: 0.7 }, hacer: (azar) => en(6, (l) => campanada(azar, l, 0, 1)) }
		}
	},
	p14: {
		nombre: 'p14_sueltos',
		subtitulo: 'goteras en un cubo y una tiza en el suelo',
		sonidos: {
			// El cubo: siempre la misma agua, pero cada gota es de su padre y de su madre. Y, muy de tarde en tarde, una chapa.
			gotera: {
				cuantas: 4, veces: 2, nivel: -26, sitio: { hasta: 4200, cola: 2.9, brillo: 1500, cuanto: 0.8 },
				hacer: (azar, cual) => en(3.4, (l) => {
					if (cual === 3) return l.poner(enChapa(azar, azar.cerca(740, 0.03), 0.12));
					for (const cuando of [[0], [0, 1.35], [0, 0.95, 2.4]][cual]) l.poner(enElCubo(azar, azar.cerca(590, 0.1)), cuando, azar.entre(0.7, 1));
				})
			},
			// Alguien marca algo en el suelo: una equis, una flecha y un tachón.
			tiza: { cuantas: 3, nivel: -30, sitio: { hasta: 2300, cola: 2.9, brillo: 1500, cuanto: 0.7 }, hacer: (azar, cual) => en(2.8, (l) => rayar(azar, l, 0, [[0.42, 0.38], [0.95, 0.26, 0.24], [0.36]][cual], 1)) }
		}
	},
	p15: {
		nombre: 'p15_sueltos',
		subtitulo: 'un escape de vapor y latas que chocan',
		sonidos: {
			vapor: { cuantas: 3, nivel: -27, sitio: { hasta: 1700, cola: 1.6, brillo: 1600, cuanto: 0.6 }, hacer: (azar, cual) => en(3, (l) => vapor(azar, l, 0, { sopla: [2.1, 1.5, 2.5][cual], volumen: 1 })) },
			latas: { cuantas: 3, nivel: -28, sitio: { hasta: 1700, cola: 1.6, brillo: 1600, cuanto: 0.6 }, hacer: (azar, cual) => en(2.4, (l) => latas(azar, l, 0, [3, 2, 5][cual], { volumen: 1, de: 0, a: 1 })) }
		}
	},
	banco: {
		nombre: 'banco_sueltos',
		subtitulo: 'el latido de un gran mecanismo',
		sonidos: {
			// Una vez, dos seguidas o, a veces, solo el peso que cae. Entre una y otra pasan cuatro segundos, como dos compases de la música.
			latido: {
				cuantas: 3, nivel: -28, afinado: true, sitio: { hasta: 1100, cola: 3.2, brillo: 1100, cuanto: 0.7 },
				hacer: (azar, cual) => en(6, (l) => {
					latido(azar, l, 0, 1);
					if (cual === 1) latido(azar, l, 4, 0.85);
				})
			}
		}
	}
};

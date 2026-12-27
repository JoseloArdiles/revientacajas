// Los instrumentos de la música (plan 5.13.4), calculados igual que lo demás. Cada función toca una nota y devuelve su
// sonido: recibe el azar, los hercios, los segundos que se mantiene y la fuerza, de 0 a 1.
//
// Todos son oscuros a propósito. Esta música acompaña a quien lee código: lo que cansa de un bucle son los ataques
// secos y lo que pasa de 3000 hercios, así que aquí el piano lleva fieltro y la trompeta, sordina.
import {
	barrer,
	conForma,
	entreFrecuencias,
	filtrar,
	golpear,
	golpeSeco,
	porPuntos,
	resonar,
	RITMO,
	ruido,
	tirones,
	vacio
} from './sintesis.mjs';

const SEMITONOS = { do: 0, re: 2, mi: 4, fa: 5, sol: 7, la: 9, si: 11 };

/** Los hercios de una nota por su nombre: `la4` son 440, y `sib3` y `la#3` son la misma. */
export function hercios(nombre) {
	const partes = /^(do|re|mi|fa|sol|la|si)([#b]?)(\d)$/.exec(nombre);
	if (!partes) throw new Error(`«${nombre}» no es una nota`);
	const [, nota, alterada, octava] = partes;
	const semitono = SEMITONOS[nota] + { '': 0, '#': 1, b: -1 }[alterada] + 12 * octava;
	return 440 * 2 ** ((semitono - (SEMITONOS.la + 12 * 4)) / 12);
}

/** Se mantiene `dura` segundos y luego se apaga en `cierra`, sin cortarse. */
const soltar = (dura, cierra) => (t) => (t < dura ? 1 : Math.exp((-6.9 * (t - dura)) / cierra));

/** Cada cuántas muestras se vuelve a mirar cómo van el tono y los volúmenes: 1,3 ms, y entre medias, en línea recta. */
const CADA = 64;

/** Suma los armónicos de una nota que no está quieta. `tono(t)` la sube o la baja y `volumen(n, t)` lleva cada uno. */
function soplar(segundos, nota, cuantos, tono, volumen) {
	const salida = vacio(segundos);
	const armonicos = Math.min(cuantos, Math.floor(6000 / nota));
	const en = (t) => Float64Array.from({ length: armonicos + 1 }, (_, n) => (n === 0 ? 0 : volumen(n, t)));
	let giro = 0;
	let ahora = en(0);
	for (let desde = 0; desde < salida.length; desde += CADA) {
		const luego = en((desde + CADA) / RITMO);
		const paso = (2 * Math.PI * nota * tono(desde / RITMO)) / RITMO;
		for (let i = 0; i < CADA && desde + i < salida.length; i++) {
			giro += paso;
			// Cada armónico sale de los dos anteriores, sin otro seno: sen(nx) = 2·cos(x)·sen((n-1)x) - sen((n-2)x).
			const doble = 2 * Math.cos(giro);
			let previo = 0;
			let seno = Math.sin(giro);
			let suma = 0;
			for (let n = 1; n <= armonicos; n++) {
				suma += seno * (ahora[n] + ((luego[n] - ahora[n]) * i) / CADA);
				const siguiente = doble * seno - previo;
				previo = seno;
				seno = siguiente;
			}
			salida[desde + i] = suma;
		}
		ahora = luego;
	}
	return salida;
}

/**
 * Un piano de pared con la tira de fieltro puesta entre los macillos y las cuerdas. El fieltro se come los agudos, y se
 * oye el golpe sordo del macillo. Cada nota son dos cuerdas que no van del todo a la vez: una se apaga pronto y la otra
 * se queda cantando.
 */
export function piano(azar, nota, dura, fuerza) {
	const cierra = 0.3;
	const rigida = 2.2e-4 * (1 + (nota / 330) ** 1.6);
	const tapado = 420 + 700 * fuerza;
	const modos = [];
	for (let n = 1; n <= 18; n++) {
		const f = n * nota * Math.sqrt(1 + rigida * n * n);
		if (f > 5000) break;
		// El macillo da a un octavo de la cuerda: el armónico que tiene ahí un punto quieto casi no suena.
		const reparto = (0.12 + Math.abs(Math.sin((Math.PI * n) / 8.2))) * n ** -0.4;
		// Unos empiezan hacia arriba y otros hacia abajo: todos a una harían un pico enorme al dar la nota.
		const volumen = reparto * Math.exp(-(f - nota) / tapado) * (Math.cos(2.4 * n * n) < 0 ? -1 : 1);
		const cola = 9 * (110 / f) ** 0.55;
		modos.push([f, volumen * 0.72, cola * 0.38], [f * 1.00035, volumen * 0.28, cola]);
	}
	const cuerdas = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(cuerdas, (t) => Math.min(1, t / 0.006) ** 2 * forma(t) * fuerza * (nota / 262) ** -0.12);
	const madera = [[93, 1, 0.09], [168, 0.7, 0.07], [259, 0.5, 0.05], [412, 0.22, 0.03]];
	const golpe = golpear(azar, madera, { blando: 3, varia: 0.06 });
	golpe.forEach((m, i) => i < salida.length && (salida[i] += m * 0.07 * fuerza));
	return salida;
}

/**
 * Lo que refuerza la caja de un contrabajo: su aire y su tapa. Lo más grave casi no sale de ella: el oído lo pone, a
 * partir de los armónicos, y por eso la nota se reconoce hasta en el altavoz de un portátil.
 */
const cajaDeContrabajo = (f) =>
	0.3 +
	0.4 * Math.exp(-(((f - 104) / 48) ** 2)) +
	0.9 * Math.exp(-(((f - 225) / 95) ** 2)) +
	0.85 * Math.exp(-(((f - 440) / 170) ** 2)) +
	0.45 * Math.exp(-(((f - 800) / 260) ** 2));

/** Un contrabajo pulsado con la yema. Al tirar de la cuerda la nota sale un poco alta y se asienta enseguida. */
export function contrabajo(azar, nota, dura, fuerza) {
	const cierra = 0.09;
	const segundos = dura + cierra;
	const forma = soltar(dura, cierra);
	const pesos = Array.from({ length: 15 }, (_, n) =>
		n && (Math.abs(Math.sin(Math.PI * n * 0.21)) + 0.08) * n ** -0.45 * Math.exp((-n * nota) / (480 + 480 * fuerza)) * cajaDeContrabajo(n * nota)
	);
	const salida = soplar(
		segundos,
		nota,
		14,
		(t) => 1 + 0.007 * Math.exp(-t / 0.045),
		(n, t) => pesos[n] * Math.exp((-6.9 * t * (1 + 0.3 * (n - 1))) / 3.1)
	);
	const yema = conForma(entreFrecuencias(ruido(azar, 0.05), 160, 900), golpeSeco(0.004, 0.045));
	yema.forEach((m, i) => i < salida.length && (salida[i] += m * 0.05));
	return conForma(salida, (t) => Math.min(1, t / 0.009) * forma(t) * fuerza);
}

/**
 * Un saxo tenor de los de orquesta, a media voz. El tubo se abre desde la boquilla, como un cono: suenan todos los armónicos, y
 * no solo los impares del clarinete. Entra un poco por debajo de la nota y sube, y si es larga vibra más que nadie.
 */
export function saxo(azar, nota, dura, fuerza) {
	const cierra = 0.09;
	const larga = Math.max(0.13, dura);
	const forma = porPuntos([[0, 0], [0.04, 0.8], [0.13, 1], [Math.max(0.14, larga * 0.75), 0.84], [larga + cierra, 0]]);
	const campana = (f) => (0.32 + Math.exp(-(((f - 540) / 300) ** 2)) + 0.3 * Math.exp(-(((f - 1250) / 380) ** 2))) * Math.exp(-f / (850 + 650 * fuerza));
	const pesos = Array.from({ length: 17 }, (_, n) => n && n ** -0.4 * campana(n * nota));
	const fase = azar.entre(0, 6);
	const vibra = (t) => Math.min(1, Math.max(0, t - 0.28) / 0.45) * Math.sin(2 * Math.PI * 5 * t + fase);
	const salida = soplar(larga + cierra, nota * azar.cerca(1, 0.0015), 16, (t) => 1 - 0.016 * Math.exp(-t / 0.035) + 0.0042 * vibra(t), (n, t) =>
		pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.12) * (1 + 0.06 * vibra(t)));
	const aire = entreFrecuencias(ruido(azar, larga + cierra), 600, 2300);
	return salida.map((m, i) => fuerza * (m + aire[i] * 0.02 * forma(i / RITMO)));
}

/** Un barrido de escobilla por el parche, que llega y se va. No tiene nota. */
export function barrido(azar, _, dura, fuerza) {
	const sube = porPuntos([[0, 0], [dura * 0.42, 1], [dura * 1.05, 0]]);
	return conForma(entreFrecuencias(ruido(azar, dura * 1.05), 650, 3400), (t) => sube(t) * fuerza * 0.5);
}

/** Un toque de escobilla: los alambres y, debajo, un poco de caja. */
export function toque(azar, _, __, fuerza) {
	const alambres = conForma(entreFrecuencias(ruido(azar, 0.2), 750, 3600), golpeSeco(0.006, 0.17));
	const parche = golpear(azar, [[182, 1, 0.11], [306, 0.5, 0.07], [451, 0.3, 0.05]], { blando: 2.5 });
	return alambres.map((m, i) => fuerza * (m + (parche[i] ?? 0) * 0.35));
}

/**
 * Una trompeta con sordina de copa: el metal se oye lejos y sin filo. Los armónicos llegan tarde y se van pronto, y si
 * la nota es larga acaba por vibrar.
 */
export function trompeta(azar, nota, dura, fuerza) {
	const cierra = 0.16;
	const forma = porPuntos([[0, 0], [0.055, 0.9], [0.2, 1], [Math.max(0.21, dura * 0.8), 0.82], [Math.max(0.22, dura) + cierra, 0]]);
	const copa = (f) => (0.3 + Math.exp(-(((f - 820) / 520) ** 2))) * Math.exp(-f / 1900);
	const pesos = Array.from({ length: 13 }, (_, n) => n && n ** -0.55 * copa(n * nota));
	const vibra = azar.entre(0, 6);
	const salida = soplar(
		Math.max(0.22, dura) + cierra,
		nota,
		12,
		(t) => 1 - 0.012 * Math.exp(-t / 0.03) + 0.0032 * Math.min(1, Math.max(0, t - 0.35) / 0.5) * Math.sin(2 * Math.PI * 4.8 * t + vibra),
		(n, t) => pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.14)
	);
	const aire = entreFrecuencias(ruido(azar, salida.length / RITMO), 700, 2600);
	return salida.map((m, i) => fuerza * (m + aire[i] * 0.012 * forma(i / RITMO)));
}

/** Los armónicos de un tubo de madera tapado a medias: casi todo es la nota, con el tercero por encima del segundo. */
const TUBO = [0, 1, 0.13, 0.17, 0.03, 0.035, 0.01];

/**
 * Un tubo de organillo. Al empezar se oye el soplo buscando la nota. Suenan dos tubos casi iguales, y el fuelle no
 * empuja siempre lo mismo: de ahí el temblor.
 */
export function organillo(azar, nota, dura, fuerza) {
	const cierra = 0.07;
	const segundos = dura + cierra;
	const forma = porPuntos([[0, 0], [0.045, 1], [Math.max(0.05, dura * 0.7), 0.8], [segundos, 0]]);
	const fuelle = azar.entre(0, 6);
	const salida = vacio(segundos);
	for (const [desafina, volumen] of [[1, 0.7], [0.9983, 0.3]]) {
		const tubo = soplar(
			segundos,
			nota * desafina,
			6,
			(t) => 1 + 0.0011 * Math.sin(2 * Math.PI * 0.8 * t + fuelle) - 0.006 * Math.exp(-t / 0.02),
			(n, t) => TUBO[n] * (n === 1 ? 1 : 1 + 1.3 * Math.exp(-t / 0.035))
		);
		tubo.forEach((m, i) => (salida[i] += m * volumen));
	}
	const soplo = entreFrecuencias(ruido(azar, segundos), nota * 1.6, nota * 3.6);
	return salida.map((m, i) => {
		const t = i / RITMO;
		return fuerza * forma(t) * (m + soplo[i] * (0.02 + 0.1 * Math.exp(-t / 0.03)));
	});
}

/** Una lámina de vibráfono con baqueta de lana y el motor despacio. */
export function vibrafono(azar, nota, dura, fuerza) {
	const cierra = 0.5;
	const cola = 5 * (262 / nota) ** 0.4;
	const modos = [[nota, 1, cola], [nota * 1.0006, 0.3, cola * 0.8], [nota * 3.99, 0.1, cola * 0.16]];
	const lamina = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const fase = azar.entre(0, 6);
	return conForma(lamina, (t) => fuerza * Math.min(1, t / 0.007) * forma(t) * (0.9 + 0.1 * Math.cos(2 * Math.PI * 3.6 * t + fase)));
}


/**
 * Una lámina de marimba con baqueta de goma. La madera se apaga enseguida, y antes cuanto más aguda. El segundo armónico
 * está dos octavas por encima, afinado a mano, y del tercero solo se oye el toque. Debajo de cada lámina, un tubo
 * alarga la nota.
 */
export function marimba(azar, nota, dura, fuerza) {
	const cierra = 0.35;
	const cola = 1.75 * (262 / nota) ** 0.65;
	const modos = [
		[nota, 0.62, cola],
		[nota * 1.0008, 0.38, cola * 0.45],
		[nota * 3.98, 0.17 * (0.6 + 0.5 * fuerza), cola * 0.14],
		[nota * 9.7, 0.045 * fuerza, cola * 0.05]
	];
	const lamina = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(lamina, (t) => fuerza * Math.min(1, t / 0.004) * forma(t));
	const goma = golpear(azar, [[210, 1, 0.03], [530, 0.5, 0.018], [1120, 0.2, 0.01]], { blando: 1.6, varia: 0.08 });
	goma.forEach((m, i) => i < salida.length && (salida[i] += m * 0.1 * fuerza));
	return salida;
}

// --- La percusión del taller: nada de esto tiene nota ---------------------------------------------------------------

/** El escape de un reloj: el diente que cae y, un suspiro después, el que lo frena. */
const escape = (base) => (azar, _, __, fuerza) => {
	const caja = [[base, 1, 0.032], [base * 1.83, 0.55, 0.02], [base * 3.4, 0.22, 0.009]];
	const cae = golpear(azar, caja, { blando: 0.45, roce: 0.12, tono: 2100, varia: 0.02 });
	const frena = golpear(azar, caja, { blando: 0.7, varia: 0.02 });
	const [salida, tarde] = [vacio(0.07), Math.round(0.011 * RITMO)];
	cae.forEach((m, i) => i < salida.length && (salida[i] += m * fuerza));
	frena.forEach((m, i) => i + tarde < salida.length && (salida[i + tarde] += m * 0.45 * fuerza));
	return salida;
};
export const tic = escape(760);
export const tac = escape(610);

/** Un martillo de relojero en el yunque pequeño, con un paño debajo: más madera que metal. */
export function martillo(azar, _, __, fuerza) {
	const banco = golpear(azar, [[148, 1, 0.1], [262, 0.6, 0.07], [505, 0.3, 0.04]], { blando: 1.8, varia: 0.03 });
	const yunque = golpear(azar, [[1174, 0.3, 0.2], [1766, 0.14, 0.12], [2440, 0.05, 0.07]], { blando: 0.6, varia: 0.004 });
	return Float64Array.from({ length: Math.max(banco.length, yunque.length) }, (_, i) =>
		fuerza * ((banco[i] ?? 0) + (yunque[i] ?? 0) * 0.55));
}

/** Una pasada de lima: los dientes, uno detrás de otro, y el hierro que tiembla en el tornillo de banco. */
export function lima(azar, _, dura, fuerza) {
	const sube = porPuntos([[0, 0], [dura * 0.3, 0.75], [dura * 0.75, 1], [dura, 0]]);
	const dientes = tirones(azar, dura, (t) => 190 + (110 * t) / dura, 0.3);
	const hierro = resonar(dientes, [[640, 0.5, 0.012], [1380, 1, 0.009], [2150, 0.7, 0.006]]);
	const polvo = entreFrecuencias(ruido(azar, dura), 700, 2600);
	return hierro.map((m, i) => fuerza * sube(i / RITMO) * (m * 0.5 + polvo[i] * 0.35));
}

// --- Los de las cocheras --------------------------------------------------------------------------------------------

/**
 * Un clarinete en su registro grave. Es un tubo cerrado por un lado: los armónicos pares casi faltan en las notas bajas,
 * y de ahí la voz hueca; hacia arriba van apareciendo. La caña empieza sin golpe, y solo si la nota es larga vibra.
 */
export function clarinete(azar, nota, dura, fuerza) {
	const cierra = 0.09;
	const larga = Math.max(0.12, dura);
	const forma = porPuntos([[0, 0], [0.05, 0.85], [0.16, 1], [Math.max(0.17, larga * 0.75), 0.86], [larga + cierra, 0]]);
	const pesos = Array.from({ length: 15 }, (_, n) => {
		const f = n * nota;
		const pares = 0.05 + 0.5 / (1 + (1500 / f) ** 4);
		return n && (n % 2 ? 1 : pares) * n ** -0.75 * Math.exp(-(f - nota) / (460 + 540 * fuerza));
	});
	const vibra = azar.entre(0, 6);
	const salida = soplar(
		larga + cierra,
		nota,
		14,
		(t) => 1 - 0.007 * Math.exp(-t / 0.025) + 0.0022 * Math.min(1, Math.max(0, t - 0.4) / 0.5) * Math.sin(2 * Math.PI * 4.6 * t + vibra),
		(n, t) => pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.09)
	);
	const aire = entreFrecuencias(ruido(azar, salida.length / RITMO), 600, 2400);
	return salida.map((m, i) => fuerza * (m + aire[i] * 0.014 * forma(i / RITMO)));
}

/**
 * Una guitarra de ritmo, de las de caja y cuerdas de acero, a púa. La mano izquierda suelta el acorde nada más tocarlo:
 * se oye un golpe con nota, no un acorde que se queda.
 */
export function guitarra(azar, nota, dura, fuerza) {
	const cierra = 0.12;
	const modos = [];
	for (let n = 1; n * nota < 3600; n++) {
		const f = n * nota * Math.sqrt(1 + 6e-5 * n * n);
		// La púa da a un sexto de la cuerda, y la tapa de la guitarra se come lo más grave.
		const pua = Math.abs(Math.sin((Math.PI * n) / 6.3)) + 0.06;
		const tapa = 0.35 + 0.65 / (1 + (170 / f) ** 4);
		modos.push([f, pua * tapa * n ** -0.7 * Math.exp(-(f - nota) / (700 + 500 * fuerza)) * (n % 3 === 2 ? -1 : 1), 1.9 * (150 / f) ** 0.5]);
	}
	const cuerda = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(cuerda, (t) => fuerza * Math.min(1, t / 0.003) * forma(t));
	const pua = conForma(entreFrecuencias(ruido(azar, 0.03), 900, 2800), golpeSeco(0.002, 0.024));
	pua.forEach((m, i) => i < salida.length && (salida[i] += m * 0.05 * fuerza));
	return salida;
}

/**
 * Las dos ruedas de un tranvía al pasar por la junta de dos raíles: la de delante y, enseguida, la de atrás. De lejos y
 * debajo de la música es casi una escobilla en un tambor grave.
 */
export function junta(azar, _, __, fuerza) {
	const rail = [[94, 1, 0.12], [173, 0.7, 0.08], [318, 0.35, 0.05], [705, 0.13, 0.05], [1130, 0.06, 0.035]];
	const [salida, tarde] = [vacio(0.26), Math.round(0.082 * RITMO)];
	for (const [desde, cuanto] of [[0, 1], [tarde, 0.62]]) {
		const golpe = golpear(azar, rail, { blando: 1.7, roce: 0.05, tono: 1100, varia: 0.02 });
		golpe.forEach((m, i) => i + desde < salida.length && (salida[i + desde] += m * cuanto * fuerza));
	}
	return salida;
}

// --- Los del puerto -------------------------------------------------------------------------------------------------

/**
 * Un bandoneón. Cada botón abre dos lengüetas de metal afinadas a una octava justa, así que no tiembla como un acordeón:
 * suena entero y un poco áspero. La caja de madera se come los agudos, y en una nota larga el fuelle empuja, llega y
 * afloja. Al empezar se oye el botón, y debajo, siempre, el aire.
 */
export function bandoneon(azar, nota, dura, fuerza) {
	const cierra = 0.1;
	const larga = Math.max(0.16, dura);
	const fuelle = porPuntos([[0, 0], [0.07, 0.8], [Math.max(0.12, larga * 0.45), 1], [Math.max(0.15, larga * 0.88), 0.74], [larga + cierra, 0]]);
	const caja = (f) => (0.45 + 0.75 * Math.exp(-(((f - 640) / 420) ** 2))) * Math.exp(-f / (900 + 700 * fuerza));
	const salida = vacio(larga + cierra);
	for (const [lengueta, volumen] of [[nota, 1], [nota * 2, 0.4]]) {
		const pesos = Array.from({ length: 17 }, (_, n) => n && n ** -0.6 * caja(n * lengueta));
		// La lengüeta tarda un instante en coger su nota: entra algo baja.
		const suena = soplar(larga + cierra, lengueta * azar.cerca(1, 0.0006), 16, (t) => 1 - 0.005 * Math.exp(-t / 0.03), (n, t) =>
			pesos[n] * Math.max(0, fuelle(t)) ** (1 + n * 0.08));
		suena.forEach((m, i) => (salida[i] += m * volumen));
	}
	const aire = entreFrecuencias(ruido(azar, larga + cierra), 500, 2200);
	const boton = golpear(azar, [[320, 1, 0.022], [710, 0.5, 0.014], [1350, 0.2, 0.008]], { blando: 1.2, varia: 0.08 });
	return salida.map((m, i) => fuerza * (m + aire[i] * 0.013 * fuelle(i / RITMO) + (boton[i] ?? 0) * 0.05));
}

/**
 * Un trombón que toca abajo y flojo. El metal grave no empieza de golpe: el labio tarda en mover tanta columna de aire, y
 * los armónicos llegan detrás de la nota. Larga y sin vibrar, es media sirena de barco.
 */
export function trombon(azar, nota, dura, fuerza) {
	const cierra = 0.2;
	const larga = Math.max(0.3, dura);
	const forma = porPuntos([[0, 0], [0.1, 0.75], [Math.max(0.2, larga * 0.5), 1], [Math.max(0.28, larga * 0.85), 0.8], [larga + cierra, 0]]);
	const campana = (f) => (0.35 + Math.exp(-(((f - 460) / 330) ** 2))) * Math.exp(-f / (620 + 520 * fuerza));
	const pesos = Array.from({ length: 17 }, (_, n) => n && n ** -0.4 * campana(n * nota));
	const salida = soplar(larga + cierra, nota * azar.cerca(1, 0.0012), 16, (t) => 1 - 0.014 * Math.exp(-t / 0.05), (n, t) =>
		pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.2));
	const aire = entreFrecuencias(ruido(azar, larga + cierra), 300, 1400);
	return salida.map((m, i) => fuerza * (m + aire[i] * 0.01 * forma(i / RITMO)));
}

/** El casco de un barco que toca las defensas del muelle: mucho hierro hueco y muy blando. Se nota más que se oye. */
export function casco(azar, _, __, fuerza) {
	const chapa = [[67, 1, 0.55], [103, 0.75, 0.42], [171, 0.5, 0.3], [262, 0.3, 0.2], [415, 0.12, 0.12]];
	return golpear(azar, chapa, { blando: 5, varia: 0.02 }).map((m) => m * fuerza);
}

// --- El cuarteto del Archivo ----------------------------------------------------------------------------------------

/**
 * La familia del violín, pulsada con la yema. La cuerda se apaga enseguida, y antes cuanto más arriba: lo que queda es la
 * madera, y por ella se distinguen unos de otros. `madera` son las notas que refuerza cada caja (`[hercios, ancho,
 * cuánto]`): la del aire, la de la tapa y la del puente. `cola`, lo que tarda en apagarse la nota más grave.
 */
const pizzicato = ({ madera, grave, cola }) => (azar, nota, dura, fuerza) => {
	const cierra = 0.14;
	const segundos = dura + cierra;
	const caja = (f) => 0.28 + madera.reduce((s, [en, ancho, cuanto]) => s + cuanto * Math.exp(-(((f - en) / ancho) ** 2)), 0);
	const pesos = Array.from({ length: 15 }, (_, n) =>
		n && (Math.abs(Math.sin(Math.PI * n * 0.17)) + 0.06) * n ** -0.5 * Math.exp(-((n - 1) * nota) / (520 + 560 * fuerza)) * caja(n * nota));
	const apaga = cola * (grave / nota) ** 0.55;
	const cuerda = soplar(segundos, nota, 14, (t) => 1 + 0.005 * Math.exp(-t / 0.03), (n, t) =>
		pesos[n] * Math.exp((-6.9 * t * (1 + 0.45 * (n - 1))) / apaga));
	const forma = soltar(dura, cierra);
	const salida = conForma(cuerda, (t) => Math.min(1, t / 0.005) * forma(t) * fuerza);
	const golpe = golpear(azar, madera.map(([en, , cuanto]) => [en, cuanto, 0.045]), { blando: 2.2, varia: 0.05 });
	golpe.forEach((m, i) => i < salida.length && (salida[i] += m * 0.09 * fuerza));
	const yema = conForma(entreFrecuencias(ruido(azar, 0.035), 350, 1700), golpeSeco(0.003, 0.03));
	yema.forEach((m, i) => i < salida.length && (salida[i] += m * 0.035 * fuerza));
	return salida;
};
export const violin = pizzicato({ madera: [[285, 60, 0.7], [470, 120, 0.9], [980, 380, 0.45]], grave: 196, cola: 1.7 });
export const viola = pizzicato({ madera: [[225, 50, 0.8], [375, 100, 0.9], [760, 300, 0.4]], grave: 131, cola: 2.1 });
export const violonchelo = pizzicato({ madera: [[106, 34, 0.55], [205, 70, 1], [370, 130, 0.75], [700, 260, 0.35]], grave: 65, cola: 3.4 });

// --- La de la Jefatura ----------------------------------------------------------------------------------------------

/**
 * Una caja con escobilla, tocada de punta. Debajo del parche de abajo lleva la bordonera, unos muelles tensos que contestan
 * un suspiro después del golpe. Floja suena a papel; con más fuerza, a tecla de máquina de escribir detrás de una puerta.
 */
export function caja(azar, _, __, fuerza) {
	const alambres = conForma(entreFrecuencias(ruido(azar, 0.24), 700, 2500), golpeSeco(0.003, 0.055));
	const bordonera = conForma(entreFrecuencias(ruido(azar, 0.24), 1000, 2800), golpeSeco(0.014, 0.09 + 0.12 * fuerza));
	const parche = golpear(azar, [[188, 1, 0.13], [312, 0.6, 0.09], [476, 0.35, 0.05]], { blando: 1.7, varia: 0.02 });
	return alambres.map((m, i) => fuerza * (m * 0.8 + bordonera[i] * fuerza + (parche[i] ?? 0) * 0.55));
}

// --- Los del casino -------------------------------------------------------------------------------------------------

/**
 * Una guitarra española, de cuerdas de tripa y tocada con la yema. Al revés que la de ritmo, que se calla enseguida, deja
 * cantar cada nota. El aire de la caja refuerza las graves y la tapa, las de en medio.
 */
export function espanola(azar, nota, dura, fuerza) {
	const cierra = 0.2;
	const caja = (f) =>
		0.3 + 0.35 * Math.exp(-(((f - 108) / 42) ** 2)) + 0.65 * Math.exp(-(((f - 224) / 85) ** 2)) + 0.5 * Math.exp(-(((f - 430) / 180) ** 2));
	const modos = [];
	for (let n = 1; n * nota < 3200; n++) {
		const f = n * nota * Math.sqrt(1 + 2.5e-5 * n * n);
		// La yema da a un quinto de la cuerda, cerca de la boca: por eso suena redonda.
		const yema = Math.abs(Math.sin((Math.PI * n) / 5.2)) + 0.07;
		const volumen = yema * caja(f) * n ** -0.6 * Math.exp(-(f - nota) / (430 + 430 * fuerza)) * (n % 3 === 2 ? -1 : 1);
		modos.push([f, volumen * 0.7, 2.7 * (150 / f) ** 0.6], [f * 1.0004, volumen * 0.3, 4 * (150 / f) ** 0.6]);
	}
	const cuerda = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(cuerda, (t) => fuerza * Math.min(1, t / 0.005) * forma(t));
	const roza = conForma(entreFrecuencias(ruido(azar, 0.03), 400, 1900), golpeSeco(0.003, 0.026));
	roza.forEach((m, i) => i < salida.length && (salida[i] += m * 0.03 * fuerza));
	const tapa = golpear(azar, [[112, 1, 0.06], [226, 0.7, 0.045], [430, 0.3, 0.03]], { blando: 2.6, varia: 0.05 });
	tapa.forEach((m, i) => i < salida.length && (salida[i] += m * 0.06 * fuerza));
	return salida;
}

/** Un bongó, tocado con la punta de los dedos: el parche, tenso, y la madera, que casi no se oye. */
const bongo = (base, cola) => (azar, _, __, fuerza) => {
	const parche = [[base, 1, cola], [base * 1.59, 0.55, cola * 0.6], [base * 2.14, 0.35, cola * 0.45], [base * 2.92, 0.16, cola * 0.3]];
	return golpear(azar, parche, { blando: 1.1 - 0.4 * fuerza, roce: 0.06, tono: 1500, varia: 0.012 }).map((m) => m * fuerza);
};
/** Los dos van juntos: el pequeño es el macho y el grande, la hembra. */
export const macho = bongo(392, 0.11);
export const hembra = bongo(247, 0.19);

/** Unas maracas, sin sacudirlas: las semillas corren por dentro y dan todas casi a la vez. */
export function maracas(azar, _, __, fuerza) {
	const semillas = conForma(entreFrecuencias(ruido(azar, 0.11), 1100, 3000), porPuntos([[0, 0], [0.018, 0.5], [0.03, 1], [0.05, 0.4], [0.11, 0]]));
	return semillas.map((m) => m * fuerza);
}

// --- Los de la banda municipal --------------------------------------------------------------------------------------

/**
 * Una tuba. Es el trombón, el doble de largo y mucho más ancho: la nota llega redonda, con un «pom» al empezar, y enseguida
 * afloja, porque no hay pulmones para tanto tubo. Lo que se oye en un altavoz pequeño son sus armónicos: la campana los
 * refuerza entre 200 y 500 hercios.
 */
export function tuba(azar, nota, dura, fuerza) {
	const cierra = 0.13;
	const larga = Math.max(0.2, dura);
	const forma = porPuntos([[0, 0], [0.04, 0.85], [0.1, 1], [Math.max(0.17, larga * 0.6), 0.76], [larga + cierra, 0]]);
	const campana = (f) =>
		(0.32 + Math.exp(-(((f - 260) / 150) ** 2)) + 0.55 * Math.exp(-(((f - 500) / 230) ** 2))) * Math.exp(-f / (430 + 420 * fuerza));
	const pesos = Array.from({ length: 19 }, (_, n) => n && n ** -0.3 * campana(n * nota));
	const salida = soplar(larga + cierra, nota * azar.cerca(1, 0.0012), 18, (t) => 1 - 0.016 * Math.exp(-t / 0.035), (n, t) =>
		pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.13));
	const aire = entreFrecuencias(ruido(azar, larga + cierra), 140, 800);
	return salida.map((m, i) => {
		const t = i / RITMO;
		return fuerza * (m + aire[i] * forma(t) * (0.012 + 0.09 * Math.exp(-t / 0.03)));
	});
}

/** Una flauta: casi todo es la nota y el aire que se escapa por la boquilla. Si la nota es larga, tiembla un poco. */
export function flauta(azar, nota, dura, fuerza) {
	const cierra = 0.09;
	const larga = Math.max(0.1, dura);
	const forma = porPuntos([[0, 0], [0.035, 0.8], [0.09, 1], [Math.max(0.1, larga * 0.8), 0.84], [larga + cierra, 0]]);
	const pesos = [0, 1, 0.2 + 0.25 * fuerza, 0.05 + 0.14 * fuerza, 0.05 * fuerza, 0.02 * fuerza];
	const fase = azar.entre(0, 6);
	const vibra = (t) => Math.min(1, Math.max(0, t - 0.28) / 0.4) * Math.sin(2 * Math.PI * 4.9 * t + fase);
	const salida = soplar(larga + cierra, nota, 5, (t) => 1 - 0.008 * Math.exp(-t / 0.02) + 0.0022 * vibra(t), (n, t) =>
		pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.1) * (1 + 0.07 * vibra(t)));
	const aire = entreFrecuencias(ruido(azar, larga + cierra), nota * 0.9, Math.min(2800, nota * 2.6));
	return salida.map((m, i) => {
		const t = i / RITMO;
		return fuerza * (m + aire[i] * forma(t) * (0.022 + 0.09 * Math.exp(-t / 0.025)));
	});
}

/** Un bombo de desfile, tocado con maza de lana: el parche grande, que se mueve entero, y el aire de dentro. */
export function bombo(azar, _, __, fuerza) {
	const parche = [[58, 1, 0.5], [92, 0.8, 0.36], [141, 0.55, 0.24], [212, 0.38, 0.16], [334, 0.2, 0.1], [520, 0.07, 0.05]];
	return golpear(azar, parche, { blando: 4, varia: 0.015 }).map((m) => m * fuerza);
}

// --- Los de la sala de telégrafos -----------------------------------------------------------------------------------

/** El morse de las letras que hacen falta. */
const MORSE = { B: '-...', E: '.', H: '....', M: '--', R: '.-.', U: '..-' };

/**
 * Una palabra en morse, como la da el reglamento: `[cuándo, cuánto]`, contando en puntos. Una raya dura tres; entre dos
 * señales hay uno de silencio, y entre dos letras, tres.
 */
export function enMorse(palabra) {
	const senales = [];
	let ahora = 0;
	for (const letra of palabra) {
		for (const signo of MORSE[letra]) {
			const dura = signo === '-' ? 3 : 1;
			senales.push([ahora, dura]);
			ahora += dura + 1;
		}
		ahora += 2;
	}
	return senales;
}

/**
 * El manipulador de un telégrafo sobre su tabla. No pita: da un clic al bajar y un clac, más grave, al volver, y por lo que
 * tarda el segundo se sabe si ha sido un punto o una raya. Así lo leían de oído los telegrafistas de antes.
 */
export function manipulador(azar, _, dura, fuerza) {
	const baja = golpear(azar, [[310, 0.8, 0.05], [642, 1, 0.045], [1180, 0.5, 0.028], [1960, 0.2, 0.014]], { blando: 0.7, roce: 0.08, tono: 1900, varia: 0.012 });
	const sube = golpear(azar, [[236, 1, 0.06], [488, 0.8, 0.045], [905, 0.35, 0.026]], { blando: 1, varia: 0.012 });
	const salida = vacio(dura + 0.08);
	const vuelve = Math.round(dura * RITMO);
	baja.forEach((m, i) => i < salida.length && (salida[i] += m * fuerza));
	sube.forEach((m, i) => vuelve + i < salida.length && (salida[vuelve + i] += m * 0.5 * fuerza));
	return salida;
}

/**
 * La familia del violín, ahora con arco. El arco agarra la cuerda y la suelta una vez por vuelta, y por eso lleva todos los
 * armónicos: la caja decide cuáles se oyen. Son dos que tocan lo mismo sin llegar a ir iguales, y uno lleva la voz. El arco
 * entra despacio, sin morder: detrás de esto hay alguien leyendo.
 */
const arco = ({ madera, brillo }) => (azar, nota, dura, fuerza) => {
	const cierra = 0.24;
	const larga = Math.max(0.2, dura);
	const forma = porPuntos([[0, 0], [0.13, 0.8], [Math.max(0.17, larga * 0.45), 1], [Math.max(0.19, larga * 0.88), 0.82], [larga + cierra, 0]]);
	const caja = (f) => 0.3 + madera.reduce((s, [en, ancho, cuanto]) => s + cuanto * Math.exp(-(((f - en) / ancho) ** 2)), 0);
	const pesos = Array.from({ length: 19 }, (_, n) => n && n ** -0.75 * caja(n * nota) * Math.exp(-(n * nota) / (brillo * (0.8 + 0.5 * fuerza))));
	const salida = vacio(larga + cierra);
	for (const [volumen, afina] of [[0.75, azar.entre(-0.0008, 0)], [0.3, azar.entre(0.0006, 0.0018)]]) {
		const [fase, prisa] = [azar.entre(0, 6), azar.entre(4.8, 5.5)];
		const vibra = (t) => 0.0028 * Math.min(1, Math.max(0, t - 0.35) / 0.6) * Math.sin(2 * Math.PI * prisa * t + fase);
		const suena = soplar(larga + cierra, nota * (1 + afina), 18, (t) => 1 + vibra(t), (n, t) => pesos[n] * Math.max(0, forma(t)) ** (1 + n * 0.08));
		suena.forEach((m, i) => (salida[i] += m * volumen));
	}
	const crin = entreFrecuencias(ruido(azar, larga + cierra), 500, 2000);
	return salida.map((m, i) => fuerza * (m + crin[i] * 0.012 * forma(i / RITMO)));
};
export const violines = arco({ madera: [[285, 70, 0.6], [470, 140, 0.9], [980, 380, 0.4]], brillo: 1000 });
export const violonchelos = arco({ madera: [[106, 40, 0.5], [205, 80, 0.9], [370, 140, 0.8], [700, 260, 0.35]], brillo: 720 });

// --- Los de la fragua -----------------------------------------------------------------------------------------------

/**
 * Un yunque afinado. Uno de verdad da un montón de notas que no casan; este las tiene puestas a mano: la suya, su octava y
 * la quinta de encima. Debajo se oye el tronco en el que está clavado, y por eso no parece una campana. El hierro nunca es
 * igual por los dos lados: la nota son dos, casi la misma, y late. Se toca con un martillo forrado, que no chasquea.
 */
export function yunque(azar, nota, dura, fuerza) {
	const cierra = 0.7;
	const cola = 2.3 * (330 / nota) ** 0.5;
	const modos = [
		[nota, 0.6, cola],
		[nota * 1.0018, 0.36, cola * 0.75],
		[nota * 2.002, 0.3 * (0.55 + 0.6 * fuerza), cola * 0.42],
		[nota * 2.997, 0.2 * (0.4 + 0.8 * fuerza), cola * 0.24],
		[nota * 4.21, 0.07 * fuerza, cola * 0.08]
	];
	const hierro = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(hierro, (t) => fuerza * Math.min(1, t / 0.0035) * forma(t));
	const tronco = golpear(azar, [[132, 1, 0.09], [221, 0.8, 0.06], [404, 0.45, 0.035], [1310, 0.16, 0.02], [2090, 0.06, 0.012]], { blando: 1.1, varia: 0.04 });
	tronco.forEach((m, i) => i < salida.length && (salida[i] += m * 0.24 * fuerza));
	return salida;
}

/** La maza de fragua, la grande, en el tronco del yunque: todo peso. El hierro de encima solo tiembla, en re y en la. */
export function maza(azar, _, __, fuerza) {
	const madera = golpear(azar, [[55, 0.8, 0.3], [73, 1, 0.34], [112, 0.8, 0.22], [187, 0.5, 0.14], [322, 0.24, 0.08], [540, 0.08, 0.04]], { blando: 4.5, varia: 0.015 });
	const tiembla = golpear(azar, [[293.7, 0.14, 0.5], [440, 0.09, 0.4]], { blando: 1.6, varia: 0.001 });
	return Float64Array.from({ length: Math.max(madera.length, tiembla.length) }, (_, i) => fuerza * ((madera[i] ?? 0) + (tiembla[i] ?? 0)));
}

/** El fuelle: la válvula, que se cierra, y el aire, que sube de tono mientras se aprieta y baja al acabarse. No tiene nota. */
export function fuelle(azar, _, dura, fuerza) {
	const sopla = porPuntos([[0, 0], [dura * 0.36, 1], [dura * 0.62, 0.7], [dura * 0.98, 0]]);
	// Dos veces el filtro: el cuero y el carbón se comen el siseo, que es lo que cansa.
	const aire = [1000, 1400].reduce((s, hasta) => filtrar(s, 'graves', hasta), barrer(ruido(azar, dura), (t) => 250 + 330 * Math.sin((Math.PI * t) / dura), 0.8));
	const salida = conForma(aire, (t) => Math.max(0, sopla(t)) ** 1.3 * fuerza);
	const valvula = golpear(azar, [[168, 1, 0.05], [305, 0.5, 0.035]], { blando: 3.5, varia: 0.05 });
	valvula.forEach((m, i) => i < salida.length && (salida[i] += m * 0.07 * fuerza));
	return salida;
}

// --- Los de la torre ------------------------------------------------------------------------------------------------

/**
 * Una celesta: un piano pequeño que, en vez de cuerdas, lleva láminas de acero, cada una con su caja de madera debajo. El
 * macillo es de fieltro y la caja solo refuerza la nota: por eso canta como una campanilla y no pincha. Arriba se apaga antes.
 */
export function celesta(azar, nota, dura, fuerza) {
	const cierra = 0.45;
	const cola = 2.7 * (523 / nota) ** 0.6;
	const modos = [
		[nota, 0.68, cola],
		[nota * 1.0008, 0.32, cola * 0.7],
		[nota * 2.004, 0.13 * (0.5 + 0.6 * fuerza), cola * 0.3],
		[nota * 2.76, 0.07 * fuerza, cola * 0.1],
		[nota * 5.4, 0.02 * fuerza, cola * 0.04]
	];
	const lamina = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(lamina, (t) => fuerza * Math.min(1, t / 0.004) * forma(t));
	const tecla = golpear(azar, [[196, 1, 0.03], [440, 0.5, 0.018], [930, 0.18, 0.01]], { blando: 2, varia: 0.07 });
	tecla.forEach((m, i) => i < salida.length && (salida[i] += m * 0.08 * fuerza));
	return salida;
}

/**
 * Una campana del carillón, de las que dan los cuartos. Debajo de su nota lleva otra, una octava más abajo, que tarda más en
 * irse: es lo que hace que suene a bronce y a grande. La tercera menor que tienen las de verdad está quitada: estorbaría a los
 * acordes. El badajo va forrado.
 */
export function carillon(azar, nota, dura, fuerza) {
	const cierra = 0.9;
	const cola = 4.2 * (293 / nota) ** 0.4;
	const modos = [
		[nota / 2, 0.34, cola * 1.4],
		[nota, 0.62, cola],
		[nota * 1.0014, 0.34, cola * 0.8],
		[nota * 1.5, 0.08, cola * 0.4],
		[nota * 2.002, 0.36 * (0.5 + 0.6 * fuerza), cola * 0.4],
		[nota * 3.01, 0.13 * fuerza, cola * 0.18],
		[nota * 4.2, 0.05 * fuerza, cola * 0.08]
	];
	const bronce = resonar(new Float64Array([1]), modos, dura + cierra);
	const forma = soltar(dura, cierra);
	const salida = conForma(bronce, (t) => fuerza * Math.min(1, t / 0.007) * forma(t));
	const badajo = golpear(azar, [[122, 1, 0.07], [263, 0.7, 0.045], [610, 0.3, 0.02]], { blando: 2.6, varia: 0.04 });
	badajo.forEach((m, i) => i < salida.length && (salida[i] += m * 0.12 * fuerza));
	return salida;
}

/**
 * El áncora del reloj de la torre. Es el mismo escape que el de un reloj de pared, pero pesa lo que una persona: da mucho más
 * abajo, y entre el diente que cae y el que lo frena pasan tres centésimas, que ya se oyen como dos golpes.
 */
const ancora = (base) => (azar, _, __, fuerza) => {
	const hierro = [[base, 1, 0.12], [base * 1.62, 0.75, 0.08], [base * 2.9, 0.5, 0.045], [base * 5.1, 0.2, 0.02]];
	const cae = golpear(azar, hierro, { blando: 1.6, roce: 0.05, tono: 1300, varia: 0.012 });
	const frena = golpear(azar, hierro, { blando: 2.4, varia: 0.012 });
	const [salida, tarde] = [vacio(0.22), Math.round(0.033 * RITMO)];
	cae.forEach((m, i) => i < salida.length && (salida[i] += m * fuerza));
	frena.forEach((m, i) => i + tarde < salida.length && (salida[i + tarde] += m * 0.5 * fuerza));
	return salida;
};
export const ticDeTorre = ancora(165);
export const tacDeTorre = ancora(131);

// --- El de la maqueta -----------------------------------------------------------------------------------------------

/**
 * Una lámina de vibráfono frotada con un arco de contrabajo, por el canto. No tiene golpe: la nota sale de la nada, tarda en
 * llenarse, y es casi solo ella, con un poco de la de dos octavas más arriba, que es la que asoma cuando el arco aprieta.
 */
export function vibrafonoConArco(azar, nota, dura, fuerza) {
	const [abre, cierra] = [Math.min(1.1, dura * 0.4), 1.4];
	const suelta = soltar(dura, cierra);
	const fase = azar.entre(0, 6);
	const forma = (t) => Math.min(1, t / abre) ** 1.5 * suelta(t) * (0.92 + 0.08 * Math.cos(2 * Math.PI * 3.1 * t + fase));
	const canta = soplar(dura + cierra, nota, 4, () => 1, (n, t) => [0, 1, 0.03, 0.012, 0.05 * fuerza][n] * forma(t));
	const crin = entreFrecuencias(ruido(azar, dura + cierra), nota * 1.5, nota * 3.5);
	return canta.map((m, i) => fuerza * (m + crin[i] * 0.012 * forma(i / RITMO)));
}

// --- Los de la conservera -------------------------------------------------------------------------------------------

/**
 * Una lata afinada. La tapa se hunde al darle y vuelve: por eso la nota empieza un poco baja y sube a su sitio en unas
 * centésimas, que es lo que la separa de una campana. La hojalata es fina, así que se apaga enseguida, y la lata está vacía: debajo
 * de la nota se oye el hueco. Se toca con la goma de un lápiz.
 */
export function lata(azar, nota, dura, fuerza) {
	const cierra = 0.3;
	const cola = 0.95 * (440 / nota) ** 0.5;
	const forma = soltar(dura, cierra);
	const canta = soplar(
		dura + cierra,
		nota,
		4,
		(t) => 1 - 0.013 * Math.exp(-t / 0.035),
		(n, t) => [0, 0.8, 0.3 * (0.5 + 0.7 * fuerza), 0.14 * fuerza, 0.05 * fuerza][n] * Math.exp((-6.9 * t * n ** 0.9) / cola)
	);
	const salida = conForma(canta, (t) => fuerza * Math.min(1, t / 0.004) * forma(t));
	const hueco = golpear(azar, [[262, 1, 0.045], [571, 0.7, 0.03], [1180, 0.3, 0.02], [2050, 0.1, 0.012]], { blando: 1.3, varia: 0.05 });
	hueco.forEach((m, i) => i < salida.length && (salida[i] += m * 0.2 * fuerza));
	return salida;
}

/** Un rodillo de la cinta al pasarle por encima la grapa de la goma: un toque sordo de tubo y, enseguida, el eje que se asienta. */
export function rodillo(azar, _, __, fuerza) {
	const tubo = [[196, 1, 0.07], [392, 0.7, 0.05], [815, 0.35, 0.028], [1490, 0.12, 0.014]];
	const [salida, tarde] = [vacio(0.16), Math.round(0.052 * RITMO)];
	for (const [desde, cuanto] of [[0, 1], [tarde, 0.35]]) {
		golpear(azar, tubo, { blando: 1.5, roce: 0.05, tono: 1300, varia: 0.03 }).forEach((m, i) => i + desde < salida.length && (salida[i + desde] += m * cuanto * fuerza));
	}
	return salida;
}

/** Un bufido de vapor, corto y de lejos: sale con ganas, pero sin golpe, y baja de tono al quedarse sin presión. No tiene nota. */
export function bufido(azar, _, dura, fuerza) {
	const sale = porPuntos([[0, 0], [dura * 0.18, 1], [dura * 0.5, 0.5], [dura, 0]]);
	const aire = filtrar(barrer(ruido(azar, dura), (t) => 1500 - (700 * t) / dura, 0.9), 'graves', 2300);
	return conForma(aire, (t) => Math.max(0, sale(t)) * fuerza);
}

/** Las que no tocan notas. */
export const PERCUSION = [barrido, toque, tic, tac, martillo, lima, junta, casco, caja, macho, hembra, maracas, bombo, manipulador, maza, fuelle, ticDeTorre, tacDeTorre, rodillo, bufido];

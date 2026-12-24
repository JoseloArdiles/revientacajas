// Lo que se puede saber de un sonido sin oírlo: lo fuerte que suena, dónde tiene la energía y si tiene costuras.
import { filtrar, muestras, pico, RITMO } from './sintesis.mjs';

/** De amplitud a decibelios. */
export const enDb = (amplitud) => 20 * Math.log10(Math.max(amplitud, 1e-9));

/** El pico de todos los canales, en dBFS: 0 es lo más que cabe. */
export const picoEnDb = (canales) => enDb(Math.max(...canales.map(pico)));

/** Lo descentrada que está la onda, en dB: su media tendría que ser cero. Si no, gasta altavoz y chasquea al parar. */
export const continua = (sonido) => enDb(Math.abs(sonido.reduce((a, b) => a + b, 0) / sonido.length));

/** Los dos filtros de la norma BS.1770: el oído oye menos los graves, y la cabeza refuerza los agudos. */
const COMO_EL_OIDO = [
	[1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585],
	[1, -2, 1, -1.99004745483398, 0.99007225036621]
];

function comoElOido(sonido) {
	let actual = sonido;
	for (const [b0, b1, b2, a1, a2] of COMO_EL_OIDO) {
		const salida = new Float64Array(actual.length);
		let [x1, x2, y1, y2] = [0, 0, 0, 0];
		for (let i = 0; i < actual.length; i++) {
			const x = actual[i];
			const y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
			x2 = x1;
			x1 = x;
			y2 = y1;
			y1 = y;
			salida[i] = y;
		}
		actual = salida;
	}
	return actual;
}

/** La energía media de cada trozo de `ventana` segundos, sumando los canales. */
function energias(canales, ventana, paso) {
	const oidos = canales.map(comoElOido);
	const [n, salto] = [muestras(ventana), muestras(paso)];
	const lista = [];
	for (let desde = 0; desde === 0 || desde + n <= oidos[0].length; desde += salto) {
		let suma = 0;
		for (const canal of oidos) {
			for (let i = desde; i < Math.min(desde + n, canal.length); i++) suma += canal[i] ** 2;
		}
		lista.push(suma / n);
	}
	return lista;
}

const enLufs = (energia) => -0.691 + 10 * Math.log10(Math.max(energia, 1e-12));

/** Lo fuerte que suena de media algo largo, en LUFS (EBU R128): sin contar los silencios. */
export function sonoridad(canales) {
	const trozos = energias(canales, 0.4, 0.1).filter((e) => enLufs(e) > -70);
	const media = (lista) => lista.reduce((a, b) => a + b, 0) / (lista.length || 1);
	const umbral = media(trozos) / 10;
	return enLufs(media(trozos.filter((e) => e > umbral)));
}

/** Lo fuerte que llega a sonar algo corto: su mejor décima de segundo, que es más o menos lo que junta el oído. */
export const golpeDeVoz = (canales) => enLufs(Math.max(...energias(canales, 0.1, 0.01)));

// --- El espectro --------------------------------------------------------------------------------------------------

/** La transformada de Fourier, en su sitio. `n` es una potencia de 2. */
function fourier(re, im) {
	const n = re.length;
	for (let i = 1, j = 0; i < n; i++) {
		let bit = n >> 1;
		for (; j & bit; bit >>= 1) j ^= bit;
		j ^= bit;
		if (i < j) {
			[re[i], re[j]] = [re[j], re[i]];
			[im[i], im[j]] = [im[j], im[i]];
		}
	}
	for (let largo = 2; largo <= n; largo *= 2) {
		const giro = (-2 * Math.PI) / largo;
		for (let i = 0; i < n; i += largo) {
			for (let k = 0; k < largo / 2; k++) {
				const [c, s] = [Math.cos(giro * k), Math.sin(giro * k)];
				const [a, b] = [i + k, i + k + largo / 2];
				const [x, y] = [re[b] * c - im[b] * s, re[b] * s + im[b] * c];
				[re[b], im[b], re[a], im[a]] = [re[a] - x, im[a] - y, re[a] + x, im[a] + y];
			}
		}
	}
}

/** Cuánta energía hay en cada frecuencia, de media. */
export function espectro(sonido, n = 2048) {
	const suma = new Float64Array(n / 2);
	for (let desde = 0; desde === 0 || desde + n <= sonido.length + n / 2; desde += n / 2) {
		const re = new Float64Array(n);
		for (let i = 0; i < n; i++) {
			re[i] = (sonido[desde + i] ?? 0) * (0.5 - 0.5 * Math.cos((2 * Math.PI * (i + 0.5)) / n));
		}
		const im = new Float64Array(n);
		fourier(re, im);
		for (let k = 0; k < n / 2; k++) suma[k] += re[k] ** 2 + im[k] ** 2;
	}
	return suma;
}

/** El centro de gravedad del espectro, en hercios: bajo, sordo; alto, brillante. Pesa la amplitud, no la energía. */
export function centroide(sonido) {
	const e = espectro(sonido).map(Math.sqrt);
	let [arriba, abajo] = [0, 0];
	e.forEach((v, k) => {
		arriba += (v * k * RITMO) / (2 * e.length);
		abajo += v;
	});
	return arriba / (abajo || 1);
}

/**
 * Qué parte de la energía va en la frecuencia más fuerte y sus dos vecinas (unos 70 Hz). Un pitido de ordenador se
 * acerca al 100 %; una pieza de metal reparte.
 */
export function pureza(sonido) {
	const e = espectro(sonido);
	const mayor = e.indexOf(Math.max(...e));
	const total = e.reduce((a, b) => a + b, 0) || 1;
	return ((e[mayor - 1] ?? 0) + e[mayor] + (e[mayor + 1] ?? 0)) / total;
}

/** Qué parte de la energía está por encima de esa frecuencia. */
export function porEncimaDe(sonido, hercios) {
	const e = espectro(sonido);
	const desde = Math.ceil((hercios * 2 * e.length) / RITMO);
	return e.slice(desde).reduce((a, b) => a + b, 0) / (e.reduce((a, b) => a + b, 0) || 1);
}

/**
 * Lo granulada que es una lluvia, por encima de 700 Hz: su curtosis. El siseo de una radio da 3; cuanto más pasa de
 * ahí, más se oyen las gotas sueltas.
 */
export function grano(sonido) {
	const alto = filtrar(sonido, 'agudos', 700);
	const media = (f) => alto.reduce((s, m) => s + f(m), 0) / alto.length;
	return media((m) => m ** 4) / media((m) => m ** 2) ** 2;
}

// --- Las costuras -------------------------------------------------------------------------------------------------

/** Lo que tarda en empezar: hasta la primera muestra a menos de 30 dB del pico. */
export function silencioInicial(sonido) {
	const umbral = pico(sonido) * 0.0316;
	return sonido.findIndex((m) => Math.abs(m) > umbral) / RITMO;
}

/**
 * El salto al volver al principio de un bucle, comparado con los de dentro. Se mira cuánto se tuerce la onda en cada
 * muestra (su segunda diferencia): 1 o menos quiere decir que hay sitios de dentro que se tuercen lo mismo, así que
 * la costura no se distingue; muy por encima de 1 sería un chasquido.
 */
export function costura(sonido, inicio, duracion) {
	const [a, n] = [muestras(inicio), muestras(duracion)];
	const en = (i) => sonido[a + (((i % n) + n) % n)];
	const torcida = (i) => Math.abs(en(i + 1) - 2 * en(i) + en(i - 1));
	const aqui = Math.max(torcida(-1), torcida(0));
	// Con los 60 ms de alrededor, que suenan igual de fuerte, y no con el golpe más gordo del bucle.
	const cerca = [];
	for (let i = -1440; i < 1440; i++) if (i < -2 || i > 1) cerca.push(torcida(i));
	cerca.sort((x, y) => x - y);
	return aqui / (cerca[Math.floor(cerca.length * 0.995)] || 1e-9);
}

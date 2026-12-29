// Las herramientas con las que se hacen los sonidos: azar con semilla, filtros, piezas que resuenan y ecos.
//
// Un sonido es una lista de muestras (`Float64Array`), 48 000 por segundo, casi siempre entre -1 y 1. Las
// funciones no cambian el que reciben: devuelven otro. Los tiempos van en segundos y las frecuencias, en hercios.

/** Muestras por segundo. */
export const RITMO = 48_000;

export const muestras = (segundos) => Math.round(segundos * RITMO);
export const vacio = (segundos) => new Float64Array(muestras(segundos));
/** De decibelios a amplitud: -6 dB es la mitad. */
export const db = (decibelios) => 10 ** (decibelios / 20);

/** Azar con semilla: el mismo nombre da siempre los mismos números, y así el mismo sonido. */
export class Azar {
	#estado;

	constructor(nombre) {
		this.#estado = 0x811c9dc5;
		for (const letra of nombre) {
			this.#estado = Math.imul(this.#estado ^ letra.codePointAt(0), 0x01000193);
		}
	}

	/** De 0 a 1, sin llegar al 1 (mulberry32). */
	uno() {
		this.#estado = (this.#estado + 0x6d2b79f5) | 0;
		let t = Math.imul(this.#estado ^ (this.#estado >>> 15), 1 | this.#estado);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
	}

	entre(minimo, maximo) {
		return minimo + (maximo - minimo) * this.uno();
	}

	/** Ese valor, un poco más o un poco menos: `cerca(100, 0.05)` va de 95 a 105. */
	cerca(valor, parte) {
		return valor * this.entre(1 - parte, 1 + parte);
	}
}

/** Un soplo: ruido blanco. */
export function ruido(azar, segundos) {
	return vacio(segundos).map(() => azar.uno() * 2 - 1);
}

// --- Mezclar y dar forma ------------------------------------------------------------------------------------------

/** Un sonido en blanco al que se le van sumando otros. En el `circular`, lo que se sale por el final sigue por el
 * principio: así un bucle no tiene costura. */
export class Lienzo {
	constructor(segundos, { circular = false } = {}) {
		this.datos = vacio(segundos);
		this.circular = circular;
	}

	poner(sonido, cuando = 0, volumen = 1) {
		const { datos, circular } = this;
		const desde = muestras(cuando);
		for (let i = 0; i < sonido.length; i++) {
			let sitio = desde + i;
			if (circular) sitio = ((sitio % datos.length) + datos.length) % datos.length;
			if (sitio >= 0 && sitio < datos.length) datos[sitio] += sonido[i] * volumen;
		}
		return this;
	}
}

/** Para un sonido que da vueltas: así lo tratan `Lienzo`, `filtrar` y `eco`. */
export const EN_BUCLE = { circular: true };

/** Un sitio con izquierda y derecha, en bucle. */
export class Sitio {
	constructor(segundos) {
		this.segundos = segundos;
		this.lados = [new Lienzo(segundos, EN_BUCLE), new Lienzo(segundos, EN_BUCLE)];
	}

	/** `lado` va de 0, a la izquierda, a 1, a la derecha. */
	poner(sonido, cuando, volumen, lado = 0.5) {
		this.lados[0].poner(sonido, cuando, volumen * Math.cos((lado * Math.PI) / 2));
		this.lados[1].poner(sonido, cuando, volumen * Math.sin((lado * Math.PI) / 2));
	}

	sumar(canales, volumen) {
		canales.forEach((canal, i) => this.lados[i].poner(canal, 0, volumen));
	}

	get canales() {
		return this.lados.map((l) => l.datos);
	}
}

/** Multiplica cada muestra por `forma(t)`. */
export const conForma = (sonido, forma) => sonido.map((m, i) => m * forma(i / RITMO));

/** Sube en `ataque` segundos y se apaga: a los `cola` segundos está 60 dB más abajo. */
export const golpeSeco = (ataque, cola) => (t) =>
	(t < ataque ? t / ataque : 1) * Math.exp((-6.9078 * Math.max(0, t - ataque)) / cola);

/** Va de punto en punto: `[[0, 0], [0.1, 1], [0.5, 0]]` sube en 100 ms y baja en 400, con curvas suaves. */
export function porPuntos(puntos) {
	return (t) => {
		const despues = puntos.findIndex(([cuando]) => cuando > t);
		if (despues === 0) return puntos[0][1];
		if (despues === -1) return puntos.at(-1)[1];
		const [t0, v0] = puntos[despues - 1];
		const [t1, v1] = puntos[despues];
		const x = (t - t0) / (t1 - t0);
		return v0 + (v1 - v0) * x * x * (3 - 2 * x);
	};
}

/** El punto más alto. */
export const pico = (sonido) => sonido.reduce((mayor, m) => Math.max(mayor, Math.abs(m)), 0);

/** Lo deja con ese pico, en decibelios. */
export function aPico(sonido, decibelios) {
	const volumen = db(decibelios) / (pico(sonido) || 1);
	return sonido.map((m) => m * volumen);
}

/** Apaga los últimos `segundos`, para que no acabe con un chasquido. */
export function cerrar(sonido, segundos = 0.008) {
	const n = Math.min(muestras(segundos), sonido.length);
	return sonido.map((m, i) => {
		const falta = sonido.length - 1 - i;
		return falta < n ? m * Math.sin((Math.PI / 2) * (falta / n)) ** 2 : m;
	});
}

/** Redondea lo que pasa de 1, como un altavoz al que se le pide mucho. Con poca `fuerza` casi no se nota. */
export const saturar = (sonido, fuerza) =>
	sonido.map((m) => Math.tanh(m * fuerza) / Math.tanh(fuerza));

/**
 * Acerca lo fuerte y lo flojo, muy despacio: mira lo que suena en los tres segundos de alrededor, así que no toca cómo
 * empieza una nota ni cómo se apaga. Con `cuanto` a 0 lo deja igual y a 1 lo aplana del todo. Da la vuelta, como un bucle.
 * Lo que mira son los canales que `mandan`: así las partes de una mezcla cambian igual que ella.
 */
export function acercar(canales, cuanto, mandan = canales) {
	const [bloque, lados] = [muestras(0.05), 30];
	const cuantos = Math.ceil(canales[0].length / bloque);
	const enVuelta = (lista, i) => lista[((i % cuantos) + cuantos) % cuantos];
	const energia = new Float64Array(cuantos);
	for (const c of mandan) c.forEach((m, i) => (energia[Math.floor(i / bloque)] += m * m));
	// Los de más cerca pesan más: una campana.
	const campana = Array.from({ length: 2 * lados + 1 }, (_, k) => 1 + Math.cos((Math.PI * (k - lados)) / lados));
	const suave = energia.map((_, i) => campana.reduce((s, peso, k) => s + peso * enVuelta(energia, i + k - lados), 0));
	const media = suave.reduce((a, b) => a + b) / cuantos;
	const volumen = suave.map((e) => (media / Math.max(e, media / 1000)) ** (cuanto / 2));
	return canales.map((c) =>
		c.map((m, i) => {
			const sitio = i / bloque - 0.5;
			const b = Math.floor(sitio);
			return m * (enVuelta(volumen, b) * (b + 1 - sitio) + enVuelta(volumen, b + 1) * (sitio - b));
		})
	);
}

/**
 * Que ningún pico pase de `tope`, bajando el volumen un momento en vez de recortar la onda: así no se ensucia. Mira
 * 80 ms por delante y por detrás, para que el cambio no se note, y da la vuelta: vale para un bucle. `mandan`, como en `acercar`.
 */
export function limitar(canales, tope, mandan = canales) {
	const [bloque, lados] = [muestras(0.005), 16];
	const cuantos = Math.ceil(canales[0].length / bloque);
	const enVuelta = (lista, i) => lista[((i % cuantos) + cuantos) % cuantos];
	const cerca = (i, lista, n) => Array.from({ length: 2 * n + 1 }, (_, k) => enVuelta(lista, i + k - n));
	const permitido = Array.from({ length: cuantos }, (_, b) => {
		let mayor = 1e-9;
		for (const c of mandan) {
			for (let i = b * bloque; i < Math.min((b + 1) * bloque, c.length); i++) mayor = Math.max(mayor, Math.abs(c[i]));
		}
		return Math.min(1, tope / mayor);
	});
	// Primero el más bajo de los de alrededor y luego la media: donde está el pico, la media nunca pasa de lo permitido.
	const bajo = permitido.map((_, i) => Math.min(...cerca(i, permitido, lados)));
	const suave = bajo.map((_, i) => cerca(i, bajo, lados - 1).reduce((a, b) => a + b) / (2 * lados - 1));
	return canales.map((c) =>
		c.map((m, i) => {
			const sitio = i / bloque - 0.5;
			const b = Math.floor(sitio);
			return m * (enVuelta(suave, b) * (b + 1 - sitio) + enVuelta(suave, b + 1) * (sitio - b));
		})
	);
}

// --- Filtros ------------------------------------------------------------------------------------------------------

/** Las cuentas de cada filtro (el «Audio EQ Cookbook» de Robert Bristow-Johnson). */
const FILTROS = {
	/** Deja pasar lo grave. */
	graves: (cos) => [(1 - cos) / 2, 1 - cos, (1 - cos) / 2],
	/** Deja pasar lo agudo. */
	agudos: (cos) => [(1 + cos) / 2, -(1 + cos), (1 + cos) / 2],
	/** Deja pasar lo que hay alrededor de la frecuencia. */
	banda: (_, alfa) => [alfa, 0, -alfa]
};

/**
 * Filtra un sonido. `q` dice lo estrecha que es la banda. En uno `circular` se dan dos vueltas y vale la segunda: la
 * primera deja el filtro como si llevara sonando desde siempre.
 */
export function filtrar(sonido, cual, frecuencia, { q = Math.SQRT1_2, circular = false } = {}) {
	const w = (2 * Math.PI * Math.min(frecuencia, RITMO * 0.49)) / RITMO;
	const alfa = Math.sin(w) / (2 * q);
	const a0 = 1 + alfa;
	const [b0, b1, b2] = FILTROS[cual](Math.cos(w), alfa).map((b) => b / a0);
	const a1 = (-2 * Math.cos(w)) / a0;
	const a2 = (1 - alfa) / a0;
	const salida = new Float64Array(sonido.length);
	let [x1, x2, y1, y2] = [0, 0, 0, 0];
	for (let vuelta = circular ? 0 : 1; vuelta < 2; vuelta++) {
		for (let i = 0; i < sonido.length; i++) {
			const x = sonido[i];
			const y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
			x2 = x1;
			x1 = x;
			y2 = y1;
			y1 = y;
			salida[i] = y;
		}
	}
	return salida;
}

/** Entre dos frecuencias. */
export const entreFrecuencias = (sonido, desde, hasta, opciones) =>
	filtrar(filtrar(sonido, 'agudos', desde, opciones), 'graves', hasta, opciones);

/** Una banda que se mueve: `frecuencia(t)`. Para el aire de una puerta o algo que se arrastra. */
export function barrer(sonido, frecuencia, q) {
	const salida = new Float64Array(sonido.length);
	let [s1, s2] = [0, 0];
	for (let i = 0; i < sonido.length; i++) {
		const g = Math.tan((Math.PI * frecuencia(i / RITMO)) / RITMO);
		const alta = (sonido[i] - (1 / q + g) * s1 - s2) / (1 + g / q + g * g);
		const media = g * alta + s1;
		const baja = g * media + s2;
		s1 = g * alta + media;
		s2 = g * media + baja;
		salida[i] = media / q;
	}
	return salida;
}

// --- Piezas que resuenan ------------------------------------------------------------------------------------------

/**
 * Lo que contesta una pieza al empujarla. Cada `modo` es una de las formas en que vibra: `[hercios, volumen, cola]`,
 * con la cola en segundos hasta apagarse. Las notas de un trozo de metal no guardan relación entre sí: por eso suena
 * a metal y no a flauta.
 */
export function resonar(empuje, modos, cola = 0) {
	const salida = new Float64Array(empuje.length + muestras(cola));
	for (const [hercios, volumen, dura] of modos) {
		if (hercios > RITMO * 0.45) continue;
		const r = Math.exp(-6.9078 / (dura * RITMO));
		const w = (2 * Math.PI * hercios) / RITMO;
		const [a, b] = [2 * r * Math.cos(w), -r * r];
		const entrada = volumen * Math.sin(w);
		let [y1, y2] = [0, 0];
		for (let i = 0; i < salida.length; i++) {
			const y = (i < empuje.length ? empuje[i] * entrada : 0) + a * y1 + b * y2;
			// Sin `[y2, y1] = [y1, y]`: aquí crearía una lista por muestra, y son millones.
			y2 = y1;
			y1 = y;
			salida[i] += y;
		}
	}
	return salida;
}

/**
 * Un golpe en una pieza. `blando` es lo que dura el contacto, en milisegundos: 0,1 es acero con acero y 2, una goma.
 * Cuanto más blando, menos agudos salen, igual que de verdad. `roce` le suma el chasquido del choque.
 */
export function golpear(azar, modos, { blando = 0.12, roce = 0, tono = 4000, varia = 0.03 } = {}) {
	const n = Math.max(2, muestras(blando / 1000));
	const empuje = Float64Array.from({ length: n }, (_, i) => Math.sin((Math.PI * (i + 0.5)) / n));
	const total = empuje.reduce((a, b) => a + b);
	const suyos = modos.map(([f, v, c]) => [azar.cerca(f, varia), azar.cerca(v, varia * 6), c]);
	const largo = Math.max(...modos.map(([, , cola]) => cola)) * 1.1;
	const salida = resonar(empuje.map((e) => e / total), suyos, largo);
	if (roce > 0) {
		const choque = filtrar(ruido(azar, 0.012), 'banda', tono, { q: 0.7 });
		const forma = golpeSeco(0.0002, 0.006);
		choque.forEach((m, i) => (salida[i] += m * roce * forma(i / RITMO)));
	}
	return salida;
}

/** Los modos de una pieza: su nota más grave por cada una de estas proporciones, cada vez más flojos y cortos. */
export const modosDe = (base, proporciones, volumen, cola, { baja = 0.7, apaga = 0.6 } = {}) =>
	proporciones.map((p) => [base * p, volumen * p ** -baja, cola * p ** -apaga]);

/** Un plato redondo de metal: una moneda, una tapa. */
export const DISCO = [1, 1.73, 2.33, 3.91, 4.11, 6.3];
/** Una barra suelta: una pletina, un pasador. */
export const BARRA = [1, 2.76, 5.4, 8.93];
/** Una copa: una campanilla, un gong. */
export const COPA = [1, 2.83, 5.42, 8.77];

/** Cada nota de una campana son dos casi iguales, porque nunca es redonda del todo: por eso late y parece viva. */
export const latiendo = (modos, desvio) =>
	modos.flatMap(([f, v, c]) => [
		[f, v * 0.6, c],
		[f * (1 + desvio), v * 0.4, c * 0.9]
	]);

/**
 * Algo que se arrastra a tirones: una bisagra, una llave oxidada. Da empujones a `ritmo(t)` por segundo, cada uno a
 * destiempo y con otra fuerza, que luego hacen vibrar la pieza (`resonar`).
 */
export function tirones(azar, segundos, ritmo, desorden = 0.2) {
	const salida = vacio(segundos);
	for (let t = 0; t < segundos; t += azar.cerca(1 / ritmo(t), desorden)) {
		const donde = muestras(t);
		const fuerza = azar.entre(0.4, 1);
		for (let i = 0; i < 6 && donde + i < salida.length; i++) salida[donde + i] += fuerza * (1 - i / 6);
	}
	return salida;
}

// --- El sitio -----------------------------------------------------------------------------------------------------

/** Las paredes cerca: tres ecos tan seguidos que no se distinguen del golpe, y le quitan lo de laboratorio. */
export function enUnaMesa(sonido, volumen = 0.16) {
	const salida = Float64Array.from({ length: sonido.length }, (_, i) => sonido[i]);
	const apagado = filtrar(sonido, 'graves', 2800);
	for (const [retraso, cuanto] of [[0.0031, 1], [0.0073, 0.7], [0.0127, 0.45]]) {
		const n = muestras(retraso);
		for (let i = n; i < salida.length; i++) salida[i] += apagado[i - n] * cuanto * volumen;
	}
	return salida;
}

/** Las primas entre sí, para que los ecos no caigan juntos. */
const VUELTAS = [1557, 1789, 2137, 2473, 2801, 3271, 3677, 4051];

/**
 * El eco de un sitio, en dos canales. `cola` es lo que tarda en apagarse y `brillo`, hasta dónde llegan sus agudos.
 * Solo devuelve el eco. En un bucle (`circular`) da varias vueltas antes de quedarse con una.
 */
export function eco(sonido, { cola, brillo, circular = false }) {
	const lineas = VUELTAS.map((n) => new Float64Array(n));
	const vuelve = VUELTAS.map((n) => 10 ** ((-3 * n) / RITMO / cola));
	const pasa = 1 - Math.exp((-2 * Math.PI * brillo) / RITMO);
	const memoria = new Float64Array(8);
	const [izquierda, derecha] = [new Float64Array(sonido.length), new Float64Array(sonido.length)];
	const salen = new Float64Array(8);
	for (let vuelta = circular ? 0 : 1; vuelta < 2; vuelta++) {
		for (let i = 0; i < sonido.length; i++) {
			const reloj = i + vuelta * sonido.length;
			let suma = 0;
			for (let k = 0; k < 8; k++) {
				memoria[k] += pasa * (lineas[k][reloj % VUELTAS[k]] - memoria[k]);
				salen[k] = memoria[k] * vuelve[k];
				suma += salen[k];
			}
			// Cada línea recibe lo de las demás menos lo suyo: reparte la energía sin crearla (Householder).
			for (let k = 0; k < 8; k++) lineas[k][reloj % VUELTAS[k]] = sonido[i] + salen[k] - suma / 4;
			izquierda[i] = (salen[0] + salen[2] - salen[4] + salen[6]) / 2;
			derecha[i] = (salen[1] - salen[3] + salen[5] + salen[7]) / 2;
		}
	}
	return [izquierda, derecha];
}

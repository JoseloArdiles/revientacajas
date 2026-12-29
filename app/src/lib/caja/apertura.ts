// La apertura de una caja (ART-S01, S01b y S02): fotogramas sueltos pintados en un <canvas> (plan 5.7.4). La completa
// de la caja fuerte tiene 24, y la corta, los suyos: 12. La hucha, que solo se abre con la corta, 16. La del distrito,
// 24, y su corta, 12 de esos mismos.
//
// Al entrar en la caja se descargan y se descodifican todos los fotogramas como `ImageBitmap`, para
// que estén listos antes de 1300 ms tras pulsar «Girar la manivela» (6.12.3). Después se pintan
// según un reloj: hoy el de la página; con sonido, el del `AudioContext`, para ir con la bisagra.
// Al terminar se liberan (`ImageBitmap.close()`): los 24 fotogramas a 2x ocupan unos 105 MiB.
//
// Los fotogramas son solo la puerta. Lo demás (el dial, la cerca, los pestillos, la luz, el
// sello y las monedas) son dibujos, y lo que marca cuándo le toca a cada uno es la **partitura**.
//
// La carpeta se llama `caja/` y no `boveda/`: el canon quita «bóveda» también del código (K73).

import type { ClaseCaja } from '#lib/nucleo/motor.ts';

export type Modo = 'noche' | 'dia';
export type Escala = '1x' | '2x';
export type Formato = 'avif' | 'webp';

/** Lo que escribe `arte/scripts/convertir.py` en `manifiesto.json`. */
export interface Manifiesto {
	receta: string;
	blender: string;
	recursos: Record<string, Recurso>;
}

export interface Anclaje {
	x: number;
	y: number;
	r?: number;
	fondo?: number;
}

export interface Recurso {
	tipo: 'fijo' | 'secuencia';
	tam_2x: [number, number];
	tam_1x: [number, number];
	fotogramas?: number;
	fps?: number;
	/** En píxeles de la imagen a 2x (`anclajes_base`). `fondo`, lo lejos que está de la cámara. */
	anclajes?: Record<string, Anclaje>;
	anclajes_base?: [number, number];
	/**
	 * La parte de la imagen que traen los fotogramas, si no la traen entera: [x0, y0, x1, y1], a 2x. Lo de alrededor no
	 * cambia al abrirse y lo pone la capa frontal, que se queda debajo.
	 */
	recorte?: [number, number, number, number];
	/** Lo que ha girado la puerta en cada fotograma. */
	grados?: number[];
	modos: Record<Modo, Record<Escala, Record<Formato, { archivos: string[]; bytes: number }>>>;
}

export async function cargarManifiesto(base: string, senal?: AbortSignal): Promise<Manifiesto> {
	const r = await fetch(`${base}/manifiesto.json`, { signal: senal });
	if (!r.ok) throw new Error(`No se ha podido leer ${base}/manifiesto.json (${r.status})`);
	return (await r.json()) as Manifiesto;
}

/**
 * La regla de 5.7.4: 2x solo con pantalla densa (1,5 o más) y 4 GB de memoria o más. Si el
 * navegador no dice cuánta memoria tiene (Firefox y Safari no lo dicen), cuenta la pantalla.
 */
export function elegirEscala(): Escala {
	const memoria = (navigator as Navigator & { deviceMemory?: number }).deviceMemory;
	const densa = (globalThis.devicePixelRatio ?? 1) >= 1.5;
	return densa && (memoria === undefined || memoria >= 4) ? '2x' : '1x';
}

/** Las direcciones de los fotogramas de un modo, una escala y un formato. */
export function urls(base: string, recurso: Recurso, modo: Modo, escala: Escala, formato: Formato) {
	return recurso.modos[modo][escala][formato].archivos.map((a) => `${base}/${a}`);
}

export interface Preparados {
	mapas: ImageBitmap[];
	formato: Formato;
	bytes: number;
	/** Desde que se empieza a preparar hasta tener los archivos descargados. */
	msDescarga: number;
	/** Desde que se empieza a preparar hasta tenerlos todos descodificados. */
	msListos: number;
}

async function descargarYDescodificar(lista: string[], senal?: AbortSignal) {
	let bytes = 0;
	let ultimaDescarga = 0;
	const inicio = performance.now();
	// Todo a la vez: cada fotograma se descodifica en cuanto llega. `priority: 'low'` para no
	// quitarle red a lo que el jugador está usando (Chromium lo respeta; los demás lo ignoran).
	const mapas = await Promise.all(
		lista.map(async (url) => {
			const r = await fetch(url, { signal: senal, priority: 'low' } as RequestInit);
			if (!r.ok) throw new Error(`${url}: ${r.status}`);
			const blob = await r.blob();
			bytes += blob.size;
			ultimaDescarga = Math.max(ultimaDescarga, performance.now() - inicio);
			return createImageBitmap(blob);
		})
	);
	return { mapas, bytes, msDescarga: ultimaDescarga };
}

/**
 * Descarga y descodifica los fotogramas. Prueba primero AVIF; si el navegador no sabe
 * descodificarlo, usa el WebP de respaldo.
 */
export async function preparar(
	base: string,
	recurso: Recurso,
	modo: Modo,
	escala: Escala,
	formato: Formato | 'auto' = 'auto',
	/** Los fotogramas que hacen falta, contados desde 1. Sin decir nada, todos. */
	cuales?: readonly number[],
	senal?: AbortSignal
): Promise<Preparados> {
	const inicio = performance.now();
	const intentos: Formato[] = formato === 'auto' ? ['avif', 'webp'] : [formato];
	let ultimoError: unknown;
	for (const f of intentos) {
		try {
			const todos = urls(base, recurso, modo, escala, f);
			const lista = cuales?.map((n) => todos[n - 1]!) ?? todos;
			const { mapas, bytes, msDescarga } = await descargarYDescodificar(lista, senal);
			return { mapas, formato: f, bytes, msDescarga, msListos: performance.now() - inicio };
		} catch (e) {
			if (senal?.aborted) throw e;
			ultimoError = e;
		}
	}
	throw ultimoError;
}

export function liberar(mapas: ImageBitmap[]) {
	for (const m of mapas) m.close();
	mapas.length = 0;
}

export function pintar(lienzo: HTMLCanvasElement, mapa: ImageBitmap) {
	const ctx = lienzo.getContext('2d');
	if (!ctx) return;
	ctx.clearRect(0, 0, lienzo.width, lienzo.height);
	ctx.drawImage(mapa, 0, 0, lienzo.width, lienzo.height);
}

/** Cómo fue una reproducción: para comprobar que es fluida (ningún fotograma saltado). */
export interface Reproduccion {
	/** Fotogramas de la secuencia que llegaron a pintarse, en orden (desde 0). */
	pintados: number[];
	/** Fotogramas de la secuencia que no se llegaron a pintar porque el reloj corrió más. */
	saltados: number;
	/** El hueco más largo entre dos `requestAnimationFrame`, en ms. */
	peorHuecoMs: number;
	/** Todos los huecos entre `requestAnimationFrame`, en ms (para ver dónde se atasca). */
	huecosMs: number[];
	duracionMs: number;
	/** Lo que tendría que durar: (fotogramas − 1) / fps. */
	esperadoMs: number;
	/** `true` si se saltó la animación (clic, Espacio, Escape...). */
	saltada: boolean;
}

/**
 * Pinta los fotogramas `0 .. hasta - 1` según el reloj (en ms). Devuelve una promesa que se
 * cumple al pintar el último y una función para saltar al final en cualquier momento.
 */
export function reproducir(
	lienzo: HTMLCanvasElement,
	mapas: ImageBitmap[],
	fps: number,
	opciones: { hasta?: number; reloj?: () => number; alPintar?: (i: number) => void } = {}
): { terminada: Promise<Reproduccion>; saltar: () => void } {
	const hasta = Math.min(opciones.hasta ?? mapas.length, mapas.length);
	const reloj = opciones.reloj ?? (() => performance.now());
	const pintados: number[] = [];
	const huecos: number[] = [];
	let peorHueco = 0;
	let anterior = -1;
	let pedido = 0;
	let acabada = false;
	let fin: (r: Reproduccion) => void = () => {};
	const terminada = new Promise<Reproduccion>((r) => (fin = r));
	const inicio = reloj();
	let ultimoTic = inicio;

	const terminar = (saltada: boolean) => {
		if (acabada) return;
		acabada = true;
		cancelAnimationFrame(pedido);
		const ultimo = hasta - 1;
		if (anterior !== ultimo) {
			pintar(lienzo, mapas[ultimo]!);
			pintados.push(ultimo);
			opciones.alPintar?.(ultimo);
		}
		const vistos = new Set(pintados);
		let saltados = 0;
		for (let i = 0; i < hasta; i++) if (!vistos.has(i)) saltados++;
		fin({
			pintados,
			saltados: saltada ? 0 : saltados,
			peorHuecoMs: peorHueco,
			huecosMs: huecos,
			duracionMs: reloj() - inicio,
			esperadoMs: ((hasta - 1) * 1000) / fps,
			saltada
		});
	};

	const paso = () => {
		const ahora = reloj();
		if (ahora > inicio) huecos.push(Math.round((ahora - ultimoTic) * 10) / 10);
		peorHueco = Math.max(peorHueco, ahora - ultimoTic);
		ultimoTic = ahora;
		const i = Math.min(hasta - 1, Math.floor(((ahora - inicio) * fps) / 1000));
		if (i !== anterior) {
			pintar(lienzo, mapas[i]!);
			pintados.push(i);
			anterior = i;
			opciones.alPintar?.(i);
		}
		if (i < hasta - 1) pedido = requestAnimationFrame(paso);
		else terminar(false);
	};
	// El fotograma 01 se pinta ya, en este mismo tic: así el dial SVG se cambia por el 3D sin hueco.
	paso();

	return {
		terminada,
		saltar: () => terminar(true)
	};
}

// ----------------------------------------------------------------------------------------------------
// Qué caja se ve
// ----------------------------------------------------------------------------------------------------

/**
 * Las que se ven abrirse. De las tres cajas hay render, y un dibujo por si no llegan los fotogramas
 * (`CajaDibujada.svelte`). La cámara del Banco Central es la puerta redonda de la portada (`PuertaCamara.svelte`).
 */
export type TipoDeCaja = 'hucha' | 'caja-fuerte' | 'distrito' | 'camara';

/** Dónde está el render de cada caja y cómo se llama su capa frontal, la que se ve cerrada y sin dial. */
export const RENDERS: Partial<Record<TipoDeCaja, { base: string; frontal: string }>> = {
	hucha: { base: '/arte/hucha', frontal: 'comun_hucha-frontal' },
	'caja-fuerte': { base: '/arte/caja-fuerte', frontal: 'comun_caja-fuerte-frontal' },
	distrito: { base: '/arte/caja-distrito', frontal: 'comun_caja-distrito-frontal' }
};

/**
 * La que toca a cada clase de caja del juego. En el golpe del día no hay ninguna: se abre una caja fuerte. La cámara no
 * es de ninguna clase: se abre con la última de las fases que le hacen falta, y lo dice el evento.
 */
export function tipoDeCaja(clase: ClaseCaja | undefined): TipoDeCaja {
	if (clase === 'Taquilla' || clase === 'Hucha') return 'hucha';
	return clase === 'Distrito' ? 'distrito' : 'caja-fuerte';
}

export const NOMBRES_DE_CAJA: Record<TipoDeCaja, string> = {
	hucha: 'La hucha',
	'caja-fuerte': 'La caja fuerte',
	distrito: 'La caja del distrito',
	camara: 'La cámara del Banco Central'
};

// ----------------------------------------------------------------------------------------------------
// La partitura (plan 5.7.4)
// ----------------------------------------------------------------------------------------------------

/** La completa es de la caja del distrito y de la cámara del Banco Central; las demás cajas, la corta. */
export type Version = 'completa' | 'corta';

/**
 * Lo que pasa al abrirse una caja, en su orden: el dial gira hasta el cero, la cerca cae en las muescas, los
 * pestillos se retiran uno a uno, la puerta se abre y sale la luz, el Escribano pone su sello y se ve el botín.
 */
export const COMPASES = ['dial', 'cerca', 'pestillos', 'puerta', 'sello', 'botin'] as const;
export type Compas = (typeof COMPASES)[number];

export interface Partitura {
	/** En qué milisegundo empieza cada cosa. La que falta es que en esta versión no está. */
	entra: Partial<Record<Compas, number>>;
	/** Lo que dura en total: lo mismo que su paso en `director/puesta.ts`. */
	dura: number;
	/** Los fotogramas de la puerta: cómo se llaman en el manifiesto, cuántos son y a cuántos por segundo se pintan. */
	secuencia: string;
	fotogramas: number;
	fps: number;
	/** Si no se usan todos los de la secuencia, cuáles, contados desde 1. */
	elegidos?: readonly number[];
	/** Los pestillos de la puerta y lo que tarda en retirarse uno detrás de otro, en milisegundos. */
	cuantosPestillos: number;
	entrePestillos: number;
}

export const PARTITURAS: Record<Version, Partitura> = {
	completa: {
		entra: { dial: 0, cerca: 400, pestillos: 700, puerta: 1300, sello: 1900, botin: 2100 },
		dura: 2600,
		secuencia: 'comun_caja-fuerte-apertura',
		fotogramas: 24,
		fps: 30,
		cuantosPestillos: 3,
		entrePestillos: 120
	},
	// Tiene su propia secuencia: la puerta se abre lo mismo que en la completa, pero en los 400 ms que quedan.
	corta: {
		entra: { dial: 0, cerca: 250, puerta: 400 },
		dura: 800,
		secuencia: 'comun_caja-fuerte-apertura-corta',
		fotogramas: 12,
		fps: 30,
		cuantosPestillos: 3,
		entrePestillos: 0
	}
};

/**
 * La cámara tiene quince pestillos, uno por cada parada de la línea, y en ellos está todo lo que se ha hecho: se llevan
 * casi un segundo. Dura lo mismo que las demás, así que el dial va más deprisa y no hay sello.
 */
const DE_LA_CAMARA: Record<Version, Partitura> = {
	completa: {
		entra: { dial: 0, cerca: 300, pestillos: 400, puerta: 1400, botin: 2100 },
		dura: 2600,
		secuencia: '',
		fotogramas: 0,
		fps: 30,
		cuantosPestillos: 15,
		entrePestillos: 60
	},
	corta: {
		entra: { dial: 0, cerca: 250, pestillos: 250, puerta: 400 },
		dura: 800,
		secuencia: '',
		fotogramas: 0,
		fps: 30,
		cuantosPestillos: 15,
		entrePestillos: 5
	}
};

/** La hucha tiene una sola secuencia. La completa solo se ve en `/dev/apertura`: la misma, a la mitad de velocidad. */
const DE_LA_HUCHA: Record<Version, Partitura> = {
	completa: { ...PARTITURAS.completa, secuencia: 'comun_hucha-apertura', fotogramas: 16, fps: 20 },
	corta: { ...PARTITURAS.corta, secuencia: 'comun_hucha-apertura', fotogramas: 16, fps: 40 }
};

/**
 * La del distrito se abre casi siempre con la completa. La corta solo se ve con el ajuste «Siempre corta», así que no
 * tiene fotogramas propios: son los doce de la completa que más se parecen a los de la corta de la caja fuerte.
 */
const DE_LA_DEL_DISTRITO: Record<Version, Partitura> = {
	completa: { ...PARTITURAS.completa, secuencia: 'comun_caja-distrito-apertura' },
	corta: {
		...PARTITURAS.corta,
		secuencia: 'comun_caja-distrito-apertura',
		elegidos: [1, 4, 7, 8, 10, 11, 13, 15, 17, 19, 22, 24]
	}
};

const DE_CADA_CAJA: Partial<Record<TipoDeCaja, Record<Version, Partitura>>> = {
	hucha: DE_LA_HUCHA,
	distrito: DE_LA_DEL_DISTRITO,
	camara: DE_LA_CAMARA
};

export const partituraDe = (tipo: TipoDeCaja, version: Version): Partitura =>
	(DE_CADA_CAJA[tipo] ?? PARTITURAS)[version];

/**
 * Sigue una partitura: avisa al entrar cada compás y, al acabar, cumple `terminada` (`true` si se ha saltado).
 * Al saltarla no avisa de los que faltan: quien la usa lo pone todo como queda al final, sin animarlo.
 */
export function seguirPartitura(
	{ entra, dura }: Partitura,
	alEntrar: (compas: Compas) => void,
	reloj: () => number = () => performance.now()
): { terminada: Promise<boolean>; saltar: () => void } {
	const porEntrar = COMPASES.flatMap((compas) => {
		const cuando = entra[compas];
		return cuando === undefined ? [] : [{ compas, cuando }];
	});
	const inicio = reloj();
	let pedido = 0;
	let acabada = false;
	let fin: (saltada: boolean) => void = () => {};
	const terminada = new Promise<boolean>((r) => (fin = r));
	const terminar = (saltada: boolean) => {
		if (acabada) return;
		acabada = true;
		cancelAnimationFrame(pedido);
		fin(saltada);
	};
	const paso = () => {
		const van = reloj() - inicio;
		// Si el equipo se atasca, en un mismo tic pueden entrar varios: todos avisan, y en su orden.
		while (!acabada && porEntrar[0] && porEntrar[0].cuando <= van) alEntrar(porEntrar.shift()!.compas);
		if (acabada) return;
		if (van >= dura) terminar(false);
		else pedido = requestAnimationFrame(paso);
	};
	paso();
	return { terminada, saltar: () => terminar(true) };
}

type Tecla = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'altKey' | 'metaKey'>;

/** ¿Con esta tecla se salta la animación? Con cualquiera, menos Tab y los atajos del navegador. */
export const saltaCon = ({ key, ctrlKey, altKey, metaKey }: Tecla): boolean =>
	!ctrlKey &&
	!altKey &&
	!metaKey &&
	!['Shift', 'Control', 'Alt', 'AltGraph', 'Meta', 'CapsLock', 'Tab'].includes(key);

// La apertura de una caja (ART-S01): 24 fotogramas sueltos pintados en un <canvas> (plan 5.7.4).
//
// Al entrar en la caja se descargan y se descodifican todos los fotogramas como `ImageBitmap`, para
// que estén listos antes de 1300 ms tras pulsar «Girar la manivela» (6.12.3). Después se pintan
// según un reloj: hoy el de la página; con sonido, el del `AudioContext`, para ir con la bisagra.
// Al terminar se liberan (`ImageBitmap.close()`): 24 fotogramas a 2x ocupan unos 105 MiB.
//
// La carpeta se llama `caja/` y no `boveda/`: el canon quita «bóveda» también del código (K73).

export type Modo = 'noche' | 'dia';
export type Escala = '1x' | '2x';
export type Formato = 'avif' | 'webp';

/** Lo que escribe `arte/scripts/convertir.py` en `manifiesto.json`. */
export interface Manifiesto {
	receta: string;
	blender: string;
	recursos: Record<string, Recurso>;
}

export interface Recurso {
	tipo: 'fijo' | 'secuencia';
	tam_2x: [number, number];
	tam_1x: [number, number];
	fotogramas?: number;
	fps?: number;
	/** En píxeles de la imagen a 2x (`anclajes_base`). */
	anclajes?: Record<string, { x: number; y: number; r?: number }>;
	anclajes_base?: [number, number];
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
	hasta?: number,
	senal?: AbortSignal
): Promise<Preparados> {
	const inicio = performance.now();
	const n = hasta ?? recurso.fotogramas ?? 1;
	const intentos: Formato[] = formato === 'auto' ? ['avif', 'webp'] : [formato];
	let ultimoError: unknown;
	for (const f of intentos) {
		try {
			const lista = urls(base, recurso, modo, escala, f).slice(0, n);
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

// Service worker de la web (plan maestro 6.11.1, tabla «Service worker»; spike S7).
//
// El de SvelteKit, sin Workbox. En H1 no se registra en la compilación de publicación: solo con la
// bandera VITE_SERVICE_WORKER=si (lo decide `lib/sin-conexion.ts`). Llega de verdad en H2 (AP19).
//
// | Recurso                                                   | Estrategia                          |
// |-----------------------------------------------------------|-------------------------------------|
// | Interfaz (`/_app/immutable/`), WASM, fuentes, contenido    | Precarga al instalar, por versión   |
// | y la página (`/`)                                          |                                     |
// | `/arte/`, `/audio/`, `/contenido/distritos/` (con hash)    | Caché primero; si falta, red y se   |
// |                                                           | guarda                              |
// | Páginas, manifiestos e `indice.json`                       | Red primero; caché si no hay red    |
// | Todo lo demás                                             | No se intercepta: va a la red       |
//
// Solo atiende una LISTA BLANCA de prefijos del mismo origen. Lo que no está en ella (y en
// particular la ruta de los datos de uso, 6.11.6) no pasa nunca por aquí. Por eso este archivo no
// nombra esa ruta.
//
// El arte de todas las paradas NO se precarga: solo se guarda lo que se visita. «Guardar el juego
// en este equipo» (descargarlo todo) es otra pieza de H2.

import { version } from '$app/env';
import { assets, immutable } from '$app/manifest';
import { self as sw } from '$app/service-worker';

/** Las rutas de `$app/manifest` son relativas a la base (aquí, la raíz): se ponen absolutas. */
const absoluta = (ruta: string) => (ruta.startsWith('/') ? ruta : `/${ruta}`);

/** Caché de la versión: la interfaz y lo de la primera pantalla. Se borra al cambiar de versión. */
const PRECARGA = `rc-precarga-${version}`;
/** Caché de los recursos con hash (arte, audio, distritos): sobrevive a las versiones. */
const RECURSOS = 'rc-recursos-v1';

/** Lo que se precarga de `static/`: lo pequeño y lo de la primera pantalla, no el arte. */
function precargarDeStatic(ruta: string): boolean {
	if (ruta === '/_headers') return false;
	if (ruta.startsWith('/arte/') || ruta.startsWith('/audio/')) return ruta.endsWith('/manifiesto.json');
	return (
		ruta === '/tema-inicial.js' ||
		(ruta.startsWith('/fuentes/') && ruta.endsWith('.woff2')) ||
		ruta.startsWith('/contenido/')
	);
}

const LISTA_PRECARGA = [
	'/',
	...immutable.map((a) => absoluta(a.path)),
	...assets.map((a) => absoluta(a.path)).filter(precargarDeStatic)
];

/** Prefijos que el service worker atiende. Todo lo demás va a la red sin pasar por aquí. */
const CACHE_PRIMERO = ['/_app/immutable/', '/arte/', '/audio/', '/contenido/distritos/', '/fuentes/'];
const RED_PRIMERO = ['/contenido/', '/tema-inicial.js'];

sw.addEventListener('install', (evento) => {
	evento.waitUntil(
		(async () => {
			const cache = await caches.open(PRECARGA);
			// `reload`: que la precarga no se quede con una copia vieja de la caché HTTP.
			await cache.addAll(LISTA_PRECARGA.map((ruta) => new Request(ruta, { cache: 'reload' })));
			await sw.skipWaiting();
		})()
	);
});

sw.addEventListener('activate', (evento) => {
	evento.waitUntil(
		(async () => {
			// Las precargas de versiones viejas se borran; la de recursos con hash se queda.
			for (const nombre of await caches.keys()) {
				if (nombre.startsWith('rc-') && nombre !== PRECARGA && nombre !== RECURSOS) {
					await caches.delete(nombre);
				}
			}
			await sw.clients.claim();
		})()
	);
});

sw.addEventListener('fetch', (evento) => {
	const peticion = evento.request;
	if (peticion.method !== 'GET') return;
	const url = new URL(peticion.url);
	if (url.origin !== sw.location.origin) return;

	if (peticion.mode === 'navigate') {
		evento.respondWith(paginaConRespaldo(peticion));
		return;
	}
	const ruta = url.pathname;
	// Lo que no lleva hash en el nombre va antes: red primero. Eso incluye los manifiestos del
	// arte, aunque estén dentro de /arte/, e `indice.json`, aunque esté dentro de /contenido/.
	const sinHash =
		ruta.endsWith('/manifiesto.json') ||
		(RED_PRIMERO.some((p) => ruta.startsWith(p)) && !ruta.startsWith('/contenido/distritos/'));
	if (sinHash) {
		evento.respondWith(redPrimero(peticion));
		return;
	}
	if (CACHE_PRIMERO.some((p) => ruta.startsWith(p))) {
		evento.respondWith(cachePrimero(peticion));
	}
	// Lo demás no se intercepta.
});

/**
 * ¿Se puede guardar esta respuesta? Solo un 200 entero del mismo origen, y nunca HTML: con
 * `not_found_handling: "single-page-application"`, un archivo que no existe (un arte borrado, un
 * JSON mal escrito) responde 200 con index.html, y no se debe guardar como si fuera ese archivo.
 */
function guardable(respuesta: Response): boolean {
	const tipo = respuesta.headers.get('content-type') ?? '';
	return respuesta.status === 200 && respuesta.type === 'basic' && !tipo.startsWith('text/html');
}

/** Páginas: red primero (así llega siempre la versión nueva); sin red, la SPA precargada. */
async function paginaConRespaldo(peticion: Request): Promise<Response> {
	try {
		return await fetch(peticion);
	} catch (e) {
		const guardada = await caches.match('/', { cacheName: PRECARGA });
		if (guardada) return guardada;
		throw e;
	}
}

async function redPrimero(peticion: Request): Promise<Response> {
	try {
		const respuesta = await fetch(peticion);
		if (guardable(respuesta)) await guardar(peticion, respuesta);
		return respuesta;
	} catch (e) {
		const guardada = await caches.match(peticion, { ignoreSearch: true });
		if (guardada) return guardada;
		throw e;
	}
}

/** Guarda una copia. Si no se puede (sin espacio, por ejemplo), se sigue sin ella: la respuesta ya ha llegado. */
async function guardar(peticion: Request, respuesta: Response): Promise<void> {
	try {
		const cache = await caches.open(cacheDe(peticion));
		await cache.put(peticion.url, respuesta.clone());
	} catch (e) {
		console.warn('No se ha podido guardar una copia de', peticion.url, e);
	}
}

/** La precarga para lo que se precarga; la de recursos para lo que se guarda al pasar. */
function cacheDe(peticion: Request): string {
	const ruta = new URL(peticion.url).pathname;
	return LISTA_PRECARGA.includes(ruta) ? PRECARGA : RECURSOS;
}

async function cachePrimero(peticion: Request): Promise<Response> {
	const rango = peticion.headers.get('range');
	let guardada = await caches.match(peticion.url);
	if (!guardada) {
		// Sin copia: a la red. Si es un trozo de un audio, se pide el archivo entero para guardarlo.
		const respuesta = await fetch(rango ? peticion.url : peticion);
		if (!guardable(respuesta)) return respuesta;
		await guardar(peticion, respuesta);
		guardada = respuesta;
	}
	return rango ? trozo(guardada, rango) : guardada;
}

/**
 * Un `<audio>` pide los archivos por trozos (`Range: bytes=0-`). Safari no reproduce un audio si
 * le llega un 200 entero en vez de un 206: aquí se corta el trozo de la copia guardada.
 */
async function trozo(entera: Response, rango: string): Promise<Response> {
	const datos = await entera.blob();
	const m = /^bytes=(\d*)-(\d*)$/.exec(rango.trim());
	if (!m || (m[1] === '' && m[2] === '')) {
		return new Response(null, { status: 416, headers: { 'Content-Range': `bytes */${datos.size}` } });
	}
	let inicio: number;
	let fin: number;
	if (m[1] === '') {
		// «bytes=-N»: los N últimos.
		inicio = Math.max(0, datos.size - Number(m[2]));
		fin = datos.size - 1;
	} else {
		inicio = Number(m[1]);
		fin = m[2] === '' ? datos.size - 1 : Math.min(Number(m[2]), datos.size - 1);
	}
	if (inicio >= datos.size || inicio > fin) {
		return new Response(null, { status: 416, headers: { 'Content-Range': `bytes */${datos.size}` } });
	}
	const cabeceras = new Headers(entera.headers);
	cabeceras.set('Content-Range', `bytes ${inicio}-${fin}/${datos.size}`);
	cabeceras.set('Content-Length', String(fin - inicio + 1));
	return new Response(datos.slice(inicio, fin + 1), { status: 206, statusText: 'Partial Content', headers: cabeceras });
}

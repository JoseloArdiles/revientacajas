// Jugar sin conexión en la web: el service worker (plan maestro 6.11.1 y 6.5.7; spike S7).
//
// Quién lo registra:
// - La web, solo si se compiló con la bandera `VITE_SERVICE_WORKER=si`. En H1 la compilación de
//   publicación va sin ella: no hay service worker hasta H2 (AP19), así que una vuelta atrás del
//   cambio de dominio no deja a nadie atrapado con una versión vieja (6.11.5).
// - Nunca la app de escritorio: allí los archivos van en el instalador.
// - Nunca el servidor de desarrollo (`npm run dev`): recargar tiene que traer siempre lo último.
//
// Sin la bandera, se retira: si un navegador tiene registrado un service worker de una versión
// anterior, se da de baja y se borran sus cachés. Es la «versión que se retira sola» de 6.11.1.

import { esEscritorio } from './plataforma.ts';

/** ¿Esta compilación lleva el service worker? */
export const conServiceWorker = import.meta.env.VITE_SERVICE_WORKER === 'si';

/** ¿Puede haber aquí un service worker? En el escritorio y con `npm run dev`, no. */
export const cabeServiceWorker = (): boolean =>
	!import.meta.env.DEV && !esEscritorio() && 'serviceWorker' in navigator;

/** Prefijo de las cachés del service worker (ver src/service-worker/index.ts). */
const PREFIJO_CACHES = 'rc-';

/**
 * Registra el service worker o retira el que hubiera. No espera a nada: el registro va después del
 * evento `load`, para no competir con la primera pantalla.
 */
export function iniciarSinConexion(): void {
	if (!cabeServiceWorker()) return;
	if (conServiceWorker) {
		const registrar = () => {
			navigator.serviceWorker.register('/service-worker.js').catch((e: unknown) => {
				console.warn('No se pudo registrar el service worker:', e);
			});
		};
		if (document.readyState === 'complete') registrar();
		else window.addEventListener('load', registrar, { once: true });
	} else {
		retirar().catch(() => {});
	}
}

/** Da de baja cualquier service worker de este origen y borra sus cachés. */
export async function retirar(): Promise<void> {
	const registros = await navigator.serviceWorker.getRegistrations();
	if (registros.length === 0) return;
	await Promise.all(registros.map((r) => r.unregister()));
	if ('caches' in globalThis) {
		const nombres = await caches.keys();
		await Promise.all(nombres.filter((n) => n.startsWith(PREFIJO_CACHES)).map((n) => caches.delete(n)));
	}
}

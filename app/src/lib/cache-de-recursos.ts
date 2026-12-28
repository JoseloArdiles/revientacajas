// La caché del arte y del sonido (plan 6.11.1). La comparten el service worker, que guarda lo que se va pidiendo, y
// «Guardar el juego en este equipo», que lo baja todo. Aquí no puede haber nada de la página: el service worker no la ve.

/** No lleva la versión: si un archivo cambia, cambia la huella de su nombre, y los demás siguen valiendo. */
export const RECURSOS = 'rc-recursos-v1';

/**
 * ¿Se puede guardar esta respuesta? Solo un 200 entero del mismo origen, y nunca HTML: con
 * `not_found_handling: "single-page-application"`, un archivo que no existe (un arte borrado, un
 * JSON mal escrito) responde 200 con index.html, y no se debe guardar como si fuera ese archivo.
 */
export function guardable(respuesta: Response): boolean {
	const tipo = respuesta.headers.get('content-type') ?? '';
	return respuesta.status === 200 && respuesta.type === 'basic' && !tipo.startsWith('text/html');
}

/**
 * Quita de la caché lo que esta versión ya no nombra: sin esto, con cada dibujo o sonido que cambia crecería para siempre.
 * `nombrados` son las direcciones de todos los archivos de la versión. Si viniera vacío, algo ha ido mal al compilar:
 * no se quita nada.
 */
export async function limpiar(cache: Pick<Cache, 'keys' | 'delete'>, nombrados: ReadonlySet<string>): Promise<void> {
	if (nombrados.size === 0) return;
	for (const peticion of await cache.keys()) {
		if (!nombrados.has(new URL(peticion.url).pathname)) await cache.delete(peticion);
	}
}

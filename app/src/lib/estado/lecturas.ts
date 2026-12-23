// Lo que se lee también cuenta: da oficio y algunas insignias (canon d.7). Se apunta sin hacer esperar a nadie, y
// si falla no pasa nada: leer nunca se interrumpe.
import type { Lectura } from '#lib/nucleo/motor.ts';
import { juego } from './juego.svelte.ts';

/** Los enlaces de fuera que cuentan como lectura: una sección del Libro o la explicación larga de un error. */
export function enlaceLeido(e: MouseEvent): void {
	const href = e.target instanceof Element ? e.target.closest('a')?.href : undefined;
	if (!href) return;
	const codigo = /\/error_codes\/(E\d{4})\.html/.exec(href)?.[1];
	if (codigo) leido({ tipo: 'ExplicacionLarga', codigo });
	const seccion = juego.indice?.libro.find((s) => href === s.es || href === s.en);
	if (seccion) leido({ tipo: 'Libro', seccion: seccion.id });
}

export function leido(lectura: Lectura): void {
	if (!juego.abierta) return;
	void juego.jugar({ tipo: 'RegistrarLectura', lectura }).catch(console.error);
}

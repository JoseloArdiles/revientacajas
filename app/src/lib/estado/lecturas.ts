// Lo que se lee también cuenta: da oficio y algunas insignias (canon d.7). Se apunta sin hacer esperar a nadie, y
// si falla no pasa nada: leer nunca se interrumpe.
import { avisos } from '#lib/interfaz/avisos.svelte.ts';
import type { Lectura } from '#lib/nucleo/motor.ts';
import * as textos from '#lib/textos.ts';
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
	void apuntar(lectura).catch(console.error);
}

async function apuntar(lectura: Lectura): Promise<void> {
	const { eventos, vista } = await juego.jugar({ tipo: 'RegistrarLectura', lectura });
	// Con una caja a medias, las insignias las cuenta su resumen: aquí distraerían.
	if ((vista.en_juego && !vista.en_juego.abierta) || !juego.conColeccion) return;
	const ganadas = new Set(eventos.flatMap((e) => (e.tipo === 'InsigniaConseguida' ? [e.logro] : [])));
	if (ganadas.size === 0) return;
	const insignias = juego.motor.estuche().filter((i) => ganadas.has(i.id));
	const nombres = insignias.flatMap((i) => (i.texto ? [i.texto.nombre] : []));
	if (nombres.length > 0) avisos.poner({ tipo: 'insignia', titulo: textos.insigniasConseguidas(nombres), insignias });
}

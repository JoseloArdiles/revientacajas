// Lo que se lee también cuenta: da oficio y algunas insignias (canon d.7). Se apunta sin hacer esperar a nadie, y
// si falla no pasa nada: leer nunca se interrumpe.
import { avisos } from '#lib/interfaz/avisos.svelte.ts';
import type { Accion, Evento, Exploracion, Lectura } from '#lib/nucleo/motor.ts';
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
	if (juego.abierta) void apuntar({ tipo: 'RegistrarLectura', lectura }).catch(console.error);
}

/** Lo que se curiosea sin que haga falta: da insignias, y se avisa igual. */
export function explorado(exploracion: Exploracion): void {
	if (juego.abierta) void apuntar({ tipo: 'RegistrarExploracion', exploracion }).catch(console.error);
}

async function apuntar(accion: Accion): Promise<void> {
	// Recién abierta la partida, el motor puede no tener todavía la lista de insignias, y sin ella no da ninguna: la
	// daría, sin aviso, con lo siguiente que se hiciera.
	const { abierta } = juego;
	await juego.coleccion;
	if (juego.abierta !== abierta) return;
	const { eventos, vista } = await juego.jugar(accion);
	// Con una caja a medias, las insignias las cuenta su resumen: aquí distraerían.
	if (!vista.en_juego || vista.en_juego.abierta) avisarInsignias(eventos);
}

/** Con más, un telegrama no es sitio para nombrarlas: solo pasa al abrir una partida de antes de que las hubiera. */
const SE_NOMBRAN = 3;

/** Un telegrama con las insignias que se acaban de ganar fuera de una caja, y su dibujo. */
export function avisarInsignias(eventos: readonly Evento[]): void {
	const ganadas = new Set(eventos.flatMap((e) => (e.tipo === 'InsigniaConseguida' ? [e.logro] : [])));
	if (ganadas.size === 0 || !juego.conColeccion) return;
	const insignias = juego.motor.estuche().filter((i) => ganadas.has(i.id));
	const nombres = insignias.flatMap((i) => i.texto?.nombre ?? []);
	if (nombres.length === 0) return;
	avisos.poner({
		tipo: 'insignia',
		...(nombres.length > SE_NOMBRAN
			? { titulo: `${nombres.length} insignias conseguidas`, texto: 'Están todas en el estuche.' }
			: { titulo: textos.insigniasConseguidas(nombres) }),
		insignias
	});
}

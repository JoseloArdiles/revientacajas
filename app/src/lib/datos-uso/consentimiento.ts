// Si una partida comparte datos de uso, y qué se le ha preguntado (plan 4.11.8).
//
// Va en los ajustes de la partida, `rc.ajustes.v1`, y nunca en su exportación: quien importa la partida en
// otro equipo puede ser otra persona. Por defecto no se comparte nada.
import { cambiarSeccion, seccion } from '#lib/estado/documento.ts';
import type { VersionConsentimiento } from '#lib/nucleo/generado/hechos.d.ts';

/** La versión del texto que se enseña. Sube cuando se amplía lo que se comparte. */
export const CONSENTIMIENTO: VersionConsentimiento = 1;

export interface Consentimiento {
	/** Se comparte: con este texto o con uno posterior, y con la casilla de la edad marcada. */
	comparte: boolean;
	/** Toca preguntarlo: una sola vez, o una más si ahora se comparte algo que antes no. */
	preguntar: boolean;
	/** El servidor dijo que ya no recoge nada. Con la siguiente versión del juego se vuelve a mirar. */
	cerrada: boolean;
}

const SECCION = 'datos';
const EDAD = '16_o_mas_marcada';

export function leer(partida: string, juego: string): Consentimiento {
	const datos = seccion(partida, SECCION);
	const aceptado = (datos.consentimiento ?? {}) as { version?: unknown; edad?: unknown };
	const quiere = datos.compartir_uso === 'si';
	const alDia = Number(aceptado.version) >= CONSENTIMIENTO && aceptado.edad === EDAD;
	const cerrada = datos.recogida_cerrada === juego;
	const sinPreguntar = datos.pregunta !== 'respondida' && datos.pregunta !== 'descartada';
	return {
		comparte: quiere && alDia && !cerrada,
		preguntar: !cerrada && (sinPreguntar || (quiere && !alDia)),
		cerrada
	};
}

/**
 * «Compartir datos de uso», con la casilla «Tengo 16 años o más». Sin marcarla, no hace nada y devuelve
 * `false`; también si el navegador no deja guardar, porque entonces no se podría enseñar lo enviado.
 */
export function aceptar(partida: string, tieneLaEdad: boolean, hoy = new Date()): boolean {
	if (!tieneLaEdad) return false;
	const dia = hoy.toISOString().slice(0, 10);
	return cambiarSeccion(partida, SECCION, {
		compartir_uso: 'si',
		pregunta: 'respondida',
		consentimiento: { version: CONSENTIMIENTO, dia, edad: EDAD }
	});
}

/** «Ahora no», o jugar sin contestar: la pregunta no vuelve a salir. */
export function ahoraNo(partida: string, contestando = true): void {
	cambiarSeccion(partida, SECCION, {
		compartir_uso: 'no',
		pregunta: contestando ? 'respondida' : 'descartada'
	});
}

/** Apagar el ajuste. Lo que se aceptó y cuándo se conserva: es la prueba de que se preguntó. */
export function apagar(partida: string): void {
	cambiarSeccion(partida, SECCION, { compartir_uso: 'no' });
}

/** El servidor ha contestado que la recogida está cerrada. */
export function anotarCierre(partida: string, juego: string): void {
	cambiarSeccion(partida, SECCION, { recogida_cerrada: juego });
}

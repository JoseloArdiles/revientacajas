// Las cuentas de una escena (P04): qué se ve en cada paso según lo que se ha contestado.
import type { BloqueEscena, Escena } from '#lib/nucleo/motor.ts';

type De<T extends BloqueEscena['tipo']> = Extract<BloqueEscena, { tipo: T }>;

/** El tono con el que se contesta: cambia lo que dicen después, nunca lo que pasa. */
export type Tono = De<'Eleccion'>['respuestas'][number]['tono'];

export interface PasoDeEscena {
	bloque: De<'Dialogo'> | De<'Acotacion'> | De<'Eleccion'> | De<'Pregunta'>;
	/** Algo que se puede mirar de cerca mientras tanto. Es una pista del giro, y no se avisa de que lo sea. */
	detalle?: De<'Detalle'>;
}

/**
 * Los pasos de la escena. Mientras no se ha elegido un tono se cuentan con el primero: hay uno por cada
 * respuesta, así que el total no cambia.
 */
export function pasosDe({ bloques }: Escena, tono: Tono | undefined): PasoDeEscena[] {
	const eleccion = bloques.find((b) => b.tipo === 'Eleccion');
	const elegido = tono ?? eleccion?.respuestas[0]?.tono;
	const pasos: PasoDeEscena[] = [];
	for (const bloque of bloques) {
		if (bloque.tipo === 'Detalle') {
			const ultimo = pasos.at(-1);
			if (ultimo) ultimo.detalle = bloque;
		} else if (bloque.tipo === 'Dialogo') {
			if (!bloque.si || bloque.si === elegido) pasos.push({ bloque });
		} else {
			pasos.push({ bloque });
		}
	}
	return pasos;
}

/** Si el Jefe lleva los guantes puestos en el paso `cual`: hay una acotación en la que se los quita. */
export function conGuantes(pasos: readonly PasoDeEscena[], cual: number): boolean {
	return !pasos
		.slice(0, cual + 1)
		.some(({ bloque }) => bloque.tipo === 'Acotacion' && /\bse quita los guantes\b/i.test(bloque.texto));
}

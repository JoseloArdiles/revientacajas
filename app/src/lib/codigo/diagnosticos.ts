// De un diagnóstico de `rustc --error-format=json` a un subrayado en el editor (spike S4).
//
// No importa CodeMirror: el editor convierte `Subrayado` en un `Diagnostic` de `@codemirror/lint`
// ya dentro del trozo que se carga en diferido.

import { tramoAPosiciones, type Documento, type TramoRustc } from './columnas.ts';

/** Un `span` de `rustc`: además de la posición, si es el principal y su etiqueta. */
export interface TramoDiagnostico extends TramoRustc {
	is_primary: boolean;
	label: string | null;
}

/** Lo que leemos de cada línea JSON de `rustc --error-format=json`. */
export interface DiagnosticoRustc {
	message: string;
	level: string;
	code: { code: string } | null;
	spans: TramoDiagnostico[];
	children: { message: string; level: string }[];
}

/** Gravedad en el vocabulario de `@codemirror/lint`. */
export type Gravedad = 'error' | 'warning' | 'info' | 'hint';

/** Un subrayado listo para el editor: posiciones en unidades UTF-16 y el texto que lo explica. */
export interface Subrayado {
	desde: number;
	hasta: number;
	gravedad: Gravedad;
	mensaje: string;
}

/**
 * `rustc` dice `error`, `warning`, `note`, `help` o `failure-note`. En el juego, un aviso es una
 * «nota al margen» (CMP-15 del plan) y las notas y ayudas no subrayan nada por sí solas.
 */
function gravedad(nivel: string): Gravedad {
	if (nivel === 'error' || nivel.startsWith('error')) return 'error';
	if (nivel === 'warning') return 'warning';
	return 'info';
}

/**
 * Convierte un diagnóstico de `rustc` en subrayados. Solo se subrayan los tramos principales
 * (`is_primary`); los secundarios («el valor se movió aquí») los usará la ficha del Escribano.
 * Los diagnósticos sin tramos («aborting due to 1 previous error») no subrayan nada.
 */
export function subrayadosDeRustc(documento: Documento, diagnostico: DiagnosticoRustc): Subrayado[] {
	const codigo = diagnostico.code ? `[${diagnostico.code.code}] ` : '';
	const notas = diagnostico.children
		.filter((hijo) => hijo.message)
		.map((hijo) => `\n${hijo.level}: ${hijo.message}`)
		.join('');
	return diagnostico.spans
		.filter((tramo) => tramo.is_primary)
		.map((tramo) => {
			const { desde, hasta } = tramoAPosiciones(documento, tramo);
			const etiqueta = tramo.label ? ` (${tramo.label})` : '';
			return {
				desde,
				hasta,
				gravedad: gravedad(diagnostico.level),
				mensaje: `${codigo}${diagnostico.message}${etiqueta}${notas}`
			};
		});
}

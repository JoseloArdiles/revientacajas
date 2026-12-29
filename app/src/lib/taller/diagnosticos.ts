// Lo que dice `rustc` en el taller, en las formas que ya saben enseñar el editor y la ficha del Escribano.
import type { DiagnosticoRustc } from '#lib/codigo/diagnosticos.ts';
import type { ErrorRustc } from '#lib/nucleo/motor.ts';
import type { Diagnostico } from '#lib/taller.ts';

export const PRINCIPAL = 'src/main.rs';

export const esError = ({ nivel }: Diagnostico): boolean => nivel.startsWith('error');

/** Los errores que se cuentan. El «aborting due to…» del final, sin línea, solo si no hay otro. */
export function errores(diagnosticos: readonly Diagnostico[]): Diagnostico[] {
	const todos = diagnosticos.filter(esError);
	const conLinea = todos.filter((d) => d.linea !== null);
	return conLinea.length > 0 ? conLinea : todos;
}

export const notas = (diagnosticos: readonly Diagnostico[]): Diagnostico[] =>
	diagnosticos.filter((d) => d.nivel === 'warning' && d.linea !== null);

/** Qué dice, en español si el Escribano lo sabe. */
export const enLlano = (d: Diagnostico): string =>
	d.partes?.find((p) => p.clase === 'Mensaje')?.traduccion ?? d.mensaje;

/** Para la ficha del Escribano. */
export const comoError = (d: Diagnostico): ErrorRustc => ({
	codigo: d.codigo ?? '',
	linea: d.linea ?? 1,
	texto: d.texto,
	partes: d.partes
});

/** Los subrayados de un archivo. Lo que no dice dónde está no se puede subrayar. */
export function paraElEditor(diagnosticos: readonly Diagnostico[], ruta: string): DiagnosticoRustc[] {
	return diagnosticos.flatMap((d) => {
		if (d.linea === null || d.columna === null || (d.archivo ?? PRINCIPAL) !== ruta) return [];
		const tramo = {
			line_start: d.linea,
			line_end: d.linea_final ?? d.linea,
			column_start: d.columna,
			column_end: d.columna_final ?? d.columna + 1,
			is_primary: true,
			label: null
		};
		const code = d.codigo ? { code: d.codigo } : null;
		return [{ message: enLlano(d), level: d.nivel, code, spans: [tramo], children: [] }];
	});
}

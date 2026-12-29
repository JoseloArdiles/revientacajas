// La rúbrica del proyecto final (plan 2.8): qué pide cada metal en cada criterio, y lo que ha medido el taller, en
// palabras. Los metales los pone el núcleo.
import type { Criterio, MedidasProyecto, Metal } from '#lib/nucleo/motor.ts';
import type { ChapuzaProbada } from '#lib/taller.ts';
import { cuantos } from '#lib/textos.ts';

/** Los tres, del primero al último: en ese orden se consiguen. */
export const ESCALONES = ['laton', 'plata', 'pan_de_oro'] as const satisfies readonly Metal[];

/** La tabla del plan. Los textos llevan Markdown en línea. */
export const CRITERIOS: Record<Criterio, { nombre: string; pide: Record<(typeof ESCALONES)[number], string> }> = {
	Funciona: {
		nombre: 'Funciona',
		pide: {
			laton: 'Pasan las pruebas ocultas de las fases 1 a 4, escritas en el taller.',
			plata: 'Y las de la fase 5.',
			pan_de_oro: 'Y el gran golpe, sin que salte la alarma.'
		}
	},
	PruebasPropias: {
		nombre: 'Pruebas propias',
		pide: {
			laton: '4 o más.',
			plata: '8 o más, con casos límite: vacío, repetidos y tildes.',
			pan_de_oro: 'Además, descubren las chapuzas del Palanca.'
		}
	},
	Errores: {
		nombre: 'Errores',
		pide: {
			laton: 'Sin pánicos, se teclee lo que se teclee.',
			plata: 'Mensajes claros, en español.',
			pan_de_oro: 'Los errores tienen su propio `Display`.'
		}
	},
	Legibilidad: {
		nombre: 'Legibilidad',
		pide: {
			laton: 'Compila sin avisos de `rustc`.',
			plata: 'Nombres claros y funciones de menos de 30 líneas.',
			pan_de_oro: 'Un comentario `///` en todo lo público.'
		}
	},
	Diseno: {
		nombre: 'Diseño',
		pide: {
			laton: 'Todo en `main.rs`.',
			plata: 'Módulos en archivos separados.',
			pan_de_oro: 'Una biblioteca (`lib.rs`) y el programa que la usa.'
		}
	}
};

/** «nada escrito», «cifras repetidas», «tildes»: los casos raros que miran las pruebas, o los que les faltan. */
const raros = (m: MedidasProyecto, los: boolean): string[] =>
	(
		[
			['nada escrito', m.prueba_vacio],
			['cifras repetidas', m.prueba_repetidos],
			['tildes', m.prueba_tildes]
		] as const
	).flatMap(([cual, esta]) => (esta === los ? cual : []));

/** Lo que ha medido el taller de un criterio, frase a frase. */
export function loMedido(criterio: Criterio, m: MedidasProyecto, chapuzas: readonly ChapuzaProbada[] = []): string[] {
	switch (criterio) {
		case 'Funciona':
			return [m.atraco_limpio ? 'El gran golpe sale limpio.' : 'En el gran golpe salta la alarma.'];
		case 'PruebasPropias': {
			const miran = raros(m, true);
			const faltan = raros(m, false);
			const cazadas = chapuzas.filter((c) => c.descubierta).length;
			return [
				`${m.pruebas_propias === 1 ? 'Pasa' : 'Pasan'} ${cuantos(m.pruebas_propias, 'prueba', 'pruebas')}.`,
				miran.length > 0 ? `De lo raro, prueban: ${miran.join(', ')}.` : 'De lo raro, no prueban nada.',
				...(miran.length > 0 && faltan.length > 0 ? [`Falta probar: ${faltan.join(', ')}.`] : []),
				...(chapuzas.length > 0
					? [`Descubren ${cazadas} de las ${cuantos(chapuzas.length, 'chapuza', 'chapuzas')} del Palanca.`]
					: [])
			];
		}
		case 'Errores':
			return [
				m.sin_panicos ? 'Nada de lo que se teclea acaba en pánico.' : 'Algo de lo que se teclea acaba en pánico.',
				m.errores_claros ? 'Los mensajes se entienden.' : 'Hay mensajes que no explican qué ha pasado.',
				m.display_de_errores ? 'Los errores tienen su `Display`.' : 'Los errores no tienen su propio `Display`.'
			];
		case 'Legibilidad':
			return [
				m.avisos === 0 ? 'Ningún aviso de `rustc`.' : `${cuantos(m.avisos, 'aviso', 'avisos')} de \`rustc\`.`,
				`La función más larga tiene ${cuantos(m.funcion_mas_larga, 'línea', 'líneas')}.`,
				...(m.nombres_cortos > 0
					? [`${cuantos(m.nombres_cortos, 'nombre', 'nombres')} de una o dos letras.`]
					: ['Los nombres se entienden.']),
				m.sin_documentar === 0
					? 'Todo lo público lleva su comentario.'
					: `Sin comentario \`///\`: ${cuantos(m.sin_documentar, 'cosa pública', 'cosas públicas')}.`
			];
		case 'Diseno':
			return [
				m.modulos_aparte === 0
					? 'Ningún módulo en su propio archivo.'
					: `${cuantos(m.modulos_aparte, 'módulo', 'módulos')} en su propio archivo.`,
				m.biblioteca ? 'Hay una biblioteca y un programa que la usa.' : 'No hay ninguna biblioteca.'
			];
	}
}

// Los seis gestos de los retratos (plan 5.6.2). Solo cambian las cejas, los ojos y la boca: lo demás del busto es
// siempre igual.
import type { Expresion } from '#lib/nucleo/motor.ts';

export const GESTOS = [
	'neutral',
	'contento',
	'preocupado',
	'sorprendido',
	'pensativo',
	'serio'
] as const;

export type Gesto = (typeof GESTOS)[number];

/** El de una frase del contenido, que el núcleo dice con mayúscula. Sin decir nada, neutral. */
export const gestoDe = (expresion?: Expresion): Gesto =>
	(expresion?.toLowerCase() as Lowercase<Expresion> | undefined) ?? 'neutral';

/** Trazos alrededor del centro del ojo. Son del ojo izquierdo: el derecho es su reflejo. */
export const CEJA: Record<Gesto, string> = {
	neutral: 'M-11-13Q-1-19 10-14',
	contento: 'M-11-15Q-1-23 10-17',
	preocupado: 'M-12-11Q-2-15 9-21',
	sorprendido: 'M-11-20Q-1-28 10-22',
	pensativo: 'M-11-12Q0-15 10-11',
	serio: 'M-12-17Q-2-16 10-10'
};

/** Al pensar, una ceja sube y la otra no. */
export const CEJA_ALZADA = 'M-11-19Q-1-27 10-20';

/** Hacia dónde mira y cuánto abre el ojo. Contento, lo cierra. */
export const OJO: Record<Gesto, { x: number; y: number; alto: number }> = {
	neutral: { x: 0, y: 0, alto: 5.6 },
	contento: { x: 0, y: 0, alto: 0 },
	preocupado: { x: 0, y: 0.6, alto: 6 },
	sorprendido: { x: 0, y: 0, alto: 7.8 },
	pensativo: { x: 3, y: -2.2, alto: 5.8 },
	serio: { x: 0, y: 0.4, alto: 4 }
};

/** Alrededor del centro de la boca. Las que se cierran con `Z` van abiertas. */
export const BOCA: Record<Gesto, string> = {
	neutral: 'M-9 0Q1 3 9-1',
	contento: 'M-13-3Q0 2 13-3Q9 10 0 10Q-9 10-13-3Z',
	preocupado: 'M-9 4Q0-4 9 3',
	sorprendido: 'M-5 1C-5-6 5-6 5 1C5 9-5 9-5 1Z',
	pensativo: 'M-7 1Q3-3 9 2',
	serio: 'M-10 0H10'
};

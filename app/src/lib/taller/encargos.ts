// Los encargos de las 14 etapas (T14): qué hay que cambiar en cada una, y cuáles están ya hechos.
// Aquí solo hay cuentas, sin descargar nada: así se prueban sin navegador.
import type { Evento } from '#lib/nucleo/motor.ts';
import type { InformeEtapa } from '#lib/taller.ts';
import { frases, monedas } from '#lib/textos.ts';

export interface EncargoDeEtapa {
	/** `R01.52`. */
	id: string;
	/** `etapa01_hola`. */
	etapa: string;
	nivel: string;
	titulo: string;
	enunciado: string;
	pistas: { texto: string }[];
	explicacion: string;
	/** Lo que tiene que salir en la terminal. Sin él, se pide un error o una prueba, y lo dice el enunciado. */
	texto?: string;
}

interface RetoDelDistrito extends Omit<EncargoDeEtapa, 'etapa' | 'texto'> {
	cuerpo: { Encargo?: { etapa: string; texto?: string | null } };
}

/** Los de unos distritos, por etapa y de menos a más. */
export function porEtapa(distritos: readonly string[]): Map<string, EncargoDeEtapa[]> {
	const todos = distritos
		.flatMap((texto) => (JSON.parse(texto) as { retos: RetoDelDistrito[] }).retos)
		.flatMap(({ cuerpo, id, nivel, titulo, enunciado, pistas, explicacion }): EncargoDeEtapa[] => {
			if (!cuerpo.Encargo) return [];
			const { etapa, texto } = cuerpo.Encargo;
			return [{ id, etapa, nivel, titulo, enunciado, pistas, explicacion, texto: texto ?? undefined }];
		})
		.toSorted((a, b) => a.nivel.localeCompare(b.nivel) || a.id.localeCompare(b.id, 'es', { numeric: true }));
	return Map.groupBy(todos, (e) => e.etapa);
}

/** Los que ya están hechos en una partida, el texto que da `motor.exportar()`: `['etapa01_hola', 'R01.52']`. */
function apuntados(partida: string): string[][] {
	const { cuentas } = JSON.parse(partida) as { cuentas?: { listas?: { encargos?: string[] } } };
	return cuentas?.listas?.encargos?.map((e) => e.split('/')) ?? [];
}

/** Sus identificadores. */
export const encargosHechos = (partida: string): Set<string> =>
	new Set(apuntados(partida).map(([, encargo]) => encargo!));

/** Cuántos hay hechos en cada etapa. */
export function hechosPorEtapa(partida: string): Map<string, number> {
	const cuantos = new Map<string, number>();
	for (const [etapa] of apuntados(partida)) cuantos.set(etapa!, (cuantos.get(etapa!) ?? 0) + 1);
	return cuantos;
}

/** El primero que falta, empezando por el que va detrás de `este`. */
export function elSiguiente(
	encargos: readonly EncargoDeEtapa[],
	hechos: ReadonlySet<string>,
	este: string
): EncargoDeEtapa | undefined {
	const n = encargos.findIndex((e) => e.id === este) + 1;
	return [...encargos.slice(n), ...encargos.slice(0, n)].find((e) => e.id !== este && !hechos.has(e.id));
}

/** Por qué no está hecho todavía, o lo que se lleva quien lo acaba de hacer. */
export function resumenDelEncargo(
	{ superado, nota, informe }: InformeEtapa,
	eventos: readonly Evento[],
	hayPartida: boolean
): string {
	if (informe.parado) return 'Parado.';
	const dice = informe.error ?? informe.rechazo ?? nota ?? '';
	if (!superado) return dice;
	if (!hayPartida) return frases(dice, 'Sin una partida abierta no se cobra, y no se queda apuntado');
	const cobrado = eventos.find((e) => e.tipo === 'BotinCobrado');
	if (!cobrado) return frases(dice, 'Ya lo habías cobrado: cada encargo se paga una vez');
	const oficio = eventos.find((e) => e.tipo === 'OficioSube');
	return frases(dice, `Te llevas ${monedas(cobrado.monedas)}${oficio ? ` y ${oficio.puntos} de oficio` : ''}`);
}

// Las cuentas de la ronda del sereno (P08.17; plan 4.6.5 y 3.12.7). Cuánto dura cada rueda y qué marca vale lo decide el
// núcleo (`partida/rondas.rs`); aquí solo se dice con palabras.
//
// La decisión U18, si entra en la 1.0, sigue sin tomar: por eso el modo está entero en esta carpeta. Para quitarlo se
// borran la carpeta, su grupo de `ajustes/fichas.ts` (sin él nadie puede encenderlo) y su fila de la trastienda, en
// `coleccion/ParaPracticarYJugar.svelte`.
import type { VistaCuerpo, VistaPartida } from '#lib/nucleo/motor.ts';
import { cuantos } from '#lib/textos.ts';

export type MarcaContrarreloj = NonNullable<VistaPartida['hoy']['contrarreloj']>['marcas'][number];
/** El ajuste «Tiempo del contrarreloj». */
export type Tiempo = MarcaContrarreloj['tiempo'];

const VECES: Record<Tiempo, number> = { justo: 1, vez_y_media: 1.5, doble: 2, triple: 3 };
const TIEMPOS = Object.keys(VECES) as Tiempo[];

/** «×1,5». */
export const porCuanto = (tiempo: Tiempo): string => `×${VECES[tiempo].toLocaleString('es-ES')}`;

/** Lo que dura una rueda de cada tipo con el tiempo justo, en segundos. */
const SEGUNDOS: Partial<Record<VistaCuerpo['tipo'], number>> = {
	OpcionMultiple: 30,
	Senalar: 30,
	ElegirTipo: 40,
	PredecirSalida: 45,
	Compila: 45
};

/**
 * Con qué tiempo se está jugando. Se saca de lo que dura la rueda, y no del ajuste: si se cambia con una ronda a medias,
 * esa sigue con el suyo.
 */
export function conQueTiempo(tipo: VistaCuerpo['tipo'], dura_ms: number): Tiempo {
	const veces = dura_ms / 1000 / (SEGUNDOS[tipo] ?? 45);
	return TIEMPOS.find((t) => Math.abs(VECES[t] - veces) < 0.01) ?? 'vez_y_media';
}

/** «45 segundos», «1 minuto y 7 segundos». Los trozos de segundo no se cuentan: prometerían de más. */
export function duracion(ms: number): string {
	const todos = Math.floor(ms / 1000);
	const [minutos, segundos] = [Math.floor(todos / 60), todos % 60];
	const partes = [
		minutos > 0 && cuantos(minutos, 'minuto', 'minutos'),
		(segundos > 0 || minutos === 0) && cuantos(segundos, 'segundo', 'segundos')
	];
	return partes.filter(Boolean).join(' y ');
}

/** Entre cuánto y cuánto duran las ruedas: «de 45 segundos a 1 minuto y 7 segundos». */
export function deCuantoACuanto(tiempo: Tiempo): string {
	const todos = Object.values(SEGUNDOS).map((s) => s * 1000 * VECES[tiempo]);
	return `de ${duracion(Math.min(...todos))} a ${duracion(Math.max(...todos))}`;
}

/** Las ruedas de una ronda entera. */
export const RUEDAS = 10;

/** «9 de 10, en 4 minutos y 12 segundos». */
export const laMarca = ({ aciertos, tardado_ms }: MarcaContrarreloj): string =>
	`${aciertos} de ${RUEDAS}, en ${duracion(tardado_ms)}`;

/** La mejor ronda con ese tiempo. Cada uno tiene la suya: con más tiempo es otra cosa. Sin ninguna abierta, no es marca. */
export const marcaCon = (tiempo: Tiempo, marcas: readonly MarcaContrarreloj[]): MarcaContrarreloj | undefined =>
	marcas.find((m) => m.tiempo === tiempo && m.aciertos > 0);

/** Las que hay, de menos tiempo a más. */
export const enOrden = (marcas: readonly MarcaContrarreloj[]): MarcaContrarreloj[] =>
	TIEMPOS.flatMap((t) => marcaCon(t, marcas) ?? []);

/** Cómo ha quedado una ronda, para compararla con la marca que había. */
export interface Final {
	tiempo: Tiempo;
	/** La marca que había al empezar. */
	deAntes?: MarcaContrarreloj;
	/** Lo que se ha tardado. No se sabe si una parte se jugó antes de salir. */
	tardado_ms?: number;
}

/** Qué ha pasado con la marca, que dice también lo que se ha tardado. `ahora` es la que hay al terminar. */
export function comparar({ tiempo, deAntes, tardado_ms }: Final, ahora: MarcaContrarreloj | undefined): string {
	const suTiempo = `con el tiempo ${porCuanto(tiempo)}`;
	if (!ahora) return '';
	if (!deAntes) return `Es tu primera marca ${suTiempo}: ${laMarca(ahora)}.`;
	const mejora = deAntes.aciertos !== ahora.aciertos || deAntes.tardado_ms !== ahora.tardado_ms;
	if (mejora) return `Marca nueva ${suTiempo}: ${laMarca(ahora)}. La de antes: ${laMarca(deAntes)}.`;
	const esta = tardado_ms ? `Has tardado ${duracion(tardado_ms)}. ` : '';
	return `${esta}Tu marca ${suTiempo} sigue siendo ${laMarca(ahora)}.`;
}

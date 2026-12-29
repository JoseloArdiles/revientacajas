// Cada tipo de reto guarda lo elegido por su cuenta, y hay dos momentos en los que eso ya no manda: mientras el Escribano
// pregunta por qué, la respuesta está dada y no se cambia; y tras «No lo sé todavía» no se ha contestado nada, así que
// no hay nada suyo que corregir. Si se recarga mientras pregunta por qué, cada uno empieza con lo que ya se había dado.
import { getContext, setContext } from 'svelte';
import type { Respuesta } from '#lib/nucleo/motor.ts';

const CLAVE = Symbol('contestado');

export interface Contestado {
	/** Ya se ha contestado, aunque todavía no se sepa cómo ha ido. */
	dada: boolean;
	/** Se ha dicho «No lo sé todavía». */
	enBlanco: boolean;
	/** Lo que ya estaba contestado al empezar. */
	antes?: Respuesta | null;
}

/** Lo pone la mesa. Es una función porque cambia sin que cambie el reto. */
export function ponContestado(como: () => Contestado) {
	setContext(CLAVE, como);
}

export function contestado(): () => Contestado {
	return getContext<(() => Contestado) | undefined>(CLAVE) ?? (() => ({ dada: false, enBlanco: false }));
}

/** Las opciones que iban en la respuesta, por su número. */
export function opcionesDadas(respuesta: Respuesta | null | undefined): number[] {
	if (respuesta?.tipo === 'Opcion') return [respuesta.indice];
	return respuesta?.tipo === 'Opciones' ? respuesta.indices : [];
}

/** Las líneas del código que iban en la respuesta. Las que se tocaron antes de cambiar de idea no cuentan. */
export function lineasDadas(respuesta: Respuesta | null | undefined): number[] {
	if (respuesta?.tipo === 'Lineas') return respuesta.lineas;
	if (respuesta?.tipo === 'Bug') return [respuesta.linea];
	if (respuesta?.tipo === 'NoCompila' && respuesta.linea != null) return [respuesta.linea];
	return [];
}

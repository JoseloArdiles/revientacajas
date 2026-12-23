// Las cuentas de «Ordenar líneas» (T05): el programa que se va montando.
import type { Ficha, VistaFija } from '#lib/nucleo/motor.ts';

/** Una línea del programa: una fija, que ya venía puesta, o la que se ha colocado en el puesto `puesto`. */
export type Renglon = { fichas: Ficha[]; sangria: number; puesto?: number; cual?: number };

/** Las líneas del programa, en orden y con su sangría. `puestas` son índices de `lineas`. */
export function montar(
	fijas: readonly VistaFija[],
	lineas: readonly (readonly Ficha[])[],
	puestas: readonly number[]
): Renglon[] {
	const sueltos: Omit<Renglon, 'sangria'>[] = [];
	for (let puesto = 0; puesto <= puestas.length; puesto++) {
		const ultimo = puesto === puestas.length;
		// Las fijas que van aquí. Al final, también las que aún esperan más líneas delante.
		for (const { van_antes, fichas } of fijas) {
			if (van_antes === puesto || (ultimo && van_antes > puesto)) sueltos.push({ fichas });
		}
		const cual = puestas[puesto];
		if (cual !== undefined) sueltos.push({ fichas: [...(lineas[cual] ?? [])], puesto, cual });
	}
	// La sangría la dan las llaves abiertas: así el programa se lee bien sin tener que pensar en ella.
	let dentro = 0;
	return sueltos.map((renglon) => {
		const cierra = simbolos(renglon.fichas).startsWith('}');
		const sangria = Math.max(0, dentro - (cierra ? 1 : 0));
		dentro = Math.max(0, dentro + saldo(renglon.fichas));
		return { ...renglon, sangria };
	});
}

/** Solo los símbolos: una llave dentro de unas comillas no cuenta. */
const simbolos = (fichas: Ficha[]) =>
	fichas
		.filter((f) => f.clase !== 'Espacio')
		.map((f) => (f.clase === 'Simbolo' ? f.texto : '_'))
		.join('');

function saldo(fichas: Ficha[]): number {
	let suma = 0;
	for (const letra of simbolos(fichas)) suma += letra === '{' ? 1 : letra === '}' ? -1 : 0;
	return suma;
}

/** Cambia de sitio una línea: la del puesto `de` pasa a `a`. */
export function mover(puestas: readonly number[], de: number, a: number): number[] {
	const nuevas = [...puestas];
	const [cual] = nuevas.splice(de, 1);
	if (cual !== undefined) nuevas.splice(a, 0, cual);
	return nuevas;
}

export const textoDe = (fichas: readonly Ficha[]): string => fichas.map((f) => f.texto).join('');

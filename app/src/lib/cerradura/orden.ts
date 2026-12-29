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
	// La sangría la dan las llaves, paréntesis y corchetes abiertos: así el programa se lee bien sin tener que
	// pensar en ella. Lo que se abre en una misma línea suma un solo escalón, como con `rustfmt`.
	const abiertas: { cuantas: number; sangria: number }[] = [];
	/** Cierra una y, si era la última de su línea, dice qué sangría tenía esa línea. */
	const cerrar = () => {
		const ultima = abiertas.at(-1);
		if (ultima && --ultima.cuantas === 0) return abiertas.pop()!.sangria;
		return undefined;
	};
	return sueltos.map((renglon) => {
		const texto = simbolos(renglon.fichas);
		let suya: number | undefined;
		let i = 0;
		for (; CIERRAN.includes(texto[i] ?? ' '); i++) suya = cerrar() ?? suya;
		suya ??= (abiertas.at(-1)?.sangria ?? -1) + 1;
		// Una llamada que sigue en la línea de abajo: `.collect()`.
		if (/^\.(?!\.)/.test(texto)) suya++;
		let nuevas = 0;
		for (const letra of texto.slice(i)) {
			if (ABREN.includes(letra)) nuevas++;
			else if (CIERRAN.includes(letra) && nuevas > 0) nuevas--;
			else if (CIERRAN.includes(letra)) cerrar();
		}
		if (nuevas > 0) abiertas.push({ cuantas: nuevas, sangria: suya });
		return { ...renglon, sangria: suya };
	});
}

/** Dónde va a caer la próxima línea que se añada, o nada si detrás ya no queda ninguna fija que lo diga. */
export function siguiente(fijas: readonly VistaFija[], cuantasPuestas: number): number | undefined {
	if (!fijas.some((f) => f.van_antes > cuantasPuestas)) return undefined;
	return cuantasPuestas + fijas.filter((f) => f.van_antes <= cuantasPuestas).length;
}

/** Desde cuántas líneas seguidas merece la pena plegarlas. */
const LINEAS_QUE_SE_PLIEGAN = 8;

/**
 * En un programa largo, cuántas de las fijas del principio y del final se pueden plegar: las funciones y los tipos
 * enteros en los que no hay nada que colocar. La función en la que sí lo hay se queda siempre entera.
 */
export function plegables(fijas: readonly VistaFija[]): { delante: number; detras: number } {
	const ultimo = Math.max(0, ...fijas.map((f) => f.van_antes));
	const primeras = fijas.filter((f) => f.van_antes === 0);
	const ultimas = ultimo > 0 ? fijas.filter((f) => f.van_antes === ultimo) : [];
	let delante = 0;
	let dentro = 0;
	primeras.forEach(({ fichas }, i) => {
		dentro += saldo(fichas);
		if (dentro === 0) delante = i + 1;
	});
	// Un `#[derive(…)]` va con lo que tiene debajo.
	while (delante > 0 && simbolos(primeras[delante - 1]!.fichas).startsWith('#')) delante--;
	let detras = 0;
	dentro = 0;
	[...ultimas].reverse().forEach(({ fichas }, i) => {
		dentro += saldo(fichas);
		if (dentro === 0) detras = i + 1;
	});
	const siMerece = (cuantas: number) => (cuantas < LINEAS_QUE_SE_PLIEGAN ? 0 : cuantas);
	return { delante: siMerece(delante), detras: siMerece(detras) };
}

const ABREN = '{([';
const CIERRAN = '})]';

/** Solo los símbolos: una llave dentro de unas comillas no cuenta. */
const simbolos = (fichas: Ficha[]) =>
	fichas
		.filter((f) => f.clase !== 'Espacio')
		.map((f) => (f.clase === 'Simbolo' ? f.texto : '_'))
		.join('');

function saldo(fichas: Ficha[]): number {
	let suma = 0;
	for (const letra of simbolos(fichas)) suma += ABREN.includes(letra) ? 1 : CIERRAN.includes(letra) ? -1 : 0;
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

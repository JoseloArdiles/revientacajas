// Los subtítulos de sonido (plan 5.13.7; canon K62): la banda que escribe abajo lo que suena, como
// «[tic del dial] ×3».
//
// Es una lista que no se modifica: cada función devuelve otra. Los textos llegan de fuera
// (`contenido/sonidos.toml`) y la hora también, en milisegundos, como la da `performance.now()`.
import type { IdEfecto, TablaDeSonidos } from './tipos.ts';

/** Las líneas que caben a la vez. */
const MAXIMO = 3;
/** Lo que se ve cada línea desde la última vez que sonó. */
const DURACION = 2500;

export interface Linea {
	/** Sin corchetes. No hay dos líneas con el mismo texto. */
	texto: string;
	/** Las veces que ha sonado mientras se veía. */
	veces: number;
	/** La hora a la que se quita. */
	hasta: number;
}

/** Las líneas que se ven todavía. */
export function vigentes(lineas: readonly Linea[], ahora: number): Linea[] {
	return lineas.filter((l) => l.hasta > ahora);
}

/** La hora a la que se quita la primera, para poner el temporizador. Sin líneas, nada. */
export function proximaQueSeQuita(lineas: readonly Linea[]): number | undefined {
	return lineas.length ? Math.min(...lineas.map((l) => l.hasta)) : undefined;
}

/**
 * Escribe un texto en la banda: el de un efecto, el de un ambiente o el de una capa de la música. Si ya se
 * ve, la línea se queda en su sitio, suma uno y vuelve a empezar su tiempo. Si no cabe, se quita la que
 * menos tiempo tenía por delante.
 */
export function escribir(lineas: readonly Linea[], texto: string, ahora: number): Linea[] {
	const hasta = ahora + DURACION;
	const visibles = vigentes(lineas, ahora);
	if (visibles.some((l) => l.texto === texto)) {
		return visibles.map((l) => (l.texto === texto ? { texto, veces: l.veces + 1, hasta } : l));
	}
	if (visibles.length >= MAXIMO) {
		const primera = proximaQueSeQuita(visibles);
		visibles.splice(
			visibles.findIndex((l) => l.hasta === primera),
			1
		);
	}
	return [...visibles, { texto, veces: 1, hasta }];
}

/** Escribe el subtítulo de un efecto que acaba de sonar. Los que no tienen (un botón, un papel) no salen. */
export function escribirEfecto(
	lineas: readonly Linea[],
	id: IdEfecto,
	tabla: TablaDeSonidos,
	ahora: number
): Linea[] {
	const { subtitulo } = tabla[id];
	return subtitulo ? escribir(lineas, subtitulo, ahora) : vigentes(lineas, ahora);
}

/** Como se lee en la banda: «[pestillos]» o «[tic del dial] ×3». */
export function comoSeLee({ texto, veces }: Linea): string {
	return veces > 1 ? `[${texto}] ×${veces}` : `[${texto}]`;
}

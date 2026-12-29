// Las cintas de tiempo de «Ordenar líneas» (T05, variante de préstamos; plan 2.4.3): qué pases hay en el programa que
// se está montando y hasta dónde vive cada uno. Al cambiar una línea de sitio, cambian con ella.
//
// Solo se cuenta lo que se ve en el código. Ni se dice si dos pases chocan ni si el programa compila: eso es la
// respuesta.
import type { Ficha } from '#lib/nucleo/motor.ts';
import type { Renglon } from './orden.ts';

/** Un pase guardado en una variable: `let vistazo = &plano;`. Las líneas, desde 1. */
export interface Pase {
	/** La variable que lo guarda. */
	nombre: string;
	/** Lo que presta. */
	de: string;
	/** `&` es de visita y `&mut`, de obra. */
	clase: 'visita' | 'obra';
	desde: number;
	/** Hasta su último uso, y no hasta el final del bloque. */
	hasta: number;
}

/** Los pases del programa, en el orden en que aparecen. */
export function pasesDe(programa: readonly Renglon[]): Pase[] {
	return programa.flatMap((renglon, i) => {
		const pase = loQuePresta(renglon.fichas);
		if (!pase) return [];
		let hasta = i;
		for (let j = i + 1; j < programa.length; j++) {
			const { fichas, sangria } = programa[j]!;
			if (sangria < renglon.sangria) break; // Se acaba el bloque.
			// Otro `let` con el mismo nombre es otra variable: de esa línea solo cuenta lo que va detrás del `=`.
			const otra = variableDe(fichas) === pase.nombre;
			if (usa(otra ? trasElIgual(fichas) : fichas, pase.nombre)) hasta = j;
			if (otra) break;
		}
		return [{ ...pase, desde: i + 1, hasta: hasta + 1 }];
	});
}

const sinEspacios = (fichas: readonly Ficha[]) => fichas.filter((f) => f.clase !== 'Espacio');
const trasElIgual = (fichas: readonly Ficha[]) => {
	const igual = fichas.findIndex((f) => f.texto === '=');
	return igual < 0 ? [] : fichas.slice(igual + 1);
};

/** El nombre que crea un `let`. */
function variableDe(fichas: readonly Ficha[]): string | undefined {
	const [primera, ...resto] = sinEspacios(fichas);
	if (primera?.texto !== 'let') return undefined;
	return resto.find((f) => f.texto !== 'mut')?.texto;
}

/** Lo que hay justo detrás del `=`: `&plano` o `&mut plano`. */
function loQuePresta(fichas: readonly Ficha[]): Pick<Pase, 'nombre' | 'de' | 'clase'> | undefined {
	const nombre = variableDe(fichas);
	const [prestamo, ...resto] = trasElIgual(sinEspacios(fichas));
	if (!nombre || prestamo?.texto !== '&') return undefined;
	const deObra = resto[0]?.texto === 'mut';
	const de = resto[deObra ? 1 : 0];
	if (de?.clase !== 'Nombre') return undefined;
	return { nombre, de: de.texto, clase: deObra ? 'obra' : 'visita' };
}

/** ¿Sale la variable en la línea, también entre las llaves de un `println!`? */
function usa(fichas: readonly Ficha[], nombre: string): boolean {
	return fichas.some((f) =>
		f.clase === 'Texto' ? f.texto.includes(`{${nombre}}`) || f.texto.includes(`{${nombre}:`) : f.texto === nombre
	);
}

/** «Pase de visita de `vistazo` a `plano`: líneas 3 a 6.» */
export function enPalabras({ nombre, de, clase, desde, hasta }: Pase): string {
	const donde = desde === hasta ? `línea ${desde}` : `líneas ${desde} a ${hasta}`;
	return `\`${nombre}\`, pase de ${clase} para \`${de}\`: ${donde}`;
}


// El texto de las escenas, letra a letra (plan 3.12.4).
//
// La frase está entera en la página desde el principio: el lector de pantalla la lee de una vez, y los renglones no
// saltan al llenarse. Lo que falta por salir solo se queda sin tinta, con un resaltado de los del navegador, que no
// toca los elementos. Si no sabe hacerlos, sale todo.
export type Velocidad = 'rapido' | 'pausado';

const LETRAS_POR_SEGUNDO: Record<Velocidad, number> = { rapido: 60, pausado: 28 };

/** Las letras que dura el respiro de un signo. Se toma en el espacio de detrás: en «1.100» no hay ninguno. */
const RESPIROS: [RegExp, number][] = [
	[/[.…?!:;][»)]?$/, 9],
	[/,$/, 4]
];

/** Cuándo sale cada letra, en milisegundos desde que empieza la frase. */
export function momentos(texto: string, velocidad: Velocidad): number[] {
	const una = 1000 / LETRAS_POR_SEGUNDO[velocidad];
	let ahora = 0;
	return Array.from({ length: texto.length }, (_, i) => {
		const antes = texto.slice(Math.max(0, i - 2), i);
		const respiro = /\s/.test(texto[i]!) ? (RESPIROS.find(([signo]) => signo.test(antes))?.[1] ?? 0) : 0;
		return (ahora += una * (1 + respiro));
	});
}

/** Lo que se queda una frase cuando la escena avanza sola: lo que se tarda en leerla, contando lo que ya lleva. */
export function espera(letras: number, lleva: number): number {
	return Math.max(1500, Math.max(2500, 55 * letras) - lleva);
}

const NOMBRE = 'por-decir';

/**
 * Va dando tinta al texto de `partes`, y avisa al acabar. Devuelve cómo pararlo, con todo el texto a la vista.
 */
export function escribir(partes: readonly Element[], velocidad: Velocidad, alAcabar: () => void): () => void {
	const trozos = partes.flatMap((parte) => {
		const camino = document.createTreeWalker(parte, NodeFilter.SHOW_TEXT);
		const suyos: Text[] = [];
		while (camino.nextNode()) suyos.push(camino.currentNode as Text);
		return suyos;
	});
	const ultimo = trozos.at(-1);
	if (!ultimo || !globalThis.CSS?.highlights) {
		alAcabar();
		return () => {};
	}

	const cuando = momentos(trozos.map((t) => t.data).join(''), velocidad);
	const falta = new Range();
	CSS.highlights.set(NOMBRE, new Highlight(falta));
	/** Lo que falta va desde la letra `n` hasta el final. */
	const desde = (n: number) => {
		let resto = n;
		const trozo = trozos.find((t) => (resto < t.length ? true : ((resto -= t.length), false)));
		if (trozo) falta.setStart(trozo, resto);
		falta.setEnd(ultimo, ultimo.length);
	};
	desde(0);

	const inicio = performance.now();
	let salidas = 0;
	let turno = requestAnimationFrame(function seguir(ahora) {
		while (salidas < cuando.length && cuando[salidas]! <= ahora - inicio) salidas += 1;
		if (salidas === cuando.length) {
			CSS.highlights.delete(NOMBRE);
			alAcabar();
			return;
		}
		desde(salidas);
		turno = requestAnimationFrame(seguir);
	});
	return () => {
		cancelAnimationFrame(turno);
		CSS.highlights.delete(NOMBRE);
	};
}

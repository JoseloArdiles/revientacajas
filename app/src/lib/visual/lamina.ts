// Ayudas puras de la lámina (spike S3). No deciden nada sobre la memoria: eso lo hace el motor en
// Rust (`crates/memoria`). Aquí solo se traduce lo que llega a texto y a caminos SVG.
import type { CintaDeTiempo } from '#lib/codigo/CodigoLeible.svelte';
import type { Conector, GuionResuelto, PasoGuion } from '#lib/nucleo/laminas.ts';

/** El camino SVG de un conector: una curva de Bézier cúbica con los puntos que calculó Rust. */
export function rutaConector(c: Conector): string {
	const { desde: a, control1: b, control2: d, hasta: h } = c;
	return `M ${a.x} ${a.y} C ${b.x} ${b.y}, ${d.x} ${d.y}, ${h.x} ${h.y}`;
}

/**
 * Lo que se anuncia al cambiar de paso, en la región `aria-live`: primero dónde está («Paso 3 de
 * 5, línea 3») y luego lo que pasa, con la voz del autor (plan 4.7 y 6.9.7). La descripción
 * completa y exacta va en el `<desc>` del dibujo.
 */
export function anuncioDelPaso(paso: PasoGuion, total: number): string {
	const despues = paso.despues_del_error ? ' Lo que vendría después.' : '';
	return `Paso ${paso.numero} de ${total}, línea ${paso.linea}.${despues} ${quitarComillas(paso.narracion)}`;
}

/** Las marcas de Markdown (`botin`, *crate*) no se leen bien en voz alta: se quitan. Las del código, como `*r`, se quedan. */
export function quitarComillas(texto: string): string {
	return texto.replace(/`([^`]*)`|\*([^*`]+)\*/g, '$1$2');
}

/**
 * Cuántos milisegundos se queda un paso cuando la lámina avanza sola: lo que se tarda en leer su narración, y nunca
 * menos de dos segundos y medio (plan 4.7.4).
 */
export function duracionDelPaso(paso: PasoGuion, velocidad: number): number {
	return Math.max(2500, 50 * paso.narracion.length) / velocidad;
}

/** Una cinta de tiempo y lo que dice en palabras, para quien no la ve. */
export type CintaContada = CintaDeTiempo & { variable: string; texto: string; nudo?: string };

/** «plano», «plano y rumor». */
const enLista = (nombres: string[]) => nombres.join(', ').replace(/, ([^,]*)$/, ' y $1');

/**
 * Las cintas de tiempo del margen (plan 6.9.7): una por cada pase, hasta su último uso, y otra por cada dueño, hasta
 * que se vacía su casillero. Solo donde hay pases: sin ellos no hay nada que comparar.
 */
export function cintasDe({ cintas, duenos, codigo }: GuionResuelto): CintaContada[] {
	if (cintas.length === 0) return [];
	const ultima = codigo.trimEnd().split('\n').length;
	const lineas = (desde: number, hasta: number) =>
		desde === hasta ? `solo en la línea ${desde}` : `de la línea ${desde} a la ${hasta}`;
	const conPase = new Set(cintas.map((c) => c.titular));
	const conCinta = duenos.filter((d) => !conPase.has(d.casillero));
	return [
		// El casillero que guarda un pase ya tiene la cinta de su pase.
		...conCinta.map((d): CintaContada => {
			const hasta = d.hasta ?? ultima;
			const movido = d.movido ? `, y desde la ${d.movido} ya no tiene su llave` : '';
			return {
				id: d.casillero,
				clase: 'dueno',
				variable: d.variable,
				desde: d.desde,
				hasta,
				movido: d.movido ?? undefined,
				texto: `dueño, ${lineas(d.desde, hasta)}${movido}`
			};
		}),
		...cintas.map(({ pase, tipo, variable, desde, hasta, sobresale, hilo, atado }): CintaContada => {
			const colgante = sobresale ? `. Desde la ${sobresale}, lo que mira ya no existe` : '';
			// El hilo de latón: a quién la ata una firma, y hasta dónde le deja llegar la más corta.
			const atadas = conCinta.filter((d) => hilo && atado?.includes(d.casillero));
			const tope = Math.min(...atadas.map((d) => d.hasta ?? ultima));
			const nudo = atadas.length > 0 ? `, atado con ${hilo} a ${enLista(atadas.map((d) => d.variable))}` : '';
			return {
				id: pase,
				clase: tipo,
				variable: variable ?? 'sin nombre',
				desde,
				hasta,
				sobresale,
				atadas: nudo ? atadas.map((d) => d.casillero) : undefined,
				tope: nudo ? tope : undefined,
				nudo,
				texto: `pase de ${tipo}, ${lineas(desde, hasta)}${nudo && `${nudo}: no puede pasar de la ${tope}`}${colgante}`
			};
		})
	];
}

/**
 * Las mismas cintas mientras se piensa: solo hasta la línea por la que va, con el extremo abierto. Hasta dónde llegan
 * es justo lo que se pregunta (plan 6.9.7).
 */
export function cintasAbiertas(cintas: readonly CintaContada[], linea: number): CintaContada[] {
	return cintas
		.filter((c) => c.desde <= linea)
		.map(({ id, clase, variable, desde, movido, atadas, nudo = '' }) => ({
			id,
			clase,
			variable,
			desde,
			hasta: linea,
			movido: movido !== undefined && movido <= linea ? movido : undefined,
			abierta: true,
			atadas,
			texto: `${clase === 'dueno' ? 'dueño' : `pase de ${clase}`}, desde la línea ${desde}${nudo}. ¿Hasta dónde llega?`
		}));
}

/**
 * El ancho de la disposición para un hueco de `px` píxeles: 480 (lado a lado) o 320 (una zona
 * encima de otra). Por debajo de 420 px, el texto del SVG a 480 unidades quedaría por debajo de
 * 14 px (canon d.13).
 */
export function anchoDeLamina(px: number): number {
	return px >= 420 ? 480 : 320;
}

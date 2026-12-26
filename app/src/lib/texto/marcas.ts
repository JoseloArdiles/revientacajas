// Los textos del contenido llevan unas pocas marcas de Markdown (guía `contenido/COMO-ESCRIBIR-UN-RETO.md`):
// `código`, **negrita**, *cursiva*, [enlaces](https://...) y términos del glosario, `[[mover]]` o
// `[[mover|se movió]]`. Las explicaciones, que son más largas, tienen además párrafos, listas y código en
// bloque. Aquí se separan en piezas, y `Texto.svelte` las pinta: nunca se mete HTML hecho.

export type EnLinea =
	| { tipo: 'texto'; texto: string }
	| { tipo: 'codigo'; texto: string }
	| { tipo: 'fuerte'; dentro: EnLinea[] }
	| { tipo: 'enfasis'; dentro: EnLinea[] }
	| { tipo: 'enlace'; destino: string; dentro: EnLinea[] }
	| { tipo: 'termino'; id: string; dentro: EnLinea[] };

export type Bloque =
	| { tipo: 'parrafo'; dentro: EnLinea[] }
	| { tipo: 'lista'; ordenada: boolean; elementos: EnLinea[][] }
	| { tipo: 'codigo'; codigo: string };

/**
 * Lo que puede haber en una línea. El código va el primero porque dentro no hay marcas: en `*p`, el
 * asterisco es de Rust. Lo mismo dentro de un término: en `[[cfg-test|`#[cfg(test)]`]]`, el primer `]` es de Rust.
 */
const MARCAS =
	/(?<rejas>`+)(?<codigo>[^`]+)\k<rejas>|\[\[(?<id>[^\]|]+)(?:\|(?<como>(?:`[^`]*`|[^\]`])+))?\]\]|\[(?<rotulo>[^\]]+)\]\((?<destino>[^)\s]+)\)|\*\*(?<fuerte>\S(?:.*?\S)?)\*\*|\*(?<enfasis>\S(?:.*?\S)?)\*/gs;

/** Un texto de una línea (o de un párrafo) en piezas. */
export function enLinea(texto: string): EnLinea[] {
	const piezas: EnLinea[] = [];
	const llano = (trozo: string) => {
		if (trozo) piezas.push({ tipo: 'texto', texto: trozo });
	};
	let desde = 0;
	for (const marca of texto.matchAll(MARCAS)) {
		llano(texto.slice(desde, marca.index));
		desde = marca.index + marca[0].length;
		const { codigo, id, como, rotulo, destino, fuerte, enfasis } = marca.groups ?? {};
		if (codigo !== undefined) piezas.push({ tipo: 'codigo', texto: codigo });
		else if (id !== undefined) {
			piezas.push({ tipo: 'termino', id, dentro: enLinea(como ?? id.replaceAll('-', ' ')) });
		} else if (rotulo !== undefined && destino !== undefined) {
			piezas.push({ tipo: 'enlace', destino, dentro: enLinea(rotulo) });
		} else if (fuerte !== undefined) piezas.push({ tipo: 'fuerte', dentro: enLinea(fuerte) });
		else if (enfasis !== undefined) piezas.push({ tipo: 'enfasis', dentro: enLinea(enfasis) });
	}
	llano(texto.slice(desde));
	return piezas;
}

const VINETA = /^\s*(?:[-*]|(\d+)\.)\s+/;

/** Un texto largo en bloques. Entre uno y otro hay una línea en blanco. */
export function bloques(texto: string): Bloque[] {
	const hechos: Bloque[] = [];
	let parrafo: string[] = [];
	const cerrar = () => {
		if (parrafo.length > 0) hechos.push(...unBloque(parrafo));
		parrafo = [];
	};
	const lineas = texto.replace(/\r\n?/g, '\n').split('\n');
	for (let i = 0; i < lineas.length; i++) {
		const linea = lineas[i] ?? '';
		if (/^\s*```/.test(linea)) {
			cerrar();
			const fin = lineas.findIndex((l, j) => j > i && /^\s*```\s*$/.test(l));
			const hasta = fin < 0 ? lineas.length : fin;
			hechos.push({ tipo: 'codigo', codigo: lineas.slice(i + 1, hasta).join('\n') });
			i = hasta;
		} else if (linea.trim() === '') cerrar();
		else parrafo.push(linea);
	}
	cerrar();
	return hechos;
}

/** Unas líneas seguidas: un párrafo, una lista o un párrafo con su lista detrás. */
function unBloque(lineas: string[]): Bloque[] {
	const primera = lineas.findIndex((l) => VINETA.test(l));
	if (primera < 0) return [{ tipo: 'parrafo', dentro: enLinea(unir(lineas)) }];
	const elementos: string[][] = [];
	for (const linea of lineas.slice(primera)) {
		if (VINETA.test(linea)) elementos.push([linea.replace(VINETA, '')]);
		else elementos.at(-1)?.push(linea);
	}
	const lista: Bloque = {
		tipo: 'lista',
		ordenada: VINETA.exec(lineas[primera] ?? '')?.[1] !== undefined,
		elementos: elementos.map((e) => enLinea(unir(e)))
	};
	return primera > 0 ? [...unBloque(lineas.slice(0, primera)), lista] : [lista];
}

const unir = (lineas: string[]) => lineas.map((l) => l.trim()).join(' ');

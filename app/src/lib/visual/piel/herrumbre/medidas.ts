/**
 * Lo que tiene que medir un texto para caber en su sitio, o nada si ya cabe: es el `textLength` de SVG, que junta un poco
 * las letras. `letra` es el ancho de cada una, en una fuente de ancho fijo.
 */
export function apretado(texto: string, letra: number, sitio: number): number | undefined {
	return texto.length * letra > sitio ? sitio : undefined;
}

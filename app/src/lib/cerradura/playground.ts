// El Playground oficial de Rust: una página que compila lo que se le manda. El programa va en la dirección, así
// que no sale de aquí hasta que se pulsa el enlace.
import type { Respuesta, VistaReto } from '#lib/nucleo/motor.ts';
import { conHuecos, conZonas, idDeHueco } from './huecos.ts';
import { textoDe } from './orden.ts';

export function enElPlayground(programa: string): string {
	const datos = new URLSearchParams({
		version: 'stable',
		mode: 'debug',
		edition: '2024',
		code: programa
	});
	return `https://play.rust-lang.org/?${datos}`;
}

/**
 * El programa entero de un reto ya contestado, para llevárselo: el que se ha escrito; el del reto con sus huecos o su
 * arreglo puestos; o el del reto tal cual. `undefined` si no hay ninguno, si es solo un trozo o si tiene más
 * archivos: en el Playground cabe uno, y trae sus propios *crates*, no los de este `Cargo.toml`.
 */
export function programaDe(
	{ fichas, archivos, cuerpo }: VistaReto,
	respuesta: Respuesta | null,
	solucion: Respuesta | undefined
): string | undefined {
	if (archivos.length > 0) return undefined;
	let programa = textoDe(fichas);
	if (respuesta?.tipo === 'Programa') programa = respuesta.texto;
	else if (solucion?.tipo === 'Programa') programa = solucion.texto;
	else if (cuerpo.tipo === 'Hueco' && solucion?.tipo === 'Huecos') {
		programa = rellenar(conHuecos(fichas, cuerpo.huecos), solucion.valores);
	} else if (cuerpo.tipo === 'CompletarMatch' && solucion?.tipo === 'Brazos') {
		programa = rellenar(conHuecos(fichas, cuerpo.brazos), solucion.patrones);
	} else if (solucion?.tipo === 'Bug') {
		programa = programa.split('\n').with(solucion.linea - 1, solucion.arreglo).join('\n');
	} else if (cuerpo.tipo === 'Arreglar') {
		const valores =
			solucion?.tipo === 'Zonas'
				? solucion.valores
				: solucion?.tipo === 'Opcion'
					? cuerpo.arreglos[solucion.indice]
					: undefined;
		if (valores) programa = rellenar(conZonas(fichas, cuerpo.zonas, true), valores);
	}
	return programa.includes('fn main()') ? programa : undefined;
}

const rellenar = (marcado: string, valores: readonly string[]): string =>
	valores.reduce((texto, valor, i) => texto.replace(`@@${idDeHueco(i)}@@`, () => valor), marcado);

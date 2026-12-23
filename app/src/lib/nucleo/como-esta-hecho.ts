// «Ver cómo está hecho» (plan maestro 6.5.11): el código de Rust que ha corregido una respuesta.
//
// Lo saca `cargo xtask wasm` de los archivos del núcleo, así que es siempre el de verdad. Se descarga la
// primera vez que se pide: quien no enciende el ajuste no lo paga.
import type { TipoReto } from './generado/nucleo.js';

/** Un trozo de un archivo del núcleo. */
export interface Trozo {
	/** Desde la raíz del repositorio: `crates/nucleo/src/evaluar/brazos.rs`. */
	archivo: string;
	/** La primera línea y la última, contando desde 1. */
	desde: number;
	hasta: number;
	codigo: string;
}

const REPOSITORIO = 'https://github.com/JoseloArdiles/revientacajas';

/** Los trozos que corrigen ese tipo de reto, en el orden en que se ejecutan. */
export async function comoEstaHecho(tipo: TipoReto): Promise<Trozo[]> {
	const { default: trozos } = await import('./generado/como-esta-hecho.json', {
		with: { type: 'json' }
	});
	return trozos[tipo];
}

/**
 * La dirección de ese trozo en GitHub. Apunta a la etiqueta de la versión que se está jugando: en `main`
 * las líneas ya serán otras. Las 0.0 no se publican y no tienen etiqueta.
 */
export function enGitHub(trozo: Trozo, version: string): string {
	const rama = version.startsWith('0.0.') ? 'main' : `v${version}`;
	return `${REPOSITORIO}/blob/${rama}/${trozo.archivo}#L${trozo.desde}-L${trozo.hasta}`;
}

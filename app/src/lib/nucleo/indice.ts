// El índice del contenido, visto desde la interfaz: los nombres que no salen en la vista del núcleo. Lo lee
// también el motor, que es quien decide qué está abierto; aquí solo se buscan rótulos y enlaces.
import { descargarContenido, type Parada } from './motor.ts';

export interface SeccionDelLibro {
	id: string;
	titulo: string;
	es: string;
	en: string;
}

export interface ConceptoDelIndice {
	id: string;
	/** Con marcas: «`if`, `else if`, `else`». */
	nombre: string;
	/** El nombre de su llave: «La aguja de desvío». */
	llave: string;
	parada: Parada;
	libro: string;
}

export interface DistritoDelIndice {
	/** El de su carpeta: `05-el-puerto`. */
	id: string;
	parada: Parada;
	nombre: string;
	/** Está terminado y revisado: se cuenta como parte de esta versión. */
	publicado?: boolean;
	/** Dónde se descarga su contenido. Falta en las paradas que todavía no están. */
	archivos?: { ruta: string }[];
}

export interface Indice {
	distritos: DistritoDelIndice[];
	conceptos: ConceptoDelIndice[];
	libro: SeccionDelLibro[];
	/** Los retos que enseñan algo sorprendente, para el golpe del día. Falta si aún no hay ninguno. */
	rarezas?: string[];
}

let leido: Promise<Indice> | undefined;

/** Se descarga una vez. Si falla, la siguiente vuelve a intentarlo. */
export function leerIndice(): Promise<Indice> {
	leido ??= descargarContenido('indice.json').then(
		(texto) => JSON.parse(texto) as Indice,
		(e) => {
			leido = undefined;
			throw e;
		}
	);
	return leido;
}

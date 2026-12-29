// El índice del contenido, visto desde la interfaz: los nombres que no salen en la vista del núcleo. Lo lee
// también el motor, que es quien decide qué está abierto; aquí solo se buscan rótulos y enlaces.
import { unaVez } from '#lib/descargas.ts';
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
	/** Su lámina. */
	guion?: string;
}

export interface DistritoDelIndice {
	/** El de su carpeta: `05-el-puerto`. */
	id: string;
	parada: Parada;
	nombre: string;
	/** Lo que lleva grabado su pestillo de la cámara. El prólogo y el Banco Central no tienen. */
	pestillo?: string;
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
	/** Dónde se descarga lo que solo se lee en el Cuaderno. */
	cuaderno?: string;
	/** Dónde se descargan los textos de «Lectura fácil» de cada distrito, por su `id`. Los que no tienen no están. */
	textos_faciles?: Record<string, string[]>;
}

/** Se descarga una vez. */
export const leerIndice = unaVez(async () => JSON.parse(await descargarContenido('indice.json')) as Indice);

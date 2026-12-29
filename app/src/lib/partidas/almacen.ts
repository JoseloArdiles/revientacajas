// Dónde viven las partidas guardadas (plan 6.5.7 y 3.13.2).
//
// En la web, en la base de datos del navegador (`navegador.ts`); en el escritorio, en archivos que
// escribe el programa (`escritorio.ts`). El resto de la interfaz no nota la diferencia: habla con un
// `Almacen`. Los errores son siempre `Error` con un mensaje en español, listo para enseñar.
import { unaVez } from '#lib/descargas.ts';
import { esEscritorio } from '#lib/plataforma.ts';
import type { PartidaImportada, ResumenPartida } from '#lib/nucleo/motor.ts';

/** Las que caben en un equipo (canon K70). */
export const MAXIMO_PARTIDAS = 6;

/** Una partida en «¿Quién juega?». */
export interface EnLista {
	id: string;
	/** `null` si no se puede leer. */
	resumen: ResumenPartida | null;
	/** Por qué no se puede leer. */
	problema: string | null;
	/** Cuándo se guardó, en milisegundos desde 1970. */
	guardada: number;
}

/** Una copia automática. En el escritorio hay hasta tres; en la web, una. */
export interface Copia {
	/** 1 es la más nueva. */
	numero: number;
	guardada: number;
	resumen: ResumenPartida | null;
}

export interface Borrada {
	id: string;
	resumen: ResumenPartida | null;
	/** Los días que le quedan para poder recuperarla. */
	dias: number;
}

/** Qué pasó con «Exportar»: `vacio` es que no había nada que exportar. */
export type Exportado = 'guardado' | 'cancelado' | 'vacio';

export interface Almacen {
	/** ¿Hay alguna, aunque esté estropeada? Se sabe sin esperar al núcleo, que en un móvil tarda en llegar. */
	hayAlguna(): Promise<boolean>;
	/** La última que se jugó, la primera. Las estropeadas también salen, con el motivo. */
	lista(): Promise<EnLista[]>;
	/** El texto de una partida, para dárselo al motor. `null` si no está. */
	cargar(id: string): Promise<string | null>;
	/** Guarda y, de vez en cuando, deja una copia de cómo estaba. */
	guardar(id: string, partida: string): Promise<void>;
	copias(id: string): Promise<Copia[]>;
	/** Devuelve la partida restaurada. La de ahora, si se puede leer, pasa a ser la copia 1. */
	restaurar(id: string, copia: number): Promise<string>;
	/** La lleva a las borradas: allí espera 30 días. */
	borrar(id: string): Promise<void>;
	borradas(): Promise<Borrada[]>;
	recuperar(id: string): Promise<void>;
	/** «Vaciar para siempre». Dice cuántas se han ido. */
	vaciarBorradas(): Promise<number>;
	/** «Exportar progreso», con el nombre que se propone para el archivo. */
	exportar(id: string, nombre: string): Promise<Exportado>;
	/** Pide un archivo y dice de quién es. No guarda nada. `null` si no se elige ninguno. */
	importar(): Promise<PartidaImportada | null>;
}

/** El almacén de este equipo. */
export const almacen = unaVez<Almacen>(async () =>
	esEscritorio() ? (await import('./escritorio.ts')).escritorio : (await import('./navegador.ts')).navegador
);

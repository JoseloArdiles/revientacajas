// Las versiones nuevas del juego (solo escritorio): los comandos de `escritorio/src/actualizaciones.rs`.
//
// El juego no busca nada por su cuenta: se conecta con GitHub solo si alguien pulsa «Buscar
// actualizaciones». Los dos fallan con un mensaje en español, listo para enseñar.
import { llamar } from './plataforma.ts';

export type VersionNueva = {
	version: string;
	/** Qué cambia, en Markdown. */
	notas: string | null;
};

/** La versión nueva, o `null` si esta es la última. */
export const buscarActualizacion = (): Promise<VersionNueva | null> =>
	llamar<VersionNueva | null>('buscar_actualizacion');

/** Descarga la versión que se ha encontrado y comprueba su firma. Se instala al cerrar el juego. */
export const instalarAlCerrar = (): Promise<void> => llamar<void>('instalar_al_cerrar');

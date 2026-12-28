// Lo que hay que hacer con lo enviado cuando se borra una partida entera, aunque no esté abierta (P27-1 y P27-10).
import { COLA, enElEquipo } from './cajon.ts';
import { borrarLoEnviado, loEnviado, type AdondeSeBorra } from './enviado.ts';

/**
 * La dirección del servidor solo está en `compartir.ts`, y `cargo xtask presupuesto` lo comprueba: aquí se pide al
 * borrar, no antes. Si no se puede descargar, es como no tener conexión.
 */
const servidor: AdondeSeBorra = {
	borrar: async (peticion) => (await import('./compartir.ts')).destino().borrar(peticion)
};

/** Las sesiones de esas partidas que siguen en el servidor. */
export async function sesionesEnviadas(partidas: readonly string[]): Promise<number> {
	const todas = await Promise.all(partidas.map((id) => loEnviado(enElEquipo, id)));
	return todas.flat().filter((e) => e.estado !== 'borrada' && e.lotes.length > 0).length;
}

/** Lo que esperaba para salir ya no sale. */
export const olvidarPendientes = (partida: string): Promise<void> => enElEquipo.quitar(`${COLA}${partida}/`);

/**
 * Pide que se borre lo enviado desde esas partidas. `false` si alguna se queda sin borrar: se vuelve a intentar
 * solo al abrir el juego.
 */
export async function borrarEnviadoDe(partidas: readonly string[]): Promise<boolean> {
	let todo = true;
	for (const id of partidas) todo = (await borrarLoEnviado(enElEquipo, servidor, id)) !== null && todo;
	return todo;
}

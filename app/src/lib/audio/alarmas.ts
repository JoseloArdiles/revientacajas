// Qué suena cuando salta una alarma (plan 3.3.3, 5.7.3, 5.13.7 y 6.5.4).
//
// Aquí no se decide si salta: eso lo hace el núcleo. El piloto rojo y el anuncio salen siempre, suene algo o
// no, así que quien no oye la alarma no se pierde nada.
import type { AjustesDeSonido } from './ajustes-sonido.ts';
import type { IdEfecto } from './tipos.ts';

/**
 * - `piloto`: se enciende el primero o el segundo (`PilotoEncendido`).
 * - `general`: se enciende el tercero (`AlarmaGeneral`).
 * - `repetida`: otro fallo con los tres ya encendidos. El núcleo no manda un evento propio.
 */
export type Alarma = 'piloto' | 'general' | 'repetida';

/** El efecto de una alarma, o `null` si solo se ve. */
export function efectoDeAlarma(
	alarma: Alarma,
	esCajaDelDistrito: boolean,
	ajustes: AjustesDeSonido
): IdEfecto | null {
	// Un piloto suelto no es para asustar: la máquina de escribir llega al final de la línea.
	if (alarma === 'piloto') return 'escribano_rechaza';
	if (!esCajaDelDistrito) return 'alarma_suave';
	if (ajustes.alarmaDistrito === 'solo_visual') return null;
	const conTimbre = ajustes.alarmaDistrito === 'timbre' && !ajustes.calma;
	// El timbre suena una vez por caja, con la alarma general: no se castiga dos veces.
	return conTimbre && alarma === 'general' ? 'alarma_general' : 'alarma_suave';
}

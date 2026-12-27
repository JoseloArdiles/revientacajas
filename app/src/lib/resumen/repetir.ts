// Repetir una caja que ya se abrió (plan 3.6: da la cuarta parte del botín).
//
// Solo se empieza al pulsar aquí. Un enlace copiado, volver atrás o la dirección de su rueda llevan a su resumen, que no
// cambia nada.
import { goto } from '$app/navigation';
import { juego } from '#lib/estado/juego.svelte.ts';
import type { VistaCaja } from '#lib/nucleo/motor.ts';
import { rutaDeRueda } from '#lib/rutas.ts';

/** La empieza y va a su cerradura. Si le faltan ruedas por descargar, se piden antes. */
export async function repetir(caja: Pick<VistaCaja, 'id' | 'parada'>): Promise<void> {
	await juego.jugar({ tipo: 'EmpezarCaja', parada: caja.parada, caja: caja.id });
	await goto(rutaDeRueda(caja));
}

/** Se pide abrir el enlace en otro sitio: entonces hace lo de cualquier enlace. */
export const enOtroSitio = (e: MouseEvent): boolean =>
	e.button !== 0 || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey;

// Contestar un reto, con la ayuda del compilador si lo hay (plan 2.4.5).
//
// Algunos retos se contestan escribiendo, y se puede acertar de una forma que el juego no tiene en su
// lista. En la web, esa respuesta se queda sin corregir. En el escritorio, el taller la compila y dice
// si funciona.
import { esEscritorio } from '../plataforma.ts';
import { estadoTaller, probarRespuesta } from '../taller.ts';
import type { Accion, Motor } from './motor.ts';

type Responder = Extract<Accion, { tipo: 'Responder' }>;

/**
 * La acción que hay que mandar al núcleo. Puede tardar un par de segundos, solo si hay que compilar: la
 * interfaz enseña «Lo estoy probando» mientras espera.
 */
export async function conElTaller(motor: Motor, accion: Responder): Promise<Responder> {
	if (!esEscritorio()) return accion;
	const porProbar = motor.para_el_taller(accion.reto, accion.respuesta);
	if (!porProbar) return accion;
	try {
		if ((await estadoTaller()).tipo !== 'Listo') return accion;
		const { vale } = await probarRespuesta(porProbar);
		return { ...accion, compilada: vale };
	} catch (e) {
		// Sin poder compilar se queda sin corregir, como en la web: no es culpa de quien juega.
		console.error('El taller no ha podido probar la respuesta:', e);
		return accion;
	}
}

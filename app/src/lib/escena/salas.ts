// En qué sala del Archivo Municipal se está. Es la única parada con dos (canon K21), y cada una tiene su decorado.
import type { Escena, VistaCaja } from '#lib/nucleo/motor.ts';

type Caja = Pick<VistaCaja, 'id' | 'sala' | 'acceso'>;

/**
 * La sala de lo que toca, a partir de las cajas de la parada en su orden: la de la caja por la que se va o, si se
 * cuenta una escena, donde pasa la escena. En las demás paradas, y con todo abierto, ninguna.
 */
export function salaQueToca(cajas: readonly Caja[], cuando?: Escena['cuando']): string | undefined {
	return cajaDe(cajas, cuando)?.sala ?? undefined;
}

function cajaDe(cajas: readonly Caja[], cuando: Escena['cuando'] | undefined): Caja | undefined {
	// Una secreta pasa donde la caja que la descubre.
	if (cuando?.tipo === 'Secreta' && cuando.tras) return cajas.find((c) => c.id === cuando.tras);
	switch (cuando?.tipo) {
		case 'AlLlegar':
			return cajas[0];
		case 'AntesDe':
		case 'Tras':
			return cajas.find((c) => c.id === cuando.caja);
		// Se acaba de abrir la caja del distrito, y ahí se sigue. La blindada no es de ninguna sala.
		case 'AlTerminar':
			return cajas.findLast((c) => c.sala);
		default:
			return cajas.find((c) => c.acceso === 'AMedias' || c.acceso === 'Disponible');
	}
}

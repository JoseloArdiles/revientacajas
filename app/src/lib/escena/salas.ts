// En qué sala se está, en las dos paradas que tienen varias, cada una con su decorado: el Archivo Municipal (canon K21) y el
// Banco Central, que se conoce de fuera adentro.
import type { Escena, VistaCaja } from '#lib/nucleo/motor.ts';

type Caja = Pick<VistaCaja, 'id' | 'parada' | 'sala' | 'acceso'>;

/**
 * La sala de lo que toca, a partir de las cajas de la parada en su orden: la de la caja por la que se va o, si se
 * cuenta una escena, donde pasa la escena. En las demás paradas, y en el Archivo con todo abierto, ninguna.
 */
export function salaQueToca(cajas: readonly Caja[], cuando?: Escena['cuando']): string | undefined {
	return delBanco(cajas, cuando) ?? cajaDe(cajas, cuando)?.sala ?? undefined;
}

/** En el Banco, la cámara se abre con la penúltima caja, y con la última se llega al final. */
function delBanco(cajas: readonly Caja[], cuando: Escena['cuando'] | undefined): string | undefined {
	// Estas dos solo pasan allí, y en un sitio cada una.
	if (cuando?.tipo === 'Giro') return 'camara';
	if (cuando?.tipo === 'Epilogo') return 'epilogo';
	if (cajas[0]?.parada !== 'banco') return undefined;
	const camara = cajas.length - 2;
	const dentro = (caja: string | undefined) => cajas.findIndex((c) => c.id === caja) >= camara;
	switch (cuando?.tipo) {
		case 'AlLlegar':
			return 'vestibulo';
		// Antes de la que abre la cámara se está todavía fuera.
		case 'AntesDe':
			return cajas.at(-1)?.id === cuando.caja ? 'camara' : 'vestibulo';
		case 'Tras':
			return dentro(cuando.caja) ? 'camara' : 'vestibulo';
		case 'AlTerminar':
			return 'camara';
		case 'Secreta':
			if (cuando.tras) return dentro(cuando.tras) ? 'camara' : 'vestibulo';
	}
	if (cajas.every((c) => c.acceso === 'Abierta')) return 'epilogo';
	return cajas[camara]?.acceso === 'Abierta' ? 'camara' : 'vestibulo';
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

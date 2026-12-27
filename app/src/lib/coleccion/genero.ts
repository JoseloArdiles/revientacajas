// Lo del mercado y la trastienda que hace falta también en otras pantallas (P34 y P35, plan 4.10). Qué se vende en cada
// sección, en `secciones.ts`. Qué hay, cuánto cuesta y si se tiene lo dice el núcleo.
import type { VistaCosmetico, VistaParada, VistaPartida, VistaTrastienda } from '#lib/nucleo/motor.ts';
import { monedas } from '#lib/textos.ts';

/** «Te faltan 110 monedas», o nada si llega. */
export function loQueFalta(precio: number, tiene: number): string | undefined {
	const faltan = precio - tiene;
	return faltan > 0 ? `Te ${faltan === 1 ? 'falta' : 'faltan'} ${monedas(faltan)}` : undefined;
}

/** Con qué se llega a un precio: lo que ya se puede jugar. */
export const comoSeJunta = ({ hoy }: Pick<VistaPartida, 'hoy'>): string =>
	hoy.golpe_del_dia === 'cerrado'
		? 'Cada caja que abras deja su botín'
		: 'Un golpe del día da unas 90';

export const PRECIO_SILENCIADOR = 30;
export const MAX_SILENCIADORES = 3;

export const silenciadores = (tiene: number): string =>
	`Silenciadores en el bolsillo: ${tiene} de ${MAX_SILENCIADORES}`;

/** El mercado y la trastienda se abren con el prólogo terminado: antes no hay ni botín ni a quién comprar. */
export const hayMercado = ({ paradas }: Pick<VistaPartida, 'paradas'>): boolean =>
	paradas.find((p) => p.parada === 0)?.estado === 'terminada';

/** Un sitio de la estantería: el trofeo y la parada que lo da al terminarla. El del Banco no tiene número. */
export interface Sitio {
	trofeo: VistaCosmetico;
	parada: VistaParada | undefined;
}

/**
 * La estantería. Los trofeos van en el catálogo por el orden de las paradas, uno por cada una. Los de las que aún no
 * tienen servicio no se enseñan: llegarán con ellas.
 */
export const estanteria = (
	{ paradas }: Pick<VistaPartida, 'paradas'>,
	{ cosmeticos }: Pick<VistaTrastienda, 'cosmeticos'>
): Sitio[] =>
	cosmeticos
		.filter((c) => c.cosmetico.categoria === 'trofeo')
		.map((trofeo, i) => ({ trofeo, parada: paradas.find((p) => p.parada === i) }))
		.filter(({ trofeo, parada }) => trofeo.tuyo || (parada && parada.estado !== 'sin_servicio'));

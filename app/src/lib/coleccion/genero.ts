// El género del Tuerto en palabras (P34 y P35, plan 4.10): qué se vende en cada sección y cómo se llama cada cosa.
// Qué hay, cuánto cuesta y si se tiene lo dice el núcleo.
import type {
	CategoriaCosmetico,
	Perfil,
	VistaCosmetico,
	VistaParada,
	VistaPartida,
	VistaTrastienda
} from '#lib/nucleo/motor.ts';
import { monedas, rango } from '#lib/textos.ts';

/** Lo que ya se ve al ponérselo: el anillo del dial y el pañuelo de la silueta. */
export type SeVe = Extract<CategoriaCosmetico, 'esmalte_dial' | 'panuelo'>;

export interface Seccion {
	categoria: SeVe;
	ruta: string;
	nombre: string;
	/** Para «Comprar el esmalte» y «¿Comprar el esmalte Cobalto?». */
	pieza: string;
	poner: string;
	quitar: string;
	/** Lo que se ve al probarlo, para quien no lo ve. */
	vistaPrevia: (nombre: string) => string;
}

/** Las secciones que ya se venden. Las demás llegan con sus sitios: placas, marcos, sonidos, Ferro… */
export const SECCIONES: [Seccion, Seccion] = [
	{
		categoria: 'esmalte_dial',
		ruta: '/mercado',
		nombre: 'Esmaltes del dial',
		pieza: 'esmalte',
		poner: 'Ponerlo en el dial',
		quitar: 'Quitarlo del dial',
		vistaPrevia: (nombre) => `Dial con el esmalte ${nombre}`
	},
	{
		categoria: 'panuelo',
		ruta: '/mercado?ver=panuelos',
		nombre: 'Pañuelos',
		pieza: 'pañuelo',
		poner: 'Ponérmelo',
		quitar: 'Quitármelo',
		vistaPrevia: (nombre) => `Tu silueta con el pañuelo ${nombre}`
	}
];

/**
 * Lo que se enseña en una sección: lo que está a la venta, lo que ya se compró y lo que se gana. Lo de serie no se
 * vende, y lo de paradas a las que no se ha llegado aún no ha salido al mostrador.
 */
export const enElPuesto = (todos: readonly VistaCosmetico[], { categoria }: Seccion): VistaCosmetico[] =>
	todos
		.filter((c) => c.cosmetico.categoria === categoria && !c.cosmetico.de_serie)
		.filter((c) => c.tuyo || c.a_la_venta || seGana(c))
		// Primero lo que se vende. `sort` no mueve lo demás de su orden, que es el del catálogo.
		.sort((a, b) => Number(seGana(a)) - Number(seGana(b)));

/** No está en venta para nadie: lo da una insignia o un rango. */
export const seGana = ({ cosmetico, insignia }: VistaCosmetico): boolean =>
	cosmetico.precio === undefined && (insignia !== null || cosmetico.rango !== undefined);

/** «Te faltan 110 monedas», o nada si llega. */
export function loQueFalta(precio: number, tiene: number): string | undefined {
	const faltan = precio - tiene;
	return faltan > 0 ? `Te ${faltan === 1 ? 'falta' : 'faltan'} ${monedas(faltan)}` : undefined;
}

/** Lo que pone en su etiqueta debajo del nombre: cómo está para quien mira. */
export function enLaEtiqueta(c: VistaCosmetico, tiene: number): string | undefined {
	if (c.puesto) return 'Puesto';
	if (c.tuyo) return 'Es tuyo';
	if (seGana(c)) return 'Se gana';
	return loQueFalta(c.cosmetico.precio ?? 0, tiene);
}

/** «Se gana con la insignia «Lija fina»». `insignia` es su nombre; de una secreta no se sabe. */
export function comoSeGana(c: VistaCosmetico, insignia: string | undefined, trato: Perfil['trato']): string {
	if (c.cosmetico.rango !== undefined) return `Se gana al llegar al rango «${rango(c.cosmetico.rango, trato)}»`;
	return insignia ? `Se gana con la insignia «${insignia}»` : 'Se gana con una insignia secreta';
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

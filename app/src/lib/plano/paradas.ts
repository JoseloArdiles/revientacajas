// Cómo va cada parada, para las dos vistas del plano (plan 4.5.1): cuentan lo mismo y con las mismas palabras, que son
// también su nombre para el lector de pantalla.
import type { DistritoDelIndice } from '#lib/nucleo/indice.ts';
import type { Parada, VistaParada, VistaPartida } from '#lib/nucleo/motor.ts';
import * as textos from '#lib/textos.ts';

export interface ParadaDelPlano {
	parada: Parada;
	nombre: string;
	estado: VistaParada['estado'];
	/** Se puede entrar. */
	enServicio: boolean;
	/** Se ha jugado ya en alguna de sus cajas. */
	empezada: boolean;
	/** Es donde se está: la caja a medias o la primera que se puede abrir. */
	aqui: boolean;
	/** Las cajas que hacen falta para su pestillo. La blindada va aparte: es opcional (canon K24 y d.2). */
	cajas: number;
	abiertas: number;
	/** Si tiene caja blindada, si ya está abierta. */
	blindada?: boolean;
	/** El pestillo de la cámara es dorado: todas sus llaves han estado pulidas. */
	dorado: boolean;
	/** Cuántas llaves suyas piden repaso. */
	repaso: number;
	/** Cómo va, en palabras. */
	comoVa: string;
	/** En la vista Plano se lee en pantalla. En las demás paradas lo dice solo el lector: sería la misma frase muchas veces. */
	seLee: boolean;
	/** Es la primera sin servicio: se cuenta cuándo llegará el tranvía. */
	promesa: boolean;
	/** El cartel de latón de la parada en la que se está. */
	cartel?: 'Empieza aquí' | 'Estás aquí';
}

/** Lo que se necesita del índice: qué paradas abren cada una. Sale del orden de los distritos (canon c.5). */
export type Orden = readonly (Pick<DistritoDelIndice, 'parada'> & { tras?: Parada[] })[];

const EN_SERVICIO: readonly VistaParada['estado'][] = ['abierta', 'convalidada', 'terminada'];

/** Donde se está: la caja a medias o la primera que se puede abrir. */
export const paradaActual = ({ cajas }: Pick<VistaPartida, 'cajas'>): Parada | undefined =>
	(cajas.find((c) => c.acceso === 'AMedias' && c.clase !== 'CajaBlindada') ??
		cajas.find((c) => c.acceso === 'Disponible' && c.clase !== 'CajaBlindada'))?.parada;

/** «1 llave pide repaso», «3 llaves piden repaso». */
export const pidenRepaso = (n: number): string => `${textos.llaves(n)} ${n === 1 ? 'pide' : 'piden'} repaso`;

type Partida = Pick<VistaPartida, 'paradas' | 'cajas'>;

/** Las 17 paradas, en el orden de la línea. */
export function paradasDelPlano(vista: Partida, aqui: Parada | undefined, orden: Orden = []): ParadaDelPlano[] {
	// Solo la primera sin servicio y la primera cerrada lo dicen en pantalla (plan 1.1.3).
	const sinServicio = vista.paradas.find((p) => p.estado === 'sin_servicio');
	const cerrada = vista.paradas.find((p) => p.estado === 'bloqueada');

	return vista.paradas.map((p) => {
		const todas = vista.cajas.filter((c) => c.parada === p.parada);
		const cajas = todas.filter((c) => c.clase !== 'CajaBlindada');
		const blindada = todas.find((c) => c.clase === 'CajaBlindada');
		const abiertas = cajas.filter((c) => c.acceso === 'Abierta').length;
		const enServicio = EN_SERVICIO.includes(p.estado);
		const estaAqui = p.parada === aqui;
		const empezada = todas.some((c) => c.acceso === 'Abierta' || c.acceso === 'AMedias');
		return {
			parada: p.parada,
			nombre: p.nombre,
			estado: p.estado,
			enServicio,
			empezada,
			aqui: estaAqui,
			cajas: cajas.length,
			abiertas,
			blindada: blindada && blindada.acceso === 'Abierta',
			dorado: p.pestillo === 'dorado',
			repaso: enServicio ? p.llaves_por_repasar : 0,
			comoVa: comoVa(vista, p, orden, { cajas: cajas.length, abiertas, empezada, estaAqui, blindada: blindada?.acceso === 'Abierta' }),
			seLee: enServicio || p.parada === 'banco' || p === sinServicio || p === cerrada,
			promesa: p === sinServicio,
			cartel: estaAqui ? (empezada ? 'Estás aquí' : 'Empieza aquí') : undefined
		};
	});
}

interface Cuenta {
	cajas: number;
	abiertas: number;
	empezada: boolean;
	estaAqui: boolean;
	blindada: boolean;
}

/** Cómo va una parada, en palabras. El dibujo del disco solo lo repite. */
function comoVa(vista: Partida, p: VistaParada, orden: Orden, { cajas, abiertas, empezada, estaAqui, blindada }: Cuenta): string {
	const enElBanco = p.parada === 'banco';
	const deTodas = `${abiertas} de ${textos.cuantasCajas(p.parada, cajas)}`;
	switch (p.estado) {
		case 'terminada':
			return `Terminada: ${deTodas}${blindada ? ' y la blindada' : ''}${p.pestillo === 'dorado' ? ', pestillo dorado' : ''}`;
		case 'convalidada':
			return 'Convalidada: falta su caja del distrito';
		case 'abierta':
			// El proyecto final se puede dejar a medias y retomarlo otra noche.
			if (enElBanco && empezada) return `En curso: ${deTodas}`;
			if (abiertas === 0 && !estaAqui) return 'Disponible';
			return enElBanco ? deTodas : `${abiertas} de ${textos.cuantos(cajas, 'caja abierta', 'cajas abiertas')}`;
		case 'bloqueada':
			return enElBanco ? CON_LOS_15 : `Se abre al terminar ${textos.lista(antesDe(vista, p, orden))}`;
		case 'sin_servicio':
			return enElBanco ? CON_LOS_15 : 'Sin servicio todavía';
	}
}

const CON_LOS_15 = 'Se abre con los 15 pestillos retirados';

/**
 * Las paradas que la abren. No es siempre la de antes: el Gran Hotel se abre tras el Casino, y no tras el Ayuntamiento.
 * Mientras el índice se descarga, la de antes.
 */
function antesDe({ paradas }: Partida, p: VistaParada, orden: Orden): string[] {
	const tras = orden.find((d) => d.parada === p.parada)?.tras;
	const suyas = paradas.filter((otra) => tras?.includes(otra.parada));
	const antes = paradas[paradas.indexOf(p) - 1];
	return (suyas.length > 0 ? suyas : antes ? [antes] : []).map((otra) => otra.nombre);
}

/** Hay varias paradas sin empezar que ya se pueden abrir: da igual por cuál se siga (plan 4.5.1). */
export const sePuedeElegir = (paradas: readonly ParadaDelPlano[]): boolean =>
	paradas.filter((p) => p.estado === 'abierta' && !p.empezada).length > 1;

/**
 * Las flechas recorren la línea, y `Inicio` y `Fin` van a las puntas. Vale para cualquiera de las dos vistas: son la
 * misma lista de enlaces.
 */
export function recorrer(e: KeyboardEvent & { currentTarget: HTMLElement }): void {
	const enlaces = [...e.currentTarget.querySelectorAll('a')];
	const cual = enlaces.indexOf(document.activeElement as HTMLAnchorElement);
	const adonde = {
		ArrowDown: cual + 1,
		ArrowRight: cual + 1,
		ArrowUp: cual - 1,
		ArrowLeft: cual - 1,
		Home: 0,
		End: enlaces.length - 1
	}[e.key];
	if (cual === -1 || adonde === undefined || e.ctrlKey || e.altKey || e.metaKey) return;
	e.preventDefault();
	enlaces[adonde]?.focus();
}

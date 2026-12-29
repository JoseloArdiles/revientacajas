// Lo que se apunta en el diario de sesión: una entrada por cada acción y por cada cosa que solo sabe la
// interfaz, como cuánto se miró una lámina (plan 7.6.8).
import type {
	Explicacion as VistaExplicacion,
	LaminaVista,
	PlanVisto,
	Taller
} from '#lib/nucleo/generado/hechos.d.ts';
import type {
	Accion,
	AjustesDeJuego,
	Asunto,
	ClaseCaja,
	Evento,
	MedidaRueda,
	Parada,
	Resultado,
	Veredicto,
	VistaExpediente,
	VistaPartida
} from '#lib/nucleo/motor.ts';

/** La caja o la ronda que hay delante. */
export interface Sitio {
	caja: string | null;
	clase: ClaseCaja | null;
	ronda: Asunto | null;
	/** Ya se había abierto antes. */
	repetida: boolean;
	/** La caja ya está abierta, o la ronda hecha: queda el resumen. */
	terminada: boolean;
	alineadas: number;
	total: number;
	/** `null` donde no hay alarmas. */
	pilotos: number | null;
	marcha_baja: boolean;
}

/** Cómo está la partida: lo justo para saber qué ha cambiado con cada acción. */
export interface Foto {
	monedas: number;
	ajustes: AjustesDeJuego;
	llaves_del_repaso: number;
	/** Las paradas con la caja blindada abierta. */
	blindadas: Parada[];
	sitio: Sitio | null;
}

/** Cómo estaba la partida al empezar la sesión. */
export interface Comienzo {
	/** Los días que hace que empezó: 0 es hoy. */
	dias: number;
	/** Los días desde la última vez que se jugó. `null` si es la primera. */
	ausencia: number | null;
	/** Las noches trabajadas, contando esta. */
	noches: number;
	minutos: number;
	prologo: boolean;
	/** Las paradas terminadas, sin contar el prólogo. */
	distritos: number;
	/** El ancho de la ventana, en píxeles. */
	ancho: number;
}

/** De la explicación, que es larga y sale siempre igual, solo lo que se decidió. */
export interface Explicado {
	tipo: 'ExplicacionLista';
	reto: string;
	veredicto: Veredicto;
	malentendido: string | null;
	/** Si se acertó el porqué, cuando se preguntó. */
	porque: boolean | null;
	/** La lámina del reto, si tiene: antes de contestar no se sabe. */
	guion: string | null;
}
export type EventoApuntado = Exclude<Evento, { tipo: 'ExplicacionLista' }> | Explicado;

/** Los tiempos, en milisegundos y sin redondear: esto no sale del equipo. */
type ConTiempo<T extends { tiempo_s: number }> = Omit<T, 'tiempo_s'> & { tiempo_ms: number };

export type Apunte =
	| { que: 'inicio'; comienzo: Comienzo; foto: Foto }
	| {
			que: 'accion';
			accion: Accion;
			/** El minuto que se le dijo al motor: con él se puede repetir la partida entera. */
			minuto: number;
			eventos: EventoApuntado[];
			medida: MedidaRueda | null;
			foto: Foto;
	  }
	/** Una acción que el motor no ha querido hacer. */
	| { que: 'rechazo'; accion: Accion; minuto: number; motivo: string }
	/** Al salir del plan del Jefe. */
	| ({ que: 'plan' } & ConTiempo<PlanVisto>)
	/** Al cerrar el resultado de una rueda. */
	| ({ que: 'explicacion'; reto: string; ficha_ms: number } & Omit<
			VistaExplicacion,
			'rueda' | 'ficha_s'
	  >)
	/** Al cerrar una lámina abierta fuera del resultado. `de_la_llave`: es la del concepto de la rueda que hay delante. */
	| ({ que: 'lamina'; de_la_llave?: boolean } & ConTiempo<LaminaVista>)
	/** El juego ofreció una pista. */
	| { que: 'pista_ofrecida'; aceptada: boolean }
	/** Al cerrar un reto de código de verdad. */
	| ({ que: 'taller' } & ConTiempo<Taller>)
	/** Una pantalla de error del sistema: `P28-5` en `P14`. */
	| { que: 'error'; error: string; pantalla: string }
	/** Lo que tardó en verse la primera pantalla. */
	| { que: 'arranque'; ms: number };

/** Un apunte con su momento: los milisegundos desde que empezó la sesión. */
export type Entrada = Apunte & { t: number };

export function fotografiar(vista: VistaPartida): Foto {
	return {
		monedas: vista.monedas,
		ajustes: vista.ajustes,
		llaves_del_repaso: vista.hoy.llaves_del_repaso,
		blindadas: vista.cajas
			.filter((c) => c.clase === 'CajaBlindada' && c.acceso === 'Abierta')
			.map((c) => c.parada),
		sitio: sitioDe(vista)
	};
}

function sitioDe({ en_juego: enJuego }: VistaPartida): Sitio | null {
	if (!enJuego) return null;
	const { caja, ronda, abierta, cerradura } = enJuego;
	const sitio = {
		caja: caja?.id ?? null,
		clase: caja?.clase ?? null,
		ronda,
		repetida: caja?.acceso === 'Abierta',
		terminada: abierta
	};
	if (cerradura.tipo === 'Taquilla') {
		// La del prólogo no tiene ruedas: o se abre o no.
		const alineadas = abierta ? 1 : 0;
		return { ...sitio, alineadas, total: 1, pilotos: null, marcha_baja: false };
	}
	return {
		...sitio,
		alineadas: cerradura.alineadas,
		total: cerradura.ruedas.length,
		pilotos: cerradura.pilotos,
		marcha_baja: cerradura.marcha === 'baja'
	};
}

const MINUTOS_POR_DIA = 24 * 60;

/** `minuto` es el de ahora: la vista todavía cuenta desde la última vez que se jugó. */
export function comienzo(
	vista: VistaPartida,
	expediente: VistaExpediente,
	minuto: number,
	ancho: number
): Comienzo {
	const hoy = Math.floor((minuto - vista.ajustes.inicio_dia * 60) / MINUTOS_POR_DIA);
	const { diario, noches_trabajadas: noches, minutos } = expediente;
	const ultimo = diario.at(-1)?.dia;
	// Los días más antiguos se guardan sumados en uno, que no sale en el diario: son más de un año.
	const primero = noches > diario.length ? -Infinity : (diario[0]?.dia ?? hoy);
	const terminada = (estado: string) => estado === 'terminada' || estado === 'convalidada';
	return {
		dias: Math.min(Math.max(0, hoy - primero), 9999),
		ausencia: ultimo === undefined ? null : Math.max(0, hoy - ultimo),
		noches: noches + (ultimo === hoy ? 0 : 1),
		minutos,
		prologo: vista.paradas.some((p) => p.parada === 0 && terminada(p.estado)),
		distritos: vista.paradas.filter((p) => p.parada !== 0 && terminada(p.estado)).length,
		ancho
	};
}

/** Lo que se apunta de una acción que ha salido bien. */
export function deAccion(accion: Accion, minuto: number, resultado: Resultado): Apunte {
	return {
		que: 'accion',
		accion,
		minuto,
		eventos: resultado.eventos.map(aligerar),
		medida: resultado.medida,
		foto: fotografiar(resultado.vista)
	};
}

function aligerar(evento: Evento): EventoApuntado {
	if (evento.tipo !== 'ExplicacionLista') return evento;
	const { veredicto, partes, conjunto, porque, guion } = evento.explicacion;
	const idea = [...partes, ...(conjunto ? [conjunto] : [])].find((p) => p.malentendido);
	return {
		tipo: 'ExplicacionLista',
		reto: evento.reto,
		veredicto,
		malentendido: idea?.malentendido ?? null,
		porque: porque?.bien ?? null,
		guion
	};
}

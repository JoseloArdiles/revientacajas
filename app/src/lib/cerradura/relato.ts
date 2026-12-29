// Lo que se cuenta después de probar (plan 4.7.1): el titular y las frases de debajo. Los eventos dicen qué ha
// pasado; aquí se pone en palabras. Es lo mismo que dice el anunciador, pero con más detalle.
import type {
	Evento,
	Explicacion,
	Respuesta,
	Veredicto,
	VistaPartida
} from '#lib/nucleo/motor.ts';
import { enLaMesa } from '#lib/ronda/rondas.ts';
import * as textos from '#lib/textos.ts';

export interface LoQueHaPasado {
	explicacion: Explicacion;
	/** `null`: «No lo sé todavía». */
	respuesta: Respuesta | null;
	eventos: readonly Evento[];
	antes: VistaPartida;
	despues: VistaPartida;
	/** Lo que valía la rueda sin haber pedido ninguna pista, si se sabe. */
	valia?: number;
	/** Quién vende las pistas en esta caja: «El Tuerto» o, en el prólogo, «El Jefe». */
	quienVende: string;
}

export interface Relato {
	titulo: string;
	tono: 'bien' | 'mal' | 'neutro';
	/** Con su punto: se leen seguidas. */
	frases: string[];
	/** Cuándo vuelve la rueda, si no se ha alineado. Va junto a los botones. */
	vuelve?: string;
}

const TONOS: Record<Veredicto, Relato['tono']> = {
	Abierta: 'bien',
	AbiertaConNota: 'bien',
	Casi: 'neutro',
	Alarma: 'mal',
	Desconocida: 'neutro',
	NoLoSe: 'neutro'
};

export function relato(pasado: LoQueHaPasado): Relato {
	const { explicacion, respuesta, eventos } = pasado;
	const { veredicto, porque } = explicacion;
	const busca = <T extends Evento['tipo']>(tipo: T) =>
		eventos.find((e): e is Extract<Evento, { tipo: T }> => e.tipo === tipo);

	const conDudas = !!porque && !porque.bien;
	const alineada = busca('RuedaAlineada');
	const frases: (string | null | undefined)[] = [];

	if (veredicto === 'NoLoSe') frases.push('Mejor decirlo que adivinar. Vamos a mirarlo juntos');
	if (veredicto === 'Casi') frases.push(porQueCasi(respuesta, explicacion));
	if (veredicto === 'Desconocida') {
		frases.push('Mira las que sí valen', 'Esto no cuenta como un fallo');
	}
	if (conDudas) frases.push(`La razón era otra: ${porque.razon_buena}`);

	if (busca('SilenciadorGastado')) {
		if (veredicto === 'Alarma') frases.push('El silenciador ha evitado la alarma');
		if (veredicto === 'Casi') frases.push('El silenciador se ha gastado');
	}
	frases.push(...laAlarma(pasado));

	const botin = busca('BotinALaBolsa')?.monedas;
	if (botin) frases.push(`+${textos.monedas(botin)} a la bolsa${conDudas ? ' (la mitad)' : ''}`);
	if (botin && !conDudas) frases.push(loQueSeQuedan(pasado, botin));
	// En la mesa de trabajo no hay un total: siempre queda otra.
	const sinFin = enLaMesa(pasado.despues.en_juego?.ronda);
	if (alineada && alineada.alineadas === alineada.total && !sinFin) {
		frases.push('Todas las ruedas están alineadas');
	}

	const espera = busca('RuedaEnEspera');
	const vuelve = espera
		? `Esta rueda volverá ${sinFin ? 'dentro de poco' : `después de la rueda ${espera.vuelve_tras}`}, con otro código.`
		: !alineada && vuelveAhora(pasado)
			? 'Esta rueda vuelve ahora, con otro código.'
			: undefined;

	return {
		titulo: conDudas ? `${textos.VEREDICTOS[veredicto]} con dudas` : textos.VEREDICTOS[veredicto],
		tono: TONOS[veredicto],
		frases: frases.filter((f) => !!f).map((f) => textos.frases(f)),
		vuelve
	};
}

/** En «¿Compila?» hay dos números: se ha acertado el primero y no el segundo. Si se pide la línea, hay un tercero. */
function porQueCasi(respuesta: Respuesta | null, { partes }: Explicacion): string {
	if (respuesta?.tipo === 'Compila') return 'Has visto que compila, pero no imprime eso';
	if (respuesta?.tipo === 'NoCompila') {
		return partes[1]?.estado.startsWith('Bien')
			? 'Has visto que no compila y por qué, pero la línea es otra'
			: 'Has visto que no compila, pero el motivo es otro';
	}
	if (respuesta?.tipo === 'Bug') return 'De la línea y el arreglo, uno está bien y el otro no';
	return 'Una parte está bien, pero falta la otra';
}

function laAlarma({ eventos, antes, despues }: LoQueHaPasado): (string | null)[] {
	const aprendiz = despues.ajustes.dificultad === 'aprendiz';
	const noCuesta = aprendiz ? 'En Aprendiz no cuesta nada: es solo un aviso' : null;
	const general = eventos.find((e) => e.tipo === 'AlarmaGeneral');
	if (general) {
		const bolsa = laBolsa(despues);
		const perdida =
			general.bolsa_perdida > 0
				? textos.frases(
						`La bolsa se queda en ${textos.monedas(bolsa)} (tenía ${textos.numero(laBolsa(antes))})`,
						'No volverá a bajar en esta caja'
					)
				: null;
		return ['Alarma general', noCuesta ?? perdida];
	}
	const piloto = eventos.find((e) => e.tipo === 'PilotoEncendido');
	if (piloto) return ['Ha saltado la alarma', textos.alarmas(piloto.pilotos), noCuesta];
	return [];
}

function loQueSeQuedan({ valia, quienVende }: LoQueHaPasado, botin: number): string | null {
	if (!valia || valia <= botin) return null;
	return `${quienVende} se quedó ${textos.numero(valia - botin)} de las ${textos.numero(valia)}`;
}

const laBolsa = ({ en_juego }: VistaPartida): number =>
	en_juego?.cerradura.tipo === 'Ruedas' ? en_juego.cerradura.bolsa : 0;

const laRueda = ({ en_juego }: VistaPartida): number | null =>
	en_juego?.cerradura.tipo === 'Ruedas' ? en_juego.cerradura.rueda : null;

/** No quedaba otra por jugar: la siguiente es la misma. */
const vuelveAhora = ({ antes, despues }: LoQueHaPasado): boolean =>
	laRueda(antes) !== null && laRueda(antes) === laRueda(despues);

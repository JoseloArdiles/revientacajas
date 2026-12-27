// Lo que se dice en la ficha de un distrito y en los resúmenes (plan 4.5.2, 4.8.1 y 4.8.2). Va aparte de `textos.ts`,
// que se descarga con la portada: esto solo hace falta al abrir una parada.
import type { NombreIcono } from '#lib/interfaz/iconos.ts';
import type { Parada, VistaCaja, VistaParada, VistaPartida, VistaResumen } from '#lib/nucleo/motor.ts';
import { cuandoVuelve } from '#lib/ronda/rondas.ts';
import { cualCaja, cuantos, lista, minuscula, numero, pista } from '#lib/textos.ts';

export type Composicion = NonNullable<VistaResumen['composicion']>;
export type RuedaHecha = VistaResumen['ruedas'][number];
type Cobro = VistaResumen['cobro'];

// --- Las cajas ----------------------------------------------------------------------------------

/** La blindada es opcional: no cuenta en «Caja 2 de 4» ni hace falta para el pestillo (canon d.2). */
export const esOpcional = ({ clase }: Pick<VistaCaja, 'clase'>): boolean => clase === 'CajaBlindada';

/**
 * La caja que toca, de las de una parada: la que está a medias o la primera que se pueda abrir. Con la parada
 * convalidada o el examen aprobado, la del distrito no espera a las demás y va delante de ellas.
 */
export function laQueToca(cajas: readonly VistaCaja[]): VistaCaja | undefined {
	const obligatorias = cajas.filter((c) => !esOpcional(c));
	const listas = obligatorias.filter((c) => c.acceso === 'Disponible');
	return (
		obligatorias.find((c) => c.acceso === 'AMedias') ??
		listas.find((c) => c.clase === 'Sala' || c.clase === 'Distrito') ??
		listas[0]
	);
}

/** Una caja que ya se abrió se está jugando otra vez, y se ha dejado a medias. */
export function seEstaRepitiendo(vista: VistaPartida | undefined, caja: VistaCaja): boolean {
	const puesta = vista?.en_juego;
	return caja.acceso === 'Abierta' && puesta?.caja?.id === caja.id && !puesta.abierta;
}

const enRuedas = ({ cuantas, total }: VistaCaja['ruedas']): string | undefined =>
	total > 0 ? `${cuantas} de ${cuantos(total, 'rueda', 'ruedas')}` : undefined;

/** «abierta, 4 de 4 ruedas», «a medias, 2 de 5 ruedas», «te espera». En el Banco Central, las fases se terminan. */
export function comoVa(caja: VistaCaja, repitiendo = false): string {
	switch (caja.acceso) {
		case 'Abierta': {
			const como = caja.parada === 'banco' ? 'terminada' : 'abierta';
			const cual = caja.escrita ? `${como} y escrita en el taller` : como;
			return [cual, repitiendo ? 'la estás repitiendo' : enRuedas(caja.ruedas)].filter(Boolean).join(', ');
		}
		case 'AMedias':
			return ['a medias', enRuedas(caja.ruedas)].filter(Boolean).join(', ');
		case 'Disponible':
			return 'te espera';
		case 'Bloqueada':
			return 'se abre después';
	}
}

export const ICONO_DE_CAJA: Record<VistaCaja['acceso'], NombreIcono> = {
	Abierta: 'exito',
	AMedias: 'dial',
	Disponible: 'dial',
	Bloqueada: 'candado'
};

/** «Caja blindada: sin abrir» (canon d.2). */
export const comoVaLaBlindada = ({ acceso }: Pick<VistaCaja, 'acceso'>): string =>
	`Caja blindada: ${acceso === 'Abierta' ? 'abierta' : acceso === 'AMedias' ? 'a medias' : 'sin abrir'}`;

/** Se dice siempre que sale: que nadie crea que se ha dejado algo. */
export const OPCIONAL = 'Es opcional: no hace falta para retirar el pestillo.';

/** Lo que da repetir. En el Banco Central no hay cajas, sino fases. */
export const queDaRepetir = (parada: Parada): string =>
	`Repetir una ${parada === 'banco' ? 'fase' : 'caja'} da la cuarta parte del botín, sin prima. La llave que toque repasar cuenta igual.`;

// --- La parada ----------------------------------------------------------------------------------

/** Lo primero que se lee en la ficha: por dónde se va. */
export function loQueTocaEn(
	parada: Pick<VistaParada, 'parada' | 'estado' | 'pestillo'>,
	cajas: readonly VistaCaja[]
): { titulo: string; detalle?: string } {
	const siguiente = laQueToca(cajas);
	if (parada.estado === 'terminada' && parada.parada === 'banco') {
		return { titulo: 'El golpe del siglo está hecho', detalle: 'Aquí sigue todo, para volver cuando apetezca.' };
	}
	if (parada.estado === 'terminada') {
		return parada.parada === 0
			? { titulo: 'Prólogo terminado', detalle: 'El tranvía ya te espera.' }
			: { titulo: `Pestillo ${parada.parada} retirado` };
	}
	if (parada.estado === 'convalidada') {
		return { titulo: 'Parada convalidada', detalle: 'El pestillo pide su caja del distrito, cuando quieras.' };
	}
	const enElBanco = parada.parada === 'banco';
	if (!siguiente || cajas.every((c) => c.acceso === 'Disponible' || c.acceso === 'Bloqueada')) {
		return enElBanco
			? { titulo: 'La puerta ya no tiene pestillos', detalle: 'Primero, el plan. Después, las fases, en orden.' }
			: { titulo: 'Parada nueva', detalle: 'Primero, el plan del Jefe. Después, las cajas, en orden.' };
	}
	const quedan = siguiente.ruedas.total - siguiente.ruedas.cuantas;
	return {
		titulo: `Ahora toca la ${minuscula(cualCaja(siguiente))}`,
		detalle:
			siguiente.acceso === 'AMedias' && quedan > 0
				? `«${siguiente.nombre}». La dejaste a medias: ${quedan === 1 ? 'te queda' : 'te quedan'} ${cuantos(quedan, 'rueda', 'ruedas')}.`
				: `«${siguiente.nombre}».`
	};
}

/** El botón que lleva a otra parada: «Empezar El Puerto», «Seguir en El Puerto», «Ir al Banco Central». */
export function irA({ parada, nombre }: Pick<VistaParada, 'parada' | 'nombre'>, sinEmpezar: boolean): string {
	if (parada === 'banco') return 'Ir al Banco Central';
	return sinEmpezar ? `Empezar ${nombre}` : `Seguir en ${nombre}`;
}

/** «Para dorarlo, pule las 9 llaves del distrito. Llevas 2.» El dorado no se pierde. */
export function paraDorarlo(pestillo: VistaParada['pestillo'], pulidas: number, llaves: number): string {
	if (pestillo === 'dorado') return 'Está dorado: has pulido todas las llaves del distrito.';
	const llevas = pulidas === 0 ? 'Todavía no llevas ninguna' : `Llevas ${numero(pulidas)}`;
	return `Para dorarlo, pule las ${cuantos(llaves, 'llave', 'llaves')} del distrito. ${llevas}.`;
}

/** «7 talladas y 2 pulidas», de las llaves de una parada. */
export function cuantasDeCada(llaves: readonly { talla: string }[]): string {
	const de = (...tallas: string[]) => llaves.filter((ll) => tallas.includes(ll.talla)).length;
	const partes: [number, string, string][] = [
		[de('pulida', 'consolidada'), 'pulida', 'pulidas'],
		[de('tallada'), 'tallada', 'talladas'],
		[de('en_bruto'), 'en bruto', 'en bruto']
	];
	return lista(partes.flatMap(([n, una, varias]) => (n > 0 ? [cuantos(n, una, varias)] : [])));
}

// --- El botín -----------------------------------------------------------------------------------

/** Lo más que se podía ganar: todas las ruedas limpias y la prima entera. */
export const botinPosible = ({ valian, prima_posible }: Composicion): number => valian + prima_posible;

export interface TrozoDeBotin {
	clase: 'ruedas' | 'prima' | 'tropiezos' | 'pistas';
	monedas: number;
	/** «Por tropiezos: −9». */
	texto: string;
}

/** Los trozos de la barra (CMP-05): primero lo ganado y después lo que se ha quedado por el camino. */
export function trozosDelBotin(composicion: Composicion, cobro: Cobro, alarmas: number): TrozoDeBotin[] {
	const { valian, por_tropiezos, por_pistas, porcentaje_de_prima } = composicion;
	const trozos: TrozoDeBotin[] = [
		{ clase: 'ruedas', monedas: cobro.bolsa, texto: `Ruedas: ${numero(cobro.bolsa)} de ${numero(valian)}` },
		{
			clase: 'prima',
			monedas: cobro.prima,
			texto: `Prima: +${numero(cobro.prima)} (${alarmas === 0 ? 'sin alarmas' : cuantos(alarmas, 'alarma', 'alarmas')}: +${porcentaje_de_prima} %)`
		},
		{ clase: 'tropiezos', monedas: por_tropiezos, texto: `Por tropiezos: −${numero(por_tropiezos)}` },
		{ clase: 'pistas', monedas: por_pistas, texto: `Por pistas: −${numero(por_pistas)}` }
	];
	return trozos.filter((t) => t.clase === 'ruedas' || t.monedas > 0);
}

/** «Con pista: 1 (estetoscopio). Volvieron: 1.» */
export function comoFueron(ruedas: readonly RuedaHecha[]): string[] {
	const conPista = ruedas.filter((r) => r.pista > 0);
	const cuales = [...new Set(conPista.map((r) => r.pista))].sort().map((nivel) => minuscula(pista(nivel)));
	const volvieron = ruedas.filter((r) => r.intentos > 1).length;
	return [
		...(conPista.length > 0 ? [`Con pista: ${conPista.length} (${cuales.join(', ')}).`] : []),
		...(volvieron > 0 ? [`Volvieron: ${volvieron}.`] : [])
	];
}

/** Cómo fue una rueda: «a la primera», «volvió 2 veces, con rayos X». */
export function comoFue({ intentos, pista: nivel }: Pick<RuedaHecha, 'intentos' | 'pista'>): string {
	const vuelta = intentos <= 1 ? 'a la primera' : `volvió ${cuantos(intentos - 1, 'vez', 'veces')}`;
	return nivel > 0 ? `${vuelta}, con ${nivel === 1 ? 'el ' : nivel === 3 ? 'la ' : ''}${minuscula(pista(nivel))}` : vuelta;
}

export interface LoQueCosto {
	/** Con sus marcas. */
	nombres: string[];
	vuelve: string;
}

/**
 * Los conceptos de las ruedas que volvieron, con el día en que se repasa el primero. `llaves` va en paralelo con
 * `ruedas`: dice de qué concepto es cada una.
 */
export function loQueCosto(
	{ ruedas, llaves: cambios }: Pick<VistaResumen, 'ruedas' | 'llaves'>,
	llaves: readonly string[],
	nombreDe: (concepto: string) => string | undefined,
	hoy: number
): LoQueCosto | undefined {
	const conceptos = [...new Set(ruedas.flatMap((r, i) => (r.intentos > 1 ? (llaves[i] ?? []) : [])))];
	if (conceptos.length === 0) return undefined;
	const dias = cambios.filter((c) => conceptos.includes(c.concepto)).map((c) => c.proximo_repaso);
	const primero = dias.length > 0 ? cuandoVuelve(Math.min(...dias), hoy) : undefined;
	const lo = conceptos.length === 1 ? 'Lo' : 'Los';
	return {
		nombres: conceptos.map((c) => nombreDe(c) ?? c),
		vuelve: !primero
			? ''
			: primero === 'hoy'
				? `${lo} puedes repasar hoy mismo, con otro código.`
				: `${lo} repasarás ${primero}, con otro código.`
	};
}

/** Lo que dice Reme cuando algo ha costado. Según la caja, una u otra: así no se repite siempre la misma. */
const REME = [
	'La rueda que volvió es la que más se te va a quedar. Palabra de telegrafista.',
	'Fallar y volver a probar deja más huella que acertar a la primera. Me pasó con el morse.',
	'Apunta la que más te haya costado. Dentro de unos días te parecerá otra.'
];
export const loQueDiceReme = (caja: string): string =>
	REME[[...caja].reduce((suma, letra) => suma + letra.charCodeAt(0), 0) % REME.length]!;

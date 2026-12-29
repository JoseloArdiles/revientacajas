// La puesta en escena (plan 4.15.4, 5.7 y 6.5.4): de lo que ha pasado, a cómo se cuenta.
//
// El núcleo contesta a cada acción con una lista de eventos. Aquí se convierten en **pasos**: qué se enseña
// y cuánto dura, qué suena, qué cambia en la música y qué se le lee a quien usa lector de pantalla. Nunca se
// decide *qué* ha pasado. Es una función pura: no toca la pantalla ni el sonido. De ponerlos en marcha se
// encarga `director.ts`.
//
// Las reglas, todas del plan:
//
// - Fallar enseña: la explicación es siempre el primer paso y no espera a ningún adorno.
// - Todo lo de un mismo golpe se anuncia junto y una sola vez, al empezar. Lo que se añade después lo dice el
//   resumen, que se lee entero.
// - Tras la última rueda hay algo que leer, así que la caja no se abre sola: espera a «Girar la manivela».
import type { AjustesDeSonido } from '#lib/audio/ajustes-sonido.ts';
import { efectoDeAlarma } from '#lib/audio/alarmas.ts';
import type { MomentoDelJuego } from '#lib/audio/musica.ts';
import type { IdEfecto } from '#lib/audio/tipos.ts';
import type { Resuelto } from '#lib/estado/ajustes.svelte.ts';
import type { Valores } from '#lib/estado/catalogo.ts';
import type { ClaseCaja, Evento, VistaInsignia, VistaPartida } from '#lib/nucleo/motor.ts';
import * as textos from '#lib/textos.ts';

export type Movimiento = Resuelto['movimiento'];

/** Un evento de un tipo: `De<'RuedaAlineada'>`. */
export type De<T extends Evento['tipo']> = Extract<Evento, { tipo: T }>;

export interface SonidoDelPaso {
	id: IdEfecto;
	/** Cuál de sus variaciones, si no la decide el azar (la puerta de esa caja, el metal de esa insignia). */
	cual?: number;
	/** Los milisegundos desde que empieza el paso. */
	en: number;
	/** Suena también si se salta la animación antes de llegar a él. */
	siempre?: boolean;
}

/** Lo que cambia en la música. Lo que falta se queda como está. */
export interface CambioDeMusica {
	momento?: MomentoDelJuego;
	/** Una respuesta incorrecta: la melodía baja un momento. */
	fallo?: boolean;
	/** Se abre (o se cierra) algo que leer: toda la música se aparta. */
	leyendo?: boolean;
}

export interface Paso {
	/** Lo que hay que enseñar. */
	evento: Evento;
	/** Lo que dura, en milisegundos. Con 0 aparece sin más y el siguiente llega a la vez. */
	duracion: number;
	sonidos: SonidoDelPaso[];
	musica: CambioDeMusica;
	/** Lo que se le lee a quien usa lector de pantalla. */
	anuncio: string | null;
	/** Antes de este paso hay que esperar a que se pulse «Girar la manivela». */
	espera: boolean;
	/** Hay que verlo ya: si llega con otros pasos a medias, esos se acaban de golpe. */
	urge: boolean;
}

export interface LoQueHaPasado {
	/** Los del `Resultado` del núcleo, en su orden. */
	eventos: readonly Evento[];
	/** La vista de antes de la acción. */
	antes: VistaPartida;
	/** La vista del `Resultado`. Dice también si es la caja del distrito, que tiene otra alarma. */
	despues: VistaPartida;
	movimiento: Movimiento;
	/** El ajuste «La apertura»: sin él, completa en las cajas del distrito. */
	ajusteApertura?: Valores['apertura'];
	sonido: AjustesDeSonido;
	/** Para decir el nombre de las insignias: `() => motor.estuche()`. Solo se pide si se consigue alguna. */
	insignias?: () => readonly VistaInsignia[];
}

/**
 * Lo que dura cada cosa con «Completas» y con «Reducidas», en milisegundos (plan 5.7.3 y 5.7.5). Con
 * «Mínimas», nada dura. Los comentarios dicen qué token del tema es, si lo hay.
 */
const DURA = {
	/** Aparece una ficha o un bocadillo: `--dur-base`. Reducido, todo son fundidos de `--dur-rapida`. */
	ficha: [200, 120],
	rueda: [240, 120],
	/** Dos latidos de 500 ms (K58). Reducido, el piloto no late. */
	piloto: [1000, 0],
	alarmaGeneral: [1500, 0],
	/** La cifra sube. Reducido, se pone directamente el valor final. */
	monedas: [600, 0],
	/** La escala, 160 ms, y el destello del metal, 400. */
	insignia: [560, 120],
	/** El grabado pasa a pan de oro, como se rellena una barra: `--dur-media`. */
	pestilloDorado: [320, 120],
	aperturaCorta: [800, 200],
	/** `--dur-escena` (K59). */
	aperturaCompleta: [2600, 200],
	nada: [0, 0]
} as const;

/** Qué puerta suena y qué insignia: el orden de sus variaciones en `contenido/sonidos.toml`. */
const PUERTAS: ClaseCaja[] = [
	'Taquilla',
	'Hucha',
	'CajaFuerte',
	'CajaBlindada',
	'Sala',
	'Distrito'
];
const METALES: VistaInsignia['metal'][] = ['hierro', 'laton', 'plata', 'pan_de_oro'];

// ----------------------------------------------------------------------------------------------------
// Cómo se enseña cada evento
// ----------------------------------------------------------------------------------------------------

/** Cómo se enseña un evento. Lo que falta es que no hay: ni sonido, ni música, ni nada que decir. */
interface Toma {
	dura?: readonly [completas: number, reducidas: number];
	sonidos?: SonidoDelPaso[];
	musica?: CambioDeMusica;
	/** Una frase o varias, sin el punto final. Se juntan con las del resto del golpe. */
	anuncio?: string | null;
}

/** Un golpe: los eventos que se cuentan seguidos, con lo que hace falta saber para contarlos. */
interface Golpe extends LoQueHaPasado {
	/** Es la caja del distrito. */
	distrito: boolean;
	/** El evento con el que se abre la caja, si se abre en este golpe. */
	apertura?: Evento;
	/** Detrás de este golpe queda «Girar la manivela». */
	quedaLaManivela: boolean;
	/** Se ha fallado con los tres pilotos ya encendidos. */
	alarmaRepetida: boolean;
}

function busca<T extends Evento['tipo']>(g: Golpe, tipo: T): De<T> | undefined {
	return g.eventos.find((e): e is De<T> => e.tipo === tipo);
}

/** Lo que tarda en oírse la linterna, en milisegundos: después del timbre del Escribano, si lo hay. */
const LLEGA_MONTERO = 450;
/** El lápiz de la nota al margen, por un aviso del compilador: cuando ya ha sonado lo demás. */
const LLEGA_LA_NOTA = 1100;

const suena = (id: IdEfecto | null, cual?: number): SonidoDelPaso[] =>
	id ? [{ id, cual, en: 0 }] : [];

/**
 * Un evento, una toma. `null`: no se enseña en el momento, y el comentario dice dónde se ve.
 *
 * Tienen que estar todos: si el núcleo añade un evento, aquí deja de compilar hasta que se decida qué hacer
 * con él.
 */
const TOMAS: { [T in Evento['tipo']]: (evento: De<T>, golpe: Golpe) => Toma | null } = {
	// --- Responder -----------------------------------------------------------------------------------
	ExplicacionLista: ({ explicacion }, g) => {
		const { veredicto } = explicacion;
		// Un «casi» y «No lo sé todavía» no son un fallo: ni suena nada ni se resiente la música.
		const fallo = veredicto === 'Alarma';
		// Si se enciende un piloto, el que suena es él.
		const pilotos = busca(g, 'PilotoEncendido');
		return {
			dura: DURA.ficha,
			sonidos: [
				...(fallo && !pilotos ? suena('escribano_rechaza') : []),
				// La inspectora llega un momento después, con su parte.
				...(explicacion.dictamen?.tipo === 'Panico' ? [{ id: 'linterna' as const, en: LLEGA_MONTERO }] : []),
				...(explicacion.avisos.length > 0 ? [{ id: 'nota_margen' as const, en: LLEGA_LA_NOTA }] : [])
			],
			musica: { fallo, leyendo: true },
			anuncio: queHaPasado(explicacion, g)
		};
	},
	PreguntaPorque: () => ({ dura: DURA.ficha, anuncio: 'Conforme. Dígame por qué' }),
	RuedaAlineada: ({ alineadas, total }, g) => ({
		dura: DURA.rueda,
		sonidos: suena('rueda_alineada'),
		musica: { momento: { tipo: 'caja', alineadas, total } },
		// Que la rueda encaja ya se ha dicho. Con la última, hay un botón nuevo.
		anuncio: g.quedaLaManivela ? 'Todas las ruedas están alineadas' : null
	}),
	PilotoEncendido: ({ pilotos }, g) => {
		// El tercero es la alarma general: late, suena y se dice una sola vez, en su paso.
		if (busca(g, 'AlarmaGeneral')) return {};
		const alarma = g.alarmaRepetida ? 'repetida' : 'piloto';
		return {
			dura: DURA.piloto,
			sonidos: suena(efectoDeAlarma(alarma, g.distrito, g.sonido)),
			anuncio: `Ha saltado la alarma. ${textos.alarmas(pilotos)}`
		};
	},
	AlarmaGeneral: ({ bolsa_perdida }, g) => ({
		dura: DURA.alarmaGeneral,
		sonidos: suena(efectoDeAlarma('general', g.distrito, g.sonido)),
		anuncio: `Alarma general. ${loQueCuesta(bolsa_perdida, g)}`
	}),
	SilenciadorGastado: (_, g) => {
		const veredicto = busca(g, 'ExplicacionLista')?.explicacion.veredicto;
		if (veredicto === 'Alarma') return { anuncio: 'El silenciador ha evitado la alarma' };
		if (veredicto === 'Casi') return { anuncio: 'El silenciador se ha gastado' };
		// Al acertar se celebra el acierto, no la pérdida (3.4.6).
		return {};
	},
	// Lo dice el panel del resultado: «Esta rueda volverá después de la rueda 5».
	RuedaEnEspera: () => ({}),
	BotinALaBolsa: ({ monedas }) => ({
		dura: DURA.monedas,
		anuncio: `+${textos.monedas(monedas)} a la bolsa`
	}),
	BotinCobrado: (evento, g) => {
		const monedas = evento.monedas + evento.prima;
		// En la apertura completa las monedas caen dentro de la animación, que ya trae su sonido.
		const dentro = g.apertura && queApertura(g.apertura, g) === 'aperturaCompleta';
		return {
			dura: dentro ? DURA.nada : DURA.monedas,
			sonidos: dentro && g.movimiento === 'completo' ? [] : suena('monedas'),
			anuncio: g.apertura ? botin(evento, g) : `+${textos.monedas(monedas)}`
		};
	},

	// --- Las pistas y Reme ---------------------------------------------------------------------------
	PistaAbierta: ({ pista }) => ({
		dura: DURA.ficha,
		// Los rayos X no tienen sonido propio: se ven en el código.
		sonidos: suena(pista.nivel === 1 ? 'estetoscopio' : pista.nivel === 3 ? 'ficha_papel' : null),
		anuncio: `${textos.pista(pista.nivel)}: ${textos.sinMarcas(pista.texto)}`
	}),
	TanteoDetectado: () => ({ dura: DURA.ficha, anuncio: 'Reme: «Para un momento.»' }),
	RuedaMasGuiada: () => ({ anuncio: 'La rueda volverá más guiada' }),
	RefuerzoOfrecido: ({ guion, ejemplo }) => {
		const trae = ['un reto sin alarma'];
		if (ejemplo) trae.unshift('ejemplo resuelto');
		if (guion) trae.unshift('lámina');
		return { dura: DURA.ficha, anuncio: `Reme te ofrece un refuerzo: ${textos.lista(trae)}` };
	},
	IdeaAnotada: () => ({ anuncio: 'Una idea a revisar, anotada en el Cuaderno' }),
	IdeaCorregida: () => ({ anuncio: 'Una idea a revisar, resuelta' }),
	// Lo dice el panel del resultado: «Llave "Mover": tallada, 2 de 3 dientes». Cambia casi siempre, y
	// anunciarlo cada vez taparía lo demás.
	LlaveCambia: () => ({}),
	// No se ve ahora: lo dicen el resumen de la caja y el expediente (3.7.3).
	AjusteCerraduras: () => null,

	// --- Abrir una caja ------------------------------------------------------------------------------
	CajaAbierta: (evento, g) =>
		evento === g.apertura ? abrir(evento, g, enElBanco(g) ? 'Fase terminada' : 'Caja abierta') : {},
	CajaDistritoAbierta: (evento, g) =>
		evento === g.apertura
			? abrir(evento, g, evento.parada === 'banco' ? 'Última fase terminada' : 'Caja del distrito abierta')
			: {},
	CamaraAbierta: (evento, g) =>
		evento === g.apertura ? abrir(evento, g, 'Cámara del Banco Central abierta') : {},
	// Se retira dentro de la apertura completa.
	PestilloRetirado: ({ parada, dorado }) => ({
		anuncio: textos.pestilloRetirado(parada, dorado)
	}),
	PestilloDorado: ({ parada }) => ({
		dura: DURA.pestilloDorado,
		anuncio: `Pestillo ${parada} dorado`
	}),
	ParadaAbierta: ({ parada }, g) => {
		// Tras la caja del distrito lo dice el resumen, que es la pantalla siguiente: «Se abre: ...».
		if (busca(g, 'CajaDistritoAbierta')) return {};
		const nombre = g.despues.paradas.find((p) => p.parada === parada)?.nombre;
		return { anuncio: nombre && `Se abre: ${nombre}` };
	},
	FinalSuperado: () => ({ anuncio: 'Reto final superado' }),

	// --- Las rondas ----------------------------------------------------------------------------------
	RondaTerminada: (evento, g) => {
		const cual = laRonda(g)?.tipo;
		const titulo = cual ? textos.RONDAS_TERMINADAS[cual] : 'Ronda terminada';
		const anuncio = `${titulo}. A la primera: ${evento.aciertos} de ${evento.total}`;
		return evento === g.apertura ? abrir(evento, g, anuncio) : { anuncio };
	},
	AccesoAprobado: (_, g) => ({
		anuncio:
			laRonda(g)?.tipo === 'ExamenDeAcceso' ? 'Examen de acceso aprobado' : 'Parada convalidada'
	}),
	SelloPegado: ({ sello }) => ({ dura: DURA.ficha, anuncio: textos.sello(sello) }),
	RubricaLista: () => ({ anuncio: 'La rúbrica de tu proyecto está lista' }),

	// --- La taquilla y la máquina del Tuerto ---------------------------------------------------------
	CombinacionProbada: ({ intento, quedan }, g) => ({
		dura: DURA.ficha,
		anuncio: g.apertura ? null : loQueDiceLaCerradura(intento, quedan)
	}),
	// Se dice junto al campo. No bloquea nada ni gasta intento: no es urgente.
	CombinacionRechazada: ({ motivo }) => ({ anuncio: motivo }),
	AlarmaClasica: ({ combinacion }, g) => ({
		dura: DURA.piloto,
		sonidos: suena(efectoDeAlarma('general', false, g.sonido)),
		anuncio: `Se acabaron los intentos. La combinación era ${textos.combinacion(combinacion)}`
	}),
	NocheClasicaTerminada: ({ monedas, rango, detenido }, g) => ({
		anuncio: textos.frases(
			detenido ? 'Te han pillado y la policía se queda la mitad' : 'Se acabó la noche',
			`Monedas de la máquina: ${textos.numero(monedas)}`,
			`Rango: ${textos.rangoClasico(rango, g.despues.perfil.trato)}`
		)
	}),

	// --- El oficio y las insignias -------------------------------------------------------------------
	// No se ve ahora: el resumen dice cuánto se ha ganado en total.
	OficioSube: () => null,
	// Sin sonido (4.15.4): el carné sale en el resumen.
	RangoNuevo: ({ rango }, g) => ({
		anuncio: `Nuevo rango: ${textos.rango(rango, g.despues.perfil.trato)}`
	}),
	InsigniaConseguida: (evento, g) => {
		// Si llegan varias, cada una se clava, pero se anuncian juntas y solo suena la primera.
		const conseguidas = g.eventos.filter((e): e is De<'InsigniaConseguida'> => e.tipo === evento.tipo);
		if (evento !== conseguidas[0]) return { dura: DURA.insignia };
		const estuche = g.insignias?.() ?? [];
		const ficha = (id: string) => estuche.find((i) => i.id === id);
		const nombres = conseguidas.map(({ logro }) => ficha(logro)?.texto?.nombre);
		const metal = ficha(evento.logro)?.metal;
		return {
			dura: DURA.insignia,
			sonidos: suena('insignia', metal && METALES.indexOf(metal)),
			anuncio: textos.insigniasConseguidas(nombres.filter((n) => n !== undefined))
		};
	}
};

/** El titular de la explicación, como en la pantalla (4.7.1). */
function queHaPasado({ veredicto, porque }: De<'ExplicacionLista'>['explicacion'], g: Golpe) {
	const encaja = veredicto === 'Abierta' || veredicto === 'AbiertaConNota';
	// En la ronda del sereno, acertar tarde no cuenta: la respuesta está bien y la rueda no se alinea.
	if (encaja && !busca(g, 'RuedaAlineada')) return 'Bien, pero fuera de tiempo';
	if (encaja && porque && !porque.bien) return `${textos.VEREDICTOS[veredicto]} con dudas`;
	return textos.VEREDICTOS[veredicto];
}

function loQueCuesta(perdida: number, { despues }: Golpe): string {
	if (perdida > 0) return `La bolsa pierde ${textos.monedas(perdida)}`;
	return despues.ajustes.dificultad === 'aprendiz'
		? 'En Aprendiz no cuesta nada: es solo un aviso'
		: 'La bolsa no pierde nada';
}

/** «Botín: 68 monedas», una vez y con todo lo cobrado al abrir. En la caja del distrito lo dice el resumen. */
function botin(evento: De<'BotinCobrado'>, g: Golpe): string | null {
	const cobros = g.eventos.filter((e): e is De<'BotinCobrado'> => e.tipo === 'BotinCobrado');
	if (evento !== cobros[0] || g.apertura?.tipo === 'CajaDistritoAbierta') return null;
	const total = cobros.reduce((suma, c) => suma + c.monedas + c.prima, 0);
	return `Botín: ${textos.monedas(total)}`;
}

/** «4 8 2: el 4, en su sitio; el 8, en otro sitio; el 2 no está. Quedan 5 intentos». */
function loQueDiceLaCerradura({ cifras, pistas }: De<'CombinacionProbada'>['intento'], quedan: number) {
	const probada = textos.combinacion(cifras);
	if (pistas.every((p) => p === 'EnSuSitio')) return `${probada}: es la combinación`;
	const dice = { EnSuSitio: ', en su sitio', EnOtroSitio: ', en otro sitio', NoEsta: ' no está' };
	const una = cifras.map((cifra, i) => `el ${cifra}${dice[pistas[i] ?? 'NoEsta']}`);
	const cuantos = quedan === 1 ? 'Queda' : 'Quedan';
	return textos.frases(
		`${probada}: ${una.join('; ')}`,
		quedan > 0 ? `${cuantos} ${textos.intentos(quedan)}` : null
	);
}

// ----------------------------------------------------------------------------------------------------
// La apertura
// ----------------------------------------------------------------------------------------------------

/**
 * Lo que suena en la apertura completa, a la vez que se ve (plan 5.7.4). El «clac» de la cerca no se pierde al
 * saltarla, porque es el que hace entrar el remate de la música: sin él, se quedaría en silencio.
 */
const SECUENCIA_COMPLETA: SonidoDelPaso[] = [
	// El dial gira hasta el cero en tres saltos y la cerca cae.
	{ id: 'dial_trinquete', en: 0 },
	{ id: 'dial_trinquete', en: 150 },
	{ id: 'dial_trinquete', en: 300 },
	{ id: 'cerca_cae', en: 400, siempre: true },
	{ id: 'pestillo', en: 700 },
	{ id: 'pestillo', en: 820 },
	{ id: 'pestillo', en: 940 },
	{ id: 'puerta_abre', en: 1300 },
	{ id: 'luz_dentro', en: 1300 },
	{ id: 'sello_conforme', en: 1900 },
	{ id: 'monedas', en: 2100 }
];
/**
 * La de la cámara del Banco Central: quince pestillos en vez de tres, uno cada 60 ms, y la puerta redonda. El dial va más
 * deprisa y no hay sello, para que dure lo mismo.
 */
const SECUENCIA_DE_LA_CAMARA: SonidoDelPaso[] = [
	{ id: 'dial_trinquete', en: 0 },
	{ id: 'dial_trinquete', en: 100 },
	{ id: 'dial_trinquete', en: 200 },
	{ id: 'cerca_cae', en: 300, siempre: true },
	...Array.from({ length: 15 }, (_, i) => ({ id: 'pestillo' as const, en: 400 + i * 60 })),
	{ id: 'puerta_abre', en: 1400 },
	{ id: 'luz_dentro', en: 1400 },
	{ id: 'monedas', en: 2100 }
];
/** La corta: el dial al cero, el «clac» y la puerta entreabierta. */
const SECUENCIA_CORTA: SonidoDelPaso[] = [
	{ id: 'cerca_cae', en: 250, siempre: true },
	{ id: 'puerta_abre', en: 400 }
];

/**
 * La caja del distrito y la cámara se abren con la secuencia completa; las demás, con la corta. Quien ha elegido
 * «Solo el resultado» no ve ninguna.
 */
function queApertura({ tipo }: Evento, { ajusteApertura }: Golpe) {
	if (ajusteApertura === 'resultado') return 'nada';
	const grande = tipo === 'CajaDistritoAbierta' || tipo === 'CamaraAbierta';
	return grande && ajusteApertura !== 'corta' ? 'aperturaCompleta' : 'aperturaCorta';
}

/**
 * La cámara del Banco Central, sin animación, es una puerta ya abierta con quince nombres: hay que leerlos, así que se
 * queda en la pantalla hasta que se pide seguir.
 */
export const hayQueLeerLaPuerta = (de: {
	eventos: readonly Evento[];
	movimiento: LoQueHaPasado['movimiento'];
	ajusteApertura?: LoQueHaPasado['ajusteApertura'];
}): boolean =>
	de.movimiento !== 'completo' &&
	(de.ajusteApertura ?? 'completa') === 'completa' &&
	de.eventos.some((e) => e.tipo === 'CamaraAbierta');

function abrir(evento: Evento, g: Golpe, anuncio: string): Toma {
	const cual = queApertura(evento, g);
	// La fase con la que se abre la cámara se puede haber escrito en el taller: entonces no hay ninguna caja delante.
	const clase = evento.tipo === 'CamaraAbierta' ? 'Sala' : g.despues.en_juego?.caja?.clase;
	const entera = evento.tipo === 'CamaraAbierta' ? SECUENCIA_DE_LA_CAMARA : SECUENCIA_COMPLETA;
	const secuencia = cual === 'aperturaCompleta' ? entera : SECUENCIA_CORTA;
	const conPuerta = secuencia.map((s) =>
		s.id === 'puerta_abre' && clase ? { ...s, cual: PUERTAS.indexOf(clase) } : s
	);
	return {
		dura: DURA[cual],
		// Sin la animación, un solo «clac».
		sonidos: g.movimiento === 'completo' && cual !== 'nada' ? conPuerta : suena('cerca_cae'),
		musica: { momento: { tipo: 'apertura' }, leyendo: false },
		anuncio
	};
}

/** En el Banco Central no hay cajas: son las fases del proyecto final. */
const enElBanco = ({ despues }: Golpe) => despues.en_juego?.caja?.parada === 'banco';

const laRonda = ({ antes, despues }: LoQueHaPasado) =>
	despues.en_juego?.ronda ?? antes.en_juego?.ronda;

/** El evento con el que se abre la caja, si se abre. Al Banco Central se entra por su cámara. */
function elDeAbrir(pasado: LoQueHaPasado): Evento | undefined {
	const { eventos } = pasado;
	const abre = (tipo: Evento['tipo']) => eventos.find((e) => e.tipo === tipo);
	return (
		abre('CamaraAbierta') ??
		abre('CajaDistritoAbierta') ??
		abre('CajaAbierta') ??
		// De las rondas, solo el golpe del día acaba abriendo una caja (4.6.5).
		(laRonda(pasado)?.tipo === 'GolpeDelDia' ? abre('RondaTerminada') : undefined)
	);
}

// ----------------------------------------------------------------------------------------------------
// Los pasos
// ----------------------------------------------------------------------------------------------------

/** Los pasos de lo que acaba de pasar, en el orden en que se enseñan. */
export function puesta(pasado: LoQueHaPasado): Paso[] {
	const alarmaRepetida = falloConLosTresPilotos(pasado);
	const eventos = primeroLaExplicacion(pasado.eventos);
	if (alarmaRepetida) {
		// El núcleo no lo manda porque no cambia nada, pero el piloto late igual que con los otros fallos.
		eventos.splice(1, 0, { tipo: 'PilotoEncendido', pilotos: textos.PILOTOS });
	}

	const apertura = elDeAbrir(pasado);
	const corte = apertura ? dondeEmpiezaLaApertura(eventos) : eventos.length;
	const alResponder = eventos.slice(0, corte);
	const alAbrir = eventos.slice(corte).filter((e) => e !== apertura);
	if (apertura) alAbrir.unshift(apertura);

	const comun = {
		...pasado,
		distrito: pasado.despues.en_juego?.caja?.clase === 'Distrito',
		alarmaRepetida
	};
	const pasos: Paso[] = [];
	if (apertura && alResponder.some(hayQueLeerlo)) {
		pasos.push(...unGolpe({ ...comun, eventos: alResponder, quedaLaManivela: true }));
		const [abre, ...resto] = unGolpe({
			...comun,
			eventos: alAbrir,
			apertura,
			quedaLaManivela: false
		});
		if (abre) pasos.push({ ...abre, espera: true }, ...resto);
	} else {
		const todos = [...alResponder, ...alAbrir];
		pasos.push(...unGolpe({ ...comun, eventos: todos, apertura, quedaLaManivela: false }));
	}
	return pasos;
}

/** Lo que no puede esperar: la explicación y la pregunta del porqué, que también hay que leer. */
const hayQueLeerlo = ({ tipo }: Evento) => tipo === 'ExplicacionLista' || tipo === 'PreguntaPorque';

/** El núcleo ya manda la explicación la primera, pero de eso depende que fallar enseñe: se asegura. */
function primeroLaExplicacion(eventos: readonly Evento[]): Evento[] {
	return [...eventos.filter(hayQueLeerlo), ...eventos.filter((e) => !hayQueLeerlo(e))];
}

/** El botín se cobra justo antes de que se abra la caja, pero se enseña al abrirla. */
function dondeEmpiezaLaApertura(eventos: Evento[]): number {
	const seAbre: Evento['tipo'][] = ['CajaAbierta', 'CajaDistritoAbierta', 'CamaraAbierta'];
	const i = eventos.findIndex((e) => seAbre.includes(e.tipo));
	if (i < 0) return eventos.findIndex((e) => e.tipo === 'RondaTerminada');
	return eventos[i - 1]?.tipo === 'BotinCobrado' ? i - 1 : i;
}

/**
 * ¿Se ha fallado con los tres pilotos encendidos? No hay más que encender, así que el núcleo no manda ningún
 * evento: se sabe porque es un fallo de los que encienden piloto y no se ha encendido.
 */
function falloConLosTresPilotos({ eventos, antes }: LoQueHaPasado): boolean {
	const cerradura = antes.en_juego?.cerradura;
	if (cerradura?.tipo !== 'Ruedas') return false;
	const hay = (tipo: Evento['tipo']) => eventos.some((e) => e.tipo === tipo);
	return (
		eventos.some((e) => e.tipo === 'ExplicacionLista' && e.explicacion.veredicto === 'Alarma') &&
		cerradura.pilotos === textos.PILOTOS &&
		cerradura.marcha !== 'baja' &&
		!cerradura.sin_alarma &&
		!hay('PilotoEncendido') &&
		!hay('SilenciadorGastado')
	);
}

/** Los pasos de un golpe. Todo lo que hay que decir va junto en el primero. */
function unGolpe(golpe: Golpe): Paso[] {
	const pasos: Paso[] = [];
	const dicho: (string | null | undefined)[] = [];
	for (const evento of golpe.eventos) {
		const toma = tomaDe(evento, golpe);
		if (!toma) continue;
		dicho.push(toma.anuncio);
		const [completas, reducidas] = toma.dura ?? DURA.nada;
		const duraciones = { completo: completas, reducido: reducidas, ninguno: 0 };
		pasos.push({
			evento,
			duracion: duraciones[golpe.movimiento],
			sonidos: toma.sonidos ?? [],
			musica: toma.musica ?? {},
			anuncio: null,
			espera: false,
			urge: hayQueLeerlo(evento)
		});
	}
	const [primero] = pasos;
	if (primero) primero.anuncio = textos.frases(...dicho) || null;
	if (golpe.movimiento === 'ninguno') soloElPrimerSonido(pasos);
	return pasos;
}

// TypeScript no sabe que la función de `evento.tipo` es la de este evento: el `never` se lo salta. La tabla sí
// está comprobada, función por función.
const tomaDe = (evento: Evento, golpe: Golpe) => TOMAS[evento.tipo](evento as never, golpe);

/** Con «Mínimas» todo pasa a la vez: con varios sonidos encima unos de otros no se entendería ninguno. */
function soloElPrimerSonido(pasos: Paso[]) {
	const conSonido = pasos.filter((p) => p.sonidos.length > 0);
	for (const paso of conSonido.slice(1)) paso.sonidos = [];
}

// ----------------------------------------------------------------------------------------------------
// La música
// ----------------------------------------------------------------------------------------------------

/**
 * Por dónde va el juego, para la música. Los eventos solo cuentan lo que pasa *dentro* de una caja: que se
 * entra en ella, o que se vuelve a una a medias, lo sabe la pantalla, y se lo dice al director con
 * `cambiarDeSitio(momentoDe(vista))`. Una caja que ya se ha abierto no cuenta.
 */
export function momentoDe(vista: VistaPartida): MomentoDelJuego {
	const enJuego = vista.en_juego;
	if (!enJuego || enJuego.abierta) return { tipo: 'plano' };
	const { cerradura } = enJuego;
	if (cerradura.tipo === 'Ruedas') {
		return { tipo: 'caja', alineadas: cerradura.alineadas, total: cerradura.ruedas.length };
	}
	// La taquilla no tiene ruedas que alinear: la melodía no entra.
	return { tipo: 'caja', alineadas: 0, total: 0 };
}

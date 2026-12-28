// Los textos de la interfaz que cambian con un número o con un nombre (plan 4.12.3 y 4.15.4; canon b.9,
// b.10 y d.7). Los que son siempre iguales se escriben en su pantalla.
//
// Los plurales y los números los pone `Intl`, que ya sabe español: aquí no hay ninguna biblioteca.
//
// Las frases salen sin el punto final, porque muchas son también etiquetas («Alarmas: 2 de 3»). Para decir
// varias seguidas está `frases`, que lo pone.
import type {
	Asunto,
	ClaseCaja,
	Parada,
	Perfil,
	Talla,
	Veredicto,
	VistaCaja,
	VistaPartida,
	VistaPregunta
} from '#lib/nucleo/motor.ts';

type Trato = Perfil['trato'];

// --- Números y listas -------------------------------------------------------------------------------

const ENTEROS = new Intl.NumberFormat('es-ES', { maximumFractionDigits: 0 });
const PLURALES = new Intl.PluralRules('es-ES');
const LISTAS = new Intl.ListFormat('es-ES');

/** `340`, `12.500`. */
export const numero = (n: number): string => ENTEROS.format(n);

/** «1 rueda», «2 ruedas». */
export function cuantos(n: number, una: string, varias: string): string {
	const forma = PLURALES.select(n);
	// El español tiene una tercera forma, para los millones: «1.000.000 de monedas».
	const nombre = forma === 'one' ? una : forma === 'many' ? `de ${varias}` : varias;
	return `${numero(n)} ${nombre}`;
}

/** «lámina, ejemplo resuelto y un reto». */
export const lista = (cosas: string[]): string => LISTAS.format(cosas);

/**
 * Junta frases en un solo texto: cada una con su punto, sin repetir ninguna y sin las que faltan.
 * `frases('Caja abierta', null, 'Botín: 68 monedas')` es «Caja abierta. Botín: 68 monedas.»
 */
export function frases(...partes: (string | null | undefined)[]): string {
	const distintas = new Set(partes.filter((p): p is string => !!p));
	return [...distintas].map((p) => (/[.!?…]»?$/.test(p) ? p : `${p}.`)).join(' ');
}

/**
 * Un texto del contenido sin sus marcas de Markdown: `[[mover|entregar la llave]]` es «entregar la llave».
 * Es para decirlo en voz alta: en pantalla, el código y los términos se pintan.
 */
export function sinMarcas(texto: string): string {
	return texto
		.replace(/\[\[(?:[^\]|]*\|)?((?:`[^`]*`|[^\]`])*)\]\]/g, '$1')
		.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
		.replace(/`+([^`]*)`+/g, '$1')
		.replace(/(\*\*|\*)(\S(?:.*?\S)?)\1/g, '$2')
		.replace(/\s+/g, ' ')
		.trim();
}

// --- Cuántos hay ------------------------------------------------------------------------------------

export const monedas = (n: number): string => cuantos(n, 'moneda', 'monedas');
export const ruedas = (n: number): string => cuantos(n, 'rueda', 'ruedas');
export const intentos = (n: number): string => cuantos(n, 'intento', 'intentos');
export const insignias = (n: number): string => cuantos(n, 'insignia', 'insignias');
export const llaves = (n: number): string => cuantos(n, 'llave', 'llaves');

// --- La portada -------------------------------------------------------------------------------------

/** «3 llaves piden repaso. Unos 4 minutos.» */
export const loDelRepaso = (hoy: Pick<VistaPartida['hoy'], 'llaves_por_repasar' | 'minutos_del_repaso'>): string =>
	`${llaves(hoy.llaves_por_repasar)} ${hoy.llaves_por_repasar === 1 ? 'pide' : 'piden'} repaso. Unos ${cuantos(
		hoy.minutos_del_repaso,
		'minuto',
		'minutos'
	)}.`;
export const PUESTA_AL_DIA = 'Qué bien verte por aquí. Te proponemos 5 ruedas para ponerte al día.';
export const GOLPE_DEL_DIA = '5 ruedas mezcladas, unos 8 minutos.';
/** El golpe del día siguiente sale cuando empieza el día de juego, a la hora elegida en Ajustes. */
export const elDeManana = (hora = 4): string =>
	`El de mañana estará a partir de ${hora === 1 ? 'la' : 'las'} ${hora}:00.`;
export const TALLER = 'Para escribir y compilar código de verdad.';

// --- La caja ----------------------------------------------------------------------------------------

/** Los pilotos de una caja. */
export const PILOTOS = 3;
const PESTILLOS = 15;
const SELLOS = 40;

/** «Rueda 4 de 5»: lo que se dice al pasar a la siguiente. */
export const rueda = (cual: number, total: number): string => `Rueda ${cual} de ${total}`;

export const ruedasAlineadas = (alineadas: number, total: number): string =>
	`Ruedas alineadas: ${alineadas} de ${total}`;

/** Una rueda en espera: «La rueda 3 vuelve después de la rueda 5». */
export const ruedaEnEspera = (cual: number, vuelveTras: number): string =>
	`La rueda ${cual} vuelve después de la rueda ${vuelveTras}`;

export const alarmas = (pilotos: number, de = PILOTOS): string => `Alarmas: ${pilotos} de ${de}`;

/** Lo que sale en grande después de probar, en el orden en que lo decide el núcleo. */
export const VEREDICTOS: Record<Veredicto, string> = {
	Abierta: 'La rueda encaja',
	AbiertaConNota: 'La rueda encaja',
	Casi: 'Casi',
	Alarma: 'Esta vez no',
	Desconocida: 'No tengo esa respuesta en mis planos',
	NoLoSe: 'Vamos a mirarlo'
};

/** Las tres pistas del Tuerto, de menos a más. */
export function pista(nivel: number): string {
	return ['Estetoscopio', 'Rayos X', 'Chuleta'][nivel - 1] ?? 'Pista';
}

/** Lo que se pregunta sobre una ficha del Escribano. */
export function preguntaDeFicha(tipo: VistaPregunta['pregunta'], etiqueta: string | null): string {
	switch (tipo) {
		case 'Codigo':
			return '¿Qué número de artículo tiene este error?';
		case 'LineaPrincipal':
			return '¿En qué línea está el problema?';
		case 'LineaDeEtiqueta':
			return `¿Qué línea señala la nota \`${etiqueta ?? ''}\`?`;
		case 'QueProponeHelp':
			return '¿Qué propone la línea `help:`?';
	}
}

/** «4 8 2». */
export const combinacion = (cifras: readonly number[]): string => cifras.join(' ');

// --- El golpe ---------------------------------------------------------------------------------------

export const pestilloRetirado = (parada: number | 'banco', dorado = false): string =>
	`Pestillo ${parada} retirado${dorado ? ', con todas sus llaves pulidas' : ''}`;

export const pestillosRetirados = (n: number): string =>
	`${n} de ${PESTILLOS} pestillos retirados`;

export const sello = (cual: number): string => `Sello ${cual} de ${SELLOS}`;

/** Una o varias: «Insignia conseguida: Esta vez sí», «Insignias conseguidas: Primer clac y Manos limpias». */
export function insigniasConseguidas(nombres: string[]): string {
	const titulo = nombres.length > 1 ? 'Insignias conseguidas' : 'Insignia conseguida';
	return nombres.length > 0 ? `${titulo}: ${lista(nombres)}` : titulo;
}

/** «Hucha 2 de 4» dentro de una frase: «hucha 2 de 4». */
export const minuscula = (texto: string): string =>
	texto.charAt(0).toLocaleLowerCase('es') + texto.slice(1);

/** Lo que se dice al acabar una ronda, según cuál era. */
export const RONDAS_TERMINADAS: Record<Asunto['tipo'], string> = {
	Repaso: 'Trabajito terminado',
	PuestaAlDia: 'Puesta al día terminada',
	GolpeDelDia: 'Golpe del día terminado',
	Practica: 'Práctica terminada',
	PracticaDeParada: 'Práctica terminada',
	Contrarreloj: 'Ronda del sereno terminada',
	Revision: 'Revisión del Jefe terminada',
	PruebaDeAcceso: 'Prueba de acceso terminada',
	ExamenDeAcceso: 'Examen de acceso terminado'
};

// --- El rango ---------------------------------------------------------------------------------------

/** Los 12 rangos (canon d.7). Con tres nombres, cambian con el trato: neutro, femenino y masculino. */
const RANGOS: (string | Record<Trato, string>)[] = [
	'Billete de ida',
	'Carné de la banda',
	{ neutro: 'Mano ligera', femenino: 'Ratera de barrio', masculino: 'Ratero de barrio' },
	'Carterista profesional',
	'Aprendiz de cerrajería',
	'Ganzúa fina',
	'Oído de estetoscopio',
	{
		neutro: 'Guante blanco',
		femenino: 'Ladrona de guante blanco',
		masculino: 'Ladrón de guante blanco'
	},
	'Pulso de relojería',
	'Oficial de cerrajería',
	'Leyenda del hampa',
	{
		neutro: 'Llave maestra de Herrumbre',
		femenino: 'Maestra cerrajera de Herrumbre',
		masculino: 'Maestro cerrajero de Herrumbre'
	}
];

/** El nombre de un rango, del 1 al 12. */
export function rango(cual: number, trato: Trato = 'neutro'): string {
	const nombre = RANGOS[cual - 1] ?? '';
	return typeof nombre === 'string' ? nombre : nombre[trato];
}

/** El rango con sus estrellas de oficio, que solo se consiguen después del último. */
export function rangoCompleto({ rango: cual, estrellas }: Pick<VistaPartida['oficio'], 'rango' | 'estrellas'>, trato?: Trato): string {
	const nombre = rango(cual, trato);
	return estrellas > 0 ? `${nombre}, con ${cuantos(estrellas, 'estrella', 'estrellas')} de oficio` : nombre;
}

/** Lo que falta para lo siguiente: el próximo rango o, después del último, la próxima estrella de oficio. */
export function loQueFalta(oficio: VistaPartida['oficio'], trato?: Trato): string {
	if (oficio.hasta === null) return 'El último rango se gana al abrir el Banco Central';
	const falta = oficio.hasta - oficio.puntos;
	const estrella = oficio.estrellas > 0 ? 'la siguiente estrella' : 'la primera estrella';
	return `${falta === 1 ? 'Falta' : 'Faltan'} ${numero(falta)} para ${oficio.rango < RANGOS.length ? rango(oficio.rango + 1, trato) : estrella}`;
}

/** Los 4 rangos de la máquina del Tuerto son los del juego de terminal, que también están entre los 12. */
export const rangoClasico = (cual: number, trato: Trato = 'neutro'): string =>
	rango([3, 4, 8, 11][cual - 1] ?? 0, trato);

// --- Las cajas --------------------------------------------------------------------------------------

const CLASES: Record<ClaseCaja, string> = {
	Taquilla: 'Caja',
	Hucha: 'Hucha',
	CajaFuerte: 'Caja fuerte',
	CajaBlindada: 'Caja blindada',
	Sala: 'Sala',
	Distrito: 'Caja del distrito'
};

/** «Caja fuerte 2 de 4»: la clase de caja, con cuál es de las de su parada. En el Banco Central, «Fase 2 de 6». */
export function cualCaja({ parada, clase, contador }: Pick<VistaCaja, 'parada' | 'clase' | 'contador'>): string {
	const nombre = parada === 'banco' ? 'Fase' : CLASES[clase];
	return contador ? `${nombre} ${contador.numero} de ${contador.total}` : nombre;
}

/** «Caja fuerte 2 de 4: La aduana del muelle» (canon K92), «Fase 2 de 6: Las pistas». */
export const nombreDeCaja = (caja: VistaCaja): string => `${cualCaja(caja)}: ${caja.nombre}`;

/** «4 cajas». En el Banco Central no hay cajas, sino las fases del proyecto final: «6 fases». */
export const cuantasCajas = (parada: Parada | undefined, n: number): string =>
	parada === 'banco' ? cuantos(n, 'fase', 'fases') : cuantos(n, 'caja', 'cajas');

/** Lo que va al lado del nombre de un distrito: «Prólogo», «Parada 5». El Banco Central no tiene número. */
export const detalleDeParada = (parada: Parada): string =>
	parada === 0 ? 'Prólogo' : parada === 'banco' ? 'El golpe del siglo' : `Parada ${parada}`;

/** Los distritos que aún tienen echado su pestillo. Una parada convalidada no lo retira. */
export const sinRetirar = ({ paradas }: Pick<VistaPartida, 'paradas'>) =>
	paradas.filter((p) => p.pestillo === 'echado');

/** «Se abre cuando la puerta no tenga ningún pestillo: te quedan 3». */
export const comoSeAbreElBanco = (quedan: number): string =>
	`Se abre cuando la puerta no tenga ningún pestillo: ${PLURALES.select(quedan) === 'one' ? 'te queda' : 'te quedan'} ${quedan}`;

/** Las dos salas del Archivo Municipal, el único distrito que tiene (canon K21). */
const SALAS: Record<string, string> = { p06a: 'Ventanillas de consulta', p06b: 'Sala de recortes' };

/** «Ventanillas de consulta: caja 2 de 4», «Sala de recortes: sin empezar». */
export function avanceDeSala(sala: string, cajas: readonly VistaCaja[]): string {
	const suyas = cajas.filter((c) => c.sala === sala && c.contador);
	const va = suyas.find((c) => c.acceso !== 'Abierta')?.contador;
	const como = !va
		? 'terminada'
		: va.numero === 1 && suyas[0]?.acceso !== 'AMedias'
			? 'sin empezar'
			: `caja ${va.numero} de ${va.total}`;
	return `${SALAS[sala] ?? sala}: ${como}`;
}

const TALLAS: Record<Talla, string> = {
	en_bruto: 'en bruto',
	tallada: 'tallada',
	pulida: 'pulida',
	consolidada: 'consolidada'
};

/** «tallada, 2 de 3 dientes». Solo las talladas cuentan dientes. */
export const comoEstaLaLlave = (talla: Talla, dientes: number): string =>
	talla === 'tallada' ? `${TALLAS[talla]}, ${dientes} de 3 dientes` : TALLAS[talla];

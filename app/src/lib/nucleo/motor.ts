// Envoltura del núcleo (plan maestro 6.5.2): carga el WASM y expone el `Motor`.
// Los tipos vienen de Rust, generados por `tsify` en `generado/nucleo.d.ts`.
import iniciar, { Motor, version_nucleo } from './generado/nucleo.js';
import urlWasm from './generado/nucleo_bg.wasm?url';

export type {
	Accion,
	CajaEnJuego,
	ClaseFicha,
	Conector,
	Disposicion,
	ErrorPrestamo,
	Evento,
	Explicacion,
	Ficha,
	GuionResuelto,
	Nodo,
	PasoGuion,
	Pieza,
	Respuesta,
	Resultado,
	Salida,
	Veredicto,
	VistaCaja,
	VistaCerradura,
	VistaCuerpo,
	VistaPartida,
	VistaReto,
	VistaRueda
} from './generado/nucleo.js';
export { Motor };

let cargado: Promise<void> | undefined;

/**
 * Carga el WASM una sola vez y devuelve un motor con una partida nueva.
 *
 * `indice` es el texto de `indice.json` (ver `descargarContenido`). Sin él, el motor usa las cajas
 * de ejemplo que lleva el propio núcleo.
 */
export async function cargarMotor(indice?: string): Promise<{ motor: Motor; version: string }> {
	await cargarWasm();
	return { motor: new Motor(indice, undefined, semillaNueva()), version: version_nucleo() };
}

/**
 * Descarga un archivo del contenido y devuelve su texto, tal como lo pide el motor: `indice.json`
 * para crearlo y, antes de cada caja, el que diga `motor.por_cargar(caja)`, para `cargar_distrito`.
 */
export async function descargarContenido(ruta: string): Promise<string> {
	const respuesta = await fetch(`/contenido/${ruta}`);
	if (!respuesta.ok) {
		throw new Error(`No se ha podido descargar /contenido/${ruta} (${respuesta.status})`);
	}
	return respuesta.text();
}

/** 64 bits al azar para una partida nueva. Todo el azar del juego sale de este número. */
function semillaNueva(): bigint {
	const [semilla = 0n] = crypto.getRandomValues(new BigUint64Array(1));
	return semilla;
}

/** Carga el WASM una sola vez (sin crear partida). */
async function cargarWasm(): Promise<void> {
	cargado ??= iniciar({ module_or_path: urlWasm }).then(() => undefined);
	await cargado;
}

/** Época fija del juego: el núcleo no tiene reloj y recibe minutos locales desde aquí. */
const EPOCA = new Date(2026, 0, 1).getTime();

/** Minutos locales desde la época, como los espera `despachar(accion, ahora)`. */
export function minutosAhora(): number {
	const ahora = new Date();
	const local = ahora.getTime() - ahora.getTimezoneOffset() * 60_000;
	const epocaLocal = EPOCA - new Date(EPOCA).getTimezoneOffset() * 60_000;
	return Math.floor((local - epocaLocal) / 60_000);
}

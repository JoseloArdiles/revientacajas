// Envoltura del núcleo (plan maestro 6.5.2): carga el WASM y expone el `Motor`.
// Los tipos vienen de Rust, generados por `tsify` en `generado/nucleo.d.ts`.
import iniciar, {
	Motor,
	guion_resuelto,
	guiones_disponibles,
	version_nucleo
} from './generado/nucleo.js';
import urlWasm from './generado/nucleo_bg.wasm?url';

export type {
	Accion,
	CajaEnJuego,
	ClaseFicha,
	Conector,
	Disposicion,
	ErrorPrestamo,
	Evento,
	Ficha,
	GuionResuelto,
	Nodo,
	PasoGuion,
	Pieza,
	Respuesta,
	Resultado,
	VistaCaja,
	VistaCerradura,
	VistaPartida,
	VistaReto,
	VistaRueda
} from './generado/nucleo.js';
export { Motor };

let cargado: Promise<void> | undefined;

/** Carga el WASM una sola vez y devuelve un motor con una partida nueva. */
export async function cargarMotor(): Promise<{ motor: Motor; version: string }> {
	await cargarWasm();
	return { motor: new Motor(undefined, undefined, semillaNueva()), version: version_nucleo() };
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

/**
 * Láminas (spike S3): «el guion `id` resuelto» por el motor de memoria para `ancho` unidades SVG
 * (480 en escritorio, 320 en móvil). Cada paso trae su escena, su disposición y su error.
 */
export async function guionResuelto(id: string, ancho: number) {
	await cargarWasm();
	return guion_resuelto(id, ancho);
}

/** Los guiones que lleva el WASM. */
export async function guionesDisponibles(): Promise<string[]> {
	await cargarWasm();
	return guiones_disponibles();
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

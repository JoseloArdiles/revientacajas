// Envoltura del núcleo (plan maestro 6.5.2): carga el WASM y expone el `Motor`.
// Los tipos vienen de Rust, generados por `tsify` en `generado/nucleo.d.ts`.
import iniciar, { Motor, version_nucleo } from './generado/nucleo.js';
import urlWasm from './generado/nucleo_bg.wasm?url';

export type {
	Accion,
	ClaseFicha,
	Evento,
	Ficha,
	Respuesta,
	Resultado,
	VistaPartida,
	VistaReto
} from './generado/nucleo.js';
export { Motor };

let cargado: Promise<void> | undefined;

/** Carga el WASM una sola vez y devuelve un motor con una partida nueva. */
export async function cargarMotor(): Promise<{ motor: Motor; version: string }> {
	cargado ??= iniciar({ module_or_path: urlWasm }).then(() => undefined);
	await cargado;
	return { motor: new Motor(undefined), version: version_nucleo() };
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

// Envoltura del núcleo (plan maestro 6.5.2): carga el WASM y expone el `Motor`.
// Los tipos vienen de Rust, generados por `tsify` en `generado/nucleo.d.ts`.
import iniciar, {
	archivo_de_partida,
	examinar_partida,
	importar_partida,
	Motor,
	version_nucleo,
	version_partida
} from './generado/nucleo.js';
import type { Accion, Resultado } from './generado/nucleo.js';
import urlWasm from './generado/nucleo_bg.wasm?url';

export type {
	Accion,
	AjustesDeJuego,
	Asunto,
	CajaEnJuego,
	ClaseFicha,
	Evento,
	Exploracion,
	Explicacion,
	Ficha,
	JugadaMaquina,
	Lectura,
	ParaElTaller,
	PartidaImportada,
	Perfil,
	Respuesta,
	Resultado,
	ResumenPartida,
	Salida,
	Seguridad,
	Veredicto,
	VistaCaja,
	VistaCerradura,
	VistaCuerpo,
	VistaEstuche,
	VistaExpediente,
	VistaInsignia,
	VistaLlave,
	VistaLlavero,
	VistaMaquina,
	VistaPartida,
	VistaReto,
	VistaRueda,
	VistaTrastienda
} from './generado/nucleo.js';
export { archivo_de_partida, examinar_partida, importar_partida, Motor, version_partida };

let cargado: Promise<void> | undefined;

/**
 * Carga el WASM una sola vez y devuelve un motor con la partida `guardada` (el texto que dio
 * `motor.exportar()`) o, si no hay, con una nueva.
 *
 * `indice` es el texto de `indice.json` (ver `descargarContenido`). Sin él, el motor usa las cajas
 * de ejemplo que lleva el propio núcleo.
 */
export async function cargarMotor(
	indice?: string,
	guardada?: string
): Promise<{ motor: Motor; version: string }> {
	await cargarWasm();
	return { motor: new Motor(indice, guardada, semillaNueva()), version: version_nucleo() };
}

/**
 * Manda una acción al núcleo. Si le faltan distritos, los descarga antes: el repaso y el golpe del día
 * mezclan ruedas de varios.
 */
export async function jugar(motor: Motor, accion: Accion): Promise<Resultado> {
	for (;;) {
		const falta = motor.falta_para(accion, minutosAhora());
		if (!falta) return motor.despachar(accion, minutosAhora());
		await cargarDistrito(motor, falta);
	}
}

/**
 * Los distritos descargados, por su ruta. El motor de las láminas lee de aquí los guiones (ver
 * `laminas.ts`).
 */
export const distritosDescargados = new Map<string, string>();

/** Descarga un distrito y se lo da al motor: el que diga `motor.por_cargar(caja)`. */
export async function cargarDistrito(motor: Motor, ruta: string): Promise<void> {
	const texto = await descargarContenido(ruta);
	motor.cargar_distrito(texto);
	distritosDescargados.set(ruta, texto);
}

/**
 * Descarga las insignias y los cosméticos, si no están. No hacen falta para jugar: se piden cuando ya
 * se ve la portada.
 */
export async function cargarColeccion(motor: Motor): Promise<void> {
	const ruta = motor.coleccion_por_cargar();
	if (ruta) motor.cargar_coleccion(await descargarContenido(ruta));
}

/**
 * Descarga un archivo del contenido y devuelve su texto, tal como lo pide el motor: `indice.json`
 * para crearlo. Los distritos se cargan con `cargarDistrito`.
 */
export async function descargarContenido(ruta: string): Promise<string> {
	const respuesta = await fetch(`/contenido/${ruta}`);
	if (!respuesta.ok) {
		throw new Error(`No se ha podido descargar /contenido/${ruta} (${respuesta.status})`);
	}
	return respuesta.text();
}

/** 64 bits al azar para una partida nueva. Todo el azar del juego sale de este número. */
export function semillaNueva(): bigint {
	const [semilla = 0n] = crypto.getRandomValues(new BigUint64Array(1));
	return semilla;
}

/** Carga el WASM una sola vez (sin crear partida). Hace falta antes de usar cualquier función suya. */
export async function cargarWasm(): Promise<void> {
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

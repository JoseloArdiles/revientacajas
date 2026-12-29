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
import { SvelteSet } from 'svelte/reactivity';
import { conRed, unaVez } from '#lib/descargas.ts';
import { minutosAhora } from './reloj.ts';
import urlWasm from './generado/nucleo_bg.wasm?url';

export type {
	Accion,
	AjustesDeJuego,
	Asunto,
	BloqueEscena,
	BloquePlan,
	CajaEnJuego,
	CambioDeUnaLlave,
	CategoriaCosmetico,
	CategoriaLogro,
	ClaseCaja,
	ClaseFicha,
	ClaseParte,
	ConceptoId,
	Criterio,
	Cuenta,
	Desenlace,
	Dictamen,
	Ejemplo,
	ErrorRustc,
	ErrorVisto,
	Escena,
	Evento,
	Explicacion,
	Exploracion,
	Expresion,
	Ficha,
	FichaError,
	FiltroRepaso,
	IdeaARevisar,
	Golpe,
	Intento,
	JugadaMaquina,
	LaminaParaPensar,
	Lectura,
	LineaComparada,
	MedidaRueda,
	MedidasProyecto,
	Metal,
	ParaElTaller,
	Parada,
	Parte,
	PartidaImportada,
	Perfil,
	Personaje,
	Pista,
	PlanDelJefe,
	Respuesta,
	Resultado,
	ResumenPartida,
	Rubrica,
	Salida,
	Seguridad,
	Talla,
	Termino,
	TipoReto,
	Veredicto,
	VistaCaja,
	VistaCerradura,
	VistaCosmetico,
	VistaCuerpo,
	VistaDia,
	VistaEstuche,
	VistaExpediente,
	VistaFija,
	VistaHueco,
	VistaInsignia,
	VistaLlave,
	VistaLlavero,
	VistaMaquina,
	VistaParada,
	VistaPartida,
	VistaPista,
	VistaPregunta,
	VistaResumen,
	VistaReto,
	VistaRueda,
	VistaTrastienda,
	VistaTuerto,
	Zona
} from './generado/nucleo.js';
export { minutosAhora } from './reloj.ts';
export { archivo_de_partida, examinar_partida, importar_partida, Motor, version_partida };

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
	const version = await cargarWasm();
	return { motor: new Motor(indice, guardada, semillaNueva()), version };
}

/**
 * El núcleo ha contestado que no: «Solo se practica con llaves talladas.». Se enseña a quien juega y no es un fallo del
 * programa, así que no va a la consola. Un pánico del núcleo o una descarga que no llega son errores de los de siempre.
 */
export class Rechazo extends Error {}

function despachar(motor: Motor, accion: Accion, minuto: number): Resultado {
	try {
		return motor.despachar(accion, minuto);
	} catch (e) {
		if (e instanceof WebAssembly.RuntimeError || !(e instanceof Error)) throw e;
		throw new Rechazo(e.message, { cause: e });
	}
}

/**
 * Manda una acción al núcleo. Si le faltan distritos, los descarga antes: el repaso, el golpe del día y,
 * desde la parada 6, las cajas mezclan ruedas de varios.
 */
export async function jugar(
	motor: Motor,
	accion: Accion,
	minuto = minutosAhora()
): Promise<Resultado> {
	for (;;) {
		const falta = motor.falta_para(accion, minuto);
		if (!falta) return despachar(motor, accion, minuto);
		try {
			await cargarDistrito(motor, falta);
		} catch (e) {
			// Una caja se puede empezar sin las ruedas de otras paradas. Si lo que falta es lo suyo, lo dirá el núcleo.
			if (accion.tipo !== 'EmpezarCaja') throw e;
			console.warn('Sin las ruedas de otra parada:', e);
			return despachar(motor, accion, minuto);
		}
	}
}

/**
 * Los distritos descargados, por su ruta. El motor de las láminas lee de aquí los guiones (ver
 * `laminas.ts`).
 */
export const distritosDescargados = new Map<string, string>();

/** Los que se han pedido, por su ruta: con «Lectura fácil», sus textos se piden a la vez (ver `texto/facil.svelte.ts`). */
export const distritosPedidos = new SvelteSet<string>();

/** Descarga un distrito y se lo da al motor: el que diga `motor.por_cargar(caja)`. */
export async function cargarDistrito(motor: Motor, ruta: string): Promise<void> {
	distritosPedidos.add(ruta);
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
	const respuesta = await conRed(fetch(`/contenido/${ruta}`));
	if (!respuesta.ok) {
		throw new Error(`No se ha podido descargar /contenido/${ruta} (${respuesta.status})`);
	}
	return conRed(respuesta.text());
}

/** 64 bits al azar para una partida nueva. Todo el azar del juego sale de este número. */
export function semillaNueva(): bigint {
	const [semilla = 0n] = crypto.getRandomValues(new BigUint64Array(1));
	return semilla;
}

/**
 * Carga el WASM una sola vez (sin crear partida). Hace falta antes de usar cualquier función suya. Devuelve
 * la versión del núcleo.
 */
export const cargarWasm = unaVez(async () => {
	await conRed(iniciar({ module_or_path: urlWasm }));
	return version_nucleo();
});

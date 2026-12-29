// El taller (solo escritorio): escribir, compilar y probar Rust de verdad con el rustc del jugador.
//
// Aquí no hay reglas: cada función llama a un comando de `escritorio/src/comandos_taller.rs`. Los tipos
// salen de Rust con `cargo xtask wasm`, como los del núcleo. Si algo falla, el error trae un mensaje en
// español; que el código no compile no es un error, viene en el informe.
import { llamar } from './plataforma.ts';
import type { Exportado } from './partidas/almacen.ts';
import type {
	Archivo,
	Avance,
	EstadoTaller,
	Etapa,
	InformeComprobacion,
	InformeEjecucion,
	InformeEtapa,
	InformeProyecto,
	InformePruebas,
	InformeRespuesta,
	InformeReto,
	RespuestaPorProbar,
	VistaRetoTaller
} from './nucleo/generado/taller.d.ts';

export type * from './nucleo/generado/taller.d.ts';

/** El trabajo del taller libre: el que no es de ningún reto ni de ninguna etapa. */
export const LIBRE = 'libre';

/** Con qué se ha abierto el código: Visual Studio Code o el programa que tenga puesto Windows. */
export type Editor = 'visual_studio_code' | 'del_sistema';

/** Por dónde Rust va contando algo mientras un comando no ha terminado. */
async function canal<T>(alLlegar?: (aviso: T) => void) {
	const { Channel } = await import('@tauri-apps/api/core');
	const canal = new Channel<T>();
	canal.onmessage = (aviso) => alLlegar?.(aviso);
	return canal;
}

// --- El estado -----------------------------------------------------------------------------------

export const estadoTaller = () => llamar<EstadoTaller>('estado_taller');

/** «Preparar el taller»: descarga lo que falta de Rust. Cada línea llega a `alLlegar` en cuanto sale. */
export const prepararTaller = async (alLlegar?: (linea: string) => void) =>
	llamar<string>('preparar_taller', { lineas: await canal(alLlegar) });

/** «Parar»: corta lo que se esté compilando o ejecutando. */
export const pararTaller = () => llamar<void>('parar_taller');

// --- Los retos de escribir -----------------------------------------------------------------------

/** Con qué se empieza un reto y qué pruebas se ven. */
export const retoDelTaller = (reto: string) => llamar<VistaRetoTaller>('reto_del_taller', { reto });

/** Los errores mientras se escribe. Sin `reto`, en el taller libre. */
export const comprobarCodigo = (reto: string | null, archivos: Archivo[]) =>
	llamar<InformeComprobacion>('comprobar_codigo', { reto, archivos });

/** «Compilar y probar». */
export const probarReto = async (
	reto: string,
	archivos: Archivo[],
	alAvanzar?: (avance: Avance) => void
) => llamar<InformeReto>('probar_reto', { reto, archivos, avance: await canal(alAvanzar) });

/** Lo que mira la rúbrica del proyecto final. */
export const medirProyecto = async (
	reto: string,
	archivos: Archivo[],
	alAvanzar?: (avance: Avance) => void
) => llamar<InformeProyecto>('medir_proyecto', { reto, archivos, avance: await canal(alAvanzar) });

/** Prueba una respuesta que el juego no conocía: la que monta `motor.para_el_taller`. */
export const probarRespuesta = (respuesta: RespuestaPorProbar) =>
	llamar<InformeRespuesta>('probar_respuesta', { respuesta });

// --- El taller libre -----------------------------------------------------------------------------

/** Compila y ejecuta un programa. `escrito` es lo que se teclea en su entrada. */
export const probarPrograma = (archivos: Archivo[], escrito = '') =>
	llamar<InformeEjecucion>('probar_programa', { archivos, escrito });

/** Pasa las pruebas `#[test]` del programa. */
export const probarPruebasPropias = (archivos: Archivo[]) =>
	llamar<InformePruebas>('probar_pruebas_propias', { archivos });

// --- Las 14 etapas del juego original --------------------------------------------------------------

export const etapasDelTaller = () => llamar<Etapa[]>('etapas_del_taller');

/** El código original de una etapa, listo para cambiarlo. */
export const copiaDeEtapa = (etapa: string) => llamar<string>('copia_de_etapa', { etapa });

export const ejecutarEtapa = (etapa: string, codigo: string, escrito = '') =>
	llamar<InformeEtapa>('ejecutar_etapa', { etapa, codigo, escrito });

export const probarEtapa = (etapa: string, codigo: string) =>
	llamar<InformeEtapa>('probar_etapa', { etapa, codigo });

/** ¿Está hecho el encargo? */
export const comprobarEncargo = (encargo: string, codigo: string, escrito = '') =>
	llamar<InformeEtapa>('comprobar_encargo', { encargo, codigo, escrito });

// --- El código a medias ---------------------------------------------------------------------------
//
// `trabajo` es el identificador del reto, el de la etapa o `LIBRE`.

/** `null` si no se ha tocado todavía. */
export const leerTrabajo = (trabajo: string) => llamar<Archivo[] | null>('leer_trabajo', { trabajo });

export const guardarTrabajo = (trabajo: string, archivos: Archivo[]) =>
	llamar<void>('guardar_trabajo', { trabajo, archivos });

/** «Restaurar el original», después de confirmarlo. */
export const olvidarTrabajo = (trabajo: string) => llamar<void>('olvidar_trabajo', { trabajo });

/** «Abrir en mi editor». Al volver al juego, `leerTrabajo` trae lo que se haya cambiado. */
export const abrirEnEditor = (trabajo: string, archivos: Archivo[]) =>
	llamar<Editor>('abrir_en_editor', { trabajo, archivos });

// --- Las propuestas -------------------------------------------------------------------------------

/** Cuántas respuestas ha encontrado quien juega que funcionan y el juego no conocía. */
export const cuantasPropuestas = () => llamar<number>('cuantas_propuestas');

export const exportarPropuestas = () => llamar<Exportado>('exportar_propuestas');

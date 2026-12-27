// Para practicar fuera del juego (plan 2.11): con qué programa del repositorio y con qué ejercicios de Rustlings se
// sigue en cada parada. Lo enseñan la ficha del distrito y su resumen.
//
// Son datos de aquí, y no del contenido: el núcleo no los usa para nada.
import { REPOSITORIO } from '#lib/enlaces.ts';
import type { Parada } from '#lib/nucleo/motor.ts';

/** El juego de terminal se fue haciendo por etapas: cada una es un programa entero de `examples/`. */
export interface Etapa {
	/** `etapa07_struct_caja`: el nombre de su archivo. */
	nombre: string;
	/** Lo que se teclea en la terminal, dentro de la carpeta del repositorio. */
	orden: string;
	/** Qué se ve en ella, si una parada tiene dos. */
	donde?: string;
}

export interface Fuera {
	/** Una frase: de qué va la parada. */
	tema: string;
	etapas: Etapa[];
	/** Las carpetas de ejercicios, en inglés. */
	rustlings: string[];
}

const etapa = (nombre: string, donde?: string): Etapa => ({
	nombre,
	orden: `cargo run --example ${nombre}`,
	donde
});
/** En estas dos lo que se lanza son sus pruebas. */
const laQueSePrueba = (nombre: string): Etapa => ({ nombre, orden: `cargo test --example ${nombre}` });

const DE_CADA_PARADA: Record<Parada, Fuera> = {
	0: { tema: 'El primer programa', etapas: [etapa('etapa01_hola')], rustlings: ['00_intro'] },
	1: { tema: 'Variables y mutabilidad', etapas: [etapa('etapa01_hola')], rustlings: ['01_variables'] },
	2: { tema: 'Los tipos de datos', etapas: [etapa('etapa02_primera_caja')], rustlings: ['04_primitive_types'] },
	3: { tema: 'Las funciones', etapas: [etapa('etapa04_pistas')], rustlings: ['02_functions'] },
	4: { tema: 'Decidir y repetir: `if` y los bucles', etapas: [etapa('etapa03_alarma')], rustlings: ['03_if'] },
	5: {
		tema: 'La propiedad: de quién es cada valor',
		etapas: [etapa('etapa07_struct_caja')],
		rustlings: ['06_move_semantics']
	},
	6: {
		tema: 'Prestar sin entregar: referencias, slices y texto',
		etapas: [
			etapa('etapa07_struct_caja', 'Ventanillas de consulta'),
			etapa('etapa04_pistas', 'Sala de recortes')
		],
		rustlings: ['06_move_semantics', '09_strings', '05_vecs']
	},
	7: { tema: 'Structs y métodos', etapas: [etapa('etapa07_struct_caja')], rustlings: ['07_structs'] },
	8: {
		tema: 'Enums, `Option` y `match`',
		etapas: [etapa('etapa08_enums')],
		rustlings: ['08_enums', '12_options']
	},
	9: { tema: 'Módulos, paquetes y *crates*', etapas: [etapa('etapa09_modulos')], rustlings: ['10_modules'] },
	10: {
		tema: 'Colecciones: `Vec`, `String` y `HashMap`',
		etapas: [etapa('etapa14_hashmap')],
		rustlings: ['05_vecs', '09_strings', '11_hashmaps']
	},
	11: { tema: 'El manejo de errores', etapas: [etapa('etapa13_archivos')], rustlings: ['13_error_handling'] },
	12: {
		tema: 'Genéricos y traits',
		etapas: [etapa('etapa10_traits')],
		rustlings: ['14_generics', '15_traits']
	},
	// Ninguna etapa anota *lifetimes*: el juego de terminal no los necesita.
	13: { tema: 'Los *lifetimes*: hasta cuándo vale una referencia', etapas: [], rustlings: ['16_lifetimes'] },
	14: { tema: 'Las pruebas automáticas', etapas: [laQueSePrueba('etapa11_pruebas')], rustlings: ['17_tests'] },
	15: { tema: 'Closures e iteradores', etapas: [laQueSePrueba('etapa12_iteradores')], rustlings: ['18_iterators'] },
	banco: {
		tema: 'El proyecto final, con todo lo aprendido',
		etapas: [{ nombre: 'el juego de terminal entero', orden: 'cargo run' }],
		rustlings: ['quizzes']
	}
};

/** Una parada que todavía no está aquí no propone nada. */
export const fueraDelJuego = (parada: Parada): Fuera | undefined => DE_CADA_PARADA[parada];

/** «etapa 07». Del Banco Central se propone el juego entero, que no es ninguna etapa. */
export function numeroDeEtapa({ nombre }: Etapa): number | undefined {
	const numero = /^etapa(\d+)_/.exec(nombre)?.[1];
	return numero === undefined ? undefined : Number(numero);
}

/** Dónde se lee el código de una etapa sin tener que bajarse nada. */
export const codigoDeLaEtapa = (etapa: Etapa): string =>
	numeroDeEtapa(etapa) === undefined ? REPOSITORIO : `${REPOSITORIO}/blob/main/examples/${etapa.nombre}.rs`;

export const RUSTLINGS = 'https://github.com/rust-lang/rustlings/tree/main/exercises/';
/** Cómo se instala Rust, en la página de sus autores. */
export const INSTALAR_RUST = 'https://rustup.rs/';
export const HACE_FALTA_RUST =
	'Necesitas Rust instalado; en Windows, también las Build Tools de Visual Studio.';

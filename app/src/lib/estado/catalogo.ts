// Los ajustes que hay: dónde se guarda cada uno, qué valores admite y cuál tiene si nadie lo toca (plan 3.12).
//
// Aquí no hay nada reactivo ni se toca el navegador: eso está en `ajustes.svelte.ts`.
import type { AjustesDeJuego } from '#lib/nucleo/motor.ts';
import type { Bloque } from './documento.ts';

/** Los 7 pasos del tamaño del texto (K53), como fracción: 0,9 es el 90 %. */
export const PASOS_TEXTO = [0.9, 1, 1.1, 1.25, 1.5, 1.75, 2] as const;
/** Horas que se pueden elegir con «Según la hora» (d.14). */
export const HORAS_DIA = ['05:00', '06:00', '07:00', '08:00', '09:00', '10:00', '11:00', '12:00'];
export const HORAS_NOCHE = ['16:00', '17:00', '18:00', '19:00', '20:00', '21:00', '22:00', '23:00'];

/** Un ajuste: dónde se guarda dentro del bloque, qué valores admite y cuál tiene si nadie lo toca. */
interface Ajuste<T> {
	seccion: string;
	clave: string;
	valores: readonly T[];
	defecto: T;
}

/** Sin decir cuál, el de por defecto es el primero. */
function elige<const T>(donde: string, valores: readonly T[], defecto = valores[0]!): Ajuste<T> {
	const [seccion = '', clave = ''] = donde.split('.');
	return { seccion, clave, valores, defecto };
}
const siONo = (donde: string, defecto: boolean) => elige<boolean>(donde, [true, false], defecto);

/**
 * Todos los ajustes de presentación, menos los de sonido. Para añadir uno basta con ponerlo aquí: leerlo,
 * guardarlo y restablecerlo sale solo. Los nombres de la izquierda son los que usa la interfaz; los de la
 * derecha, los del catálogo del plan (3.12), que son los que quedan escritos.
 */
const CATALOGO = {
	/** `sistema` es «Como el sistema» y `hora`, «Según la hora» (K54). */
	modoColor: elige('aspecto.modo_color', ['sistema', 'hora', 'noche', 'dia']),
	diaDesde: elige<string>('aspecto.dia_desde', HORAS_DIA, '08:00'),
	nocheDesde: elige<string>('aspecto.noche_desde', HORAS_NOCHE, '20:00'),
	/** Los alternativos se compran en el mercado del Tuerto (K51). */
	esmalte: elige('aspecto.esmalte', ['serie', 'azul-telegrafo', 'gris-acero']),
	contraste: elige('acceso.contraste', ['sistema', 'si', 'no']),
	daltonismo: elige('acceso.daltonismo', ['no', 'rojo-verde']),

	tamano: elige<number>('lectura.tamano', PASOS_TEXTO, 1),
	duracionAvisos: elige('lectura.duracion_avisos', ['normal', 'larga', 'hasta-cerrar']),

	/** En pantalla: Como el sistema, Completas, Reducidas y Mínimas (K52). */
	animaciones: elige('movimiento.animaciones', ['sistema', 'completo', 'reducido', 'ninguno']),
	/** Cuándo se ve entera la apertura: en las cajas del distrito, nunca, o solo su resultado. */
	apertura: elige('movimiento.apertura', ['completa', 'corta', 'resultado']),

	avisoRepaso: siONo('juego.aviso_repaso', true),
	mensajeRustc: elige('juego.mensaje_rustc', ['plegado', 'desplegado']),

	focoVisible: siONo('acceso.foco', false),
	/** El lado de lo que se pulsa, en píxeles. */
	zonas: elige<number>('acceso.zonas', [44, 56]),
	/** Los atajos de una sola tecla (WCAG 2.1.4). */
	atajos: siONo('acceso.atajos', true)
};

type Catalogo = typeof CATALOGO;
export type NombreAjuste = keyof Catalogo;
/** Un valor por ajuste, con su tipo: `valores.modoColor` solo puede ser uno de los cuatro. */
export type Valores = { [K in NombreAjuste]: Catalogo[K]['defecto'] };

export type ModoColor = Valores['modoColor'];
export type Esmalte = Valores['esmalte'];
export type Animaciones = Valores['animaciones'];
export type Contraste = Valores['contraste'];

const NOMBRES = Object.keys(CATALOGO) as NombreAjuste[];

export const POR_DEFECTO = Object.fromEntries(
	NOMBRES.map((nombre) => [nombre, CATALOGO[nombre].defecto])
) as Valores;

/** Convierte el bloque guardado en valores con tipo. Un valor desconocido se ignora (3.12.13). */
export function desdeBloque(bloque: Bloque): Valores {
	return Object.fromEntries(
		NOMBRES.map((nombre) => {
			const { seccion, clave, valores, defecto } = CATALOGO[nombre];
			const guardado = bloque[seccion]?.[clave];
			return [nombre, (valores as readonly unknown[]).includes(guardado) ? guardado : defecto];
		})
	) as Valores;
}

/** Escribe unos valores en el bloque, sin tocar las demás claves que ya tuviera. */
export function enBloque(bloque: Bloque, valores: Partial<Valores>): Bloque {
	const nuevo = { ...bloque };
	for (const nombre of Object.keys(valores) as NombreAjuste[]) {
		const { seccion, clave } = CATALOGO[nombre];
		nuevo[seccion] = { ...nuevo[seccion], [clave]: valores[nombre] };
	}
	return nuevo;
}

// --- Los que van en la partida ----------------------------------------------------------------------

/** Los mismos que pone el núcleo en una partida nueva: lo comprueba `test/unidad/ajustes.spec.ts`. */
export const JUEGO_POR_DEFECTO: AjustesDeJuego = {
	dificultad: 'oficial',
	ajuste_automatico: true,
	ofrecer_pista: 'segun_dificultad',
	porques: 'automaticas',
	seguridad: true,
	lamina_en_reto: 'segun_dificultad',
	intercalado: true,
	limite_repaso: 8,
	repaso_nuevas: true,
	inicio_dia: 4,
	contrarreloj: false,
	contrarreloj_tiempo: 'vez_y_media'
};

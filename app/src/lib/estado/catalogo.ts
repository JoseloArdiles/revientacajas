// Los ajustes que hay: dónde se guarda cada uno, qué valores admite y cuál tiene si nadie lo toca (plan 3.12).
//
// Aquí no hay nada reactivo ni se toca el navegador: eso está en `ajustes.svelte.ts`.
import type { AjustesDeJuego } from '#lib/nucleo/motor.ts';
import { leerTeclas, type Teclas } from './atajos.ts';
import type { Bloque } from './documento.ts';

/** Los 7 pasos del tamaño del texto (K53), como fracción: 0,9 es el 90 %. */
export const PASOS_TEXTO = [0.9, 1, 1.1, 1.25, 1.5, 1.75, 2] as const;
/** Cuántas veces más deprisa van las láminas que avanzan solas. */
export const VELOCIDADES = [0.5, 0.75, 1, 1.25, 1.5, 2] as const;
/** Los pasos del zoom de la ventana, en la app de escritorio. */
export const NIVELES_DE_ZOOM: readonly number[] = [0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2];
/** Horas que se pueden elegir con «Según la hora» (d.14). */
export const HORAS_DIA = ['05:00', '06:00', '07:00', '08:00', '09:00', '10:00', '11:00', '12:00'];
export const HORAS_NOCHE = ['16:00', '17:00', '18:00', '19:00', '20:00', '21:00', '22:00', '23:00'];

/** Un ajuste: dónde se guarda dentro del bloque, qué valores admite y cuál tiene si nadie lo toca. */
interface Ajuste<T> {
	seccion: string;
	clave: string;
	/** Los que hay para elegir o, si no caben en una lista, cómo se lee lo guardado. */
	valores: readonly T[] | ((guardado: unknown) => T);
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
	daltonismo: elige('acceso.daltonismo', ['no', 'rojo-verde', 'azul-amarillo']),
	/** `sencillos` quita los decorados. */
	fondos: elige('aspecto.fondos', ['completos', 'sencillos']),
	texturas: siONo('aspecto.texturas', true),

	/** Más aire, menos adornos y una instrucción en cada paso (plan 4.15.6). */
	lecturaFacil: siONo('lectura.facil', false),
	tamano: elige<number>('lectura.tamano', PASOS_TEXTO, 1),
	/** El del código, respecto al del texto. */
	tamanoCodigo: elige('lectura.tamano_codigo', ['igual', 'mas', 'menos']),
	interlineado: elige('lectura.interlineado', ['normal', 'amplio']),
	/** Cuántos caracteres caben en una línea de un párrafo. */
	medida: elige<number>('lectura.medida', [64, 80]),
	/** Cuándo se parten las líneas de código que no caben. */
	ajusteCodigo: elige('lectura.ajuste_codigo', ['estrechas', 'siempre', 'nunca']),
	/** «préstamo (*borrow*)», en los textos que explican y en el Cuaderno. */
	terminosIngles: siONo('lectura.terminos_ingles', true),
	/** Cómo aparece lo que dice un personaje en una escena. */
	velocidadTexto: elige('lectura.velocidad_texto', ['entero', 'rapido', 'pausado']),
	/** Quién pasa a la frase siguiente de una escena. */
	avanceDialogos: elige('lectura.avance_dialogos', ['manual', 'automatico']),
	subrayarEnlaces: siONo('lectura.subrayar_enlaces', true),
	duracionAvisos: elige('lectura.duracion_avisos', ['normal', 'larga', 'hasta-cerrar']),

	/** En pantalla: Como el sistema, Completas, Reducidas y Mínimas (K52). */
	animaciones: elige('movimiento.animaciones', ['sistema', 'completo', 'reducido', 'ninguno']),
	/** Cuándo se ve entera la apertura: en las cajas del distrito, nunca, o solo su resultado. */
	apertura: elige('movimiento.apertura', ['completa', 'corta', 'resultado']),
	/** Los fondos de las escenas se mueven un poco al mover el puntero. */
	paralaje: siONo('movimiento.paralaje', true),
	/** Los pilotos de alarma, al encenderse, y el del botón que está trabajando. */
	pilotos: siONo('movimiento.pilotos', true),
	/** Con «No», un marco de latón señala lo que señalaría Ferro. */
	ferroCamina: siONo('movimiento.ferro', true),
	laminasSolas: siONo('movimiento.laminas_solas', false),
	velocidadLaminas: elige<number>('movimiento.velocidad_laminas', VELOCIDADES, 1),

	avisoRepaso: siONo('juego.aviso_repaso', true),
	/** Preguntar antes de gastar en el mercado del Tuerto (P27-9). */
	confirmarCompras: siONo('juego.confirmar_compras', true),
	/** Los números de artículo del Escribano, como E0382. */
	codigoError: siONo('juego.codigo_error', true),
	mensajeRustc: elige('juego.mensaje_rustc', ['plegado', 'desplegado', 'al-lado']),
	/** Las notas a lápiz debajo de cada parte del mensaje. También se cambia en la ficha. */
	notasRustc: siONo('juego.notas_rustc', true),
	/** Lo que señala Ferro la primera vez. */
	consejosFerro: siONo('juego.consejos_ferro', true),
	comoEstaHecho: siONo('juego.como_esta_hecho', false),
	confirmarSalida: siONo('juego.confirmar_salida', false),
	/** A los cuántos minutos se sugiere una pausa. Con 0, nunca. */
	pausa: elige<number>('juego.pausa', [45, 60, 90, 0], 60),

	focoVisible: siONo('acceso.foco', false),
	/** El lado de lo que se pulsa, en píxeles. */
	zonas: elige<number>('acceso.zonas', [44, 56]),
	/** Los atajos de una sola tecla (WCAG 2.1.4). */
	atajos: siONo('acceso.atajos', true),
	/** Los que tienen otra tecla que la de serie. */
	teclas: { seccion: 'acceso', clave: 'reasignar', valores: leerTeclas, defecto: {} } as Ajuste<Teclas>,
	/** La barra de teclas de Rust, debajo del editor. Automática: en las pantallas táctiles. */
	teclasRust: elige('acceso.teclas_rust', ['automatica', 'siempre', 'nunca']),
	/** Los huecos que se escriben, con fichas para pulsar. Automático: en las pantallas táctiles. */
	huecosConFichas: elige('acceso.fichas', ['automatico', 'siempre', 'nunca']),
	narrarLaminas: siONo('acceso.narrar_laminas', true),
	laminasTabla: siONo('acceso.laminas_tabla', false),
	/** Con Ctrl y la rueda, + o -, en la app de escritorio. En la web, eso es cosa del navegador. */
	zoomVentana: siONo('acceso.zoom', true),
	/** Cuánto, si se usa. No tiene fila en Ajustes: se cambia con esas teclas. */
	nivelZoom: elige<number>('acceso.nivel_zoom', NIVELES_DE_ZOOM, 1),
	consejosLector: siONo('acceso.consejos_lector', false),

	/** Los errores del compilador, un momento después de dejar de teclear. */
	comprobarAlEscribir: siONo('taller.comprobar', true),
	autocompletado: siONo('taller.autocompletado', false)
};

type Catalogo = typeof CATALOGO;
export type NombreAjuste = keyof Catalogo;
/** Un valor por ajuste, con su tipo: `valores.modoColor` solo puede ser uno de los cuatro. */
export type Valores = { [K in NombreAjuste]: Catalogo[K]['defecto'] };

export type ModoColor = Valores['modoColor'];
export type Esmalte = Valores['esmalte'];
export type Animaciones = Valores['animaciones'];
export type Contraste = Valores['contraste'];
export type Daltonismo = Valores['daltonismo'];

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
			if (typeof valores === 'function') return [nombre, valores(guardado)];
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

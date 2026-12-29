// Lo que comparten los módulos de audio (plan 5.13): los efectos, los buses y la ficha de cada sonido.
//
// Qué suena y a qué volumen lo deciden funciones puras (`mezcla`, `musica`, `variaciones`, `alarmas` y
// `subtitulos`), que se prueban sin altavoces. Lo que toca Web Audio está en `grafo`, `lugar` y `motor`.
//
// Todo va en segundos, como en Web Audio, menos los subtítulos, que van en milisegundos, como
// `performance.now()`.
import type { Capa, Ritmo } from './musica.ts';

/** Los 24 efectos de la tabla 5.13.3, en su orden (SFX01 a SFX24), y la lija del llavero (3.7.3). */
export const EFECTOS = [
	'ui_tecla',
	'ui_interruptor',
	'ui_regulador',
	'dial_trinquete',
	'rueda_alineada',
	'cerca_cae',
	'pestillo',
	'puerta_abre',
	'luz_dentro',
	'sello_conforme',
	'escribano_lee',
	'escribano_rechaza',
	'nota_margen',
	'alarma_suave',
	'alarma_general',
	'linterna',
	'estetoscopio',
	'monedas',
	'insignia',
	'ferro_pasos',
	'ficha_papel',
	'tranvia',
	'llave_oxidada',
	'modo_luz',
	'lija'
] as const;

export type IdEfecto = (typeof EFECTOS)[number];

/** Los cuatro grupos de sonidos con volumen propio. Todos desembocan en el general. */
export type Bus = 'musica' | 'ambiente' | 'efectos' | 'interfaz';

/** Lo que hay que saber de un efecto para tocarlo. Los datos vienen de `contenido/sonidos.toml`. */
export interface FichaDeSonido {
	bus: Bus;
	/** Cuántas grabaciones distintas tiene: 1 o más. */
	variaciones: number;
	/**
	 * Qué decide la variación cuando no es el azar: la puerta suena según el tipo de caja y la insignia,
	 * según su metal.
	 */
	segun?: 'caja' | 'metal';
	/** Es música, con sus notas: no se le cambia el tono, que desafinaría. */
	afinado?: boolean;
	/** Se repite hasta que se para: la pluma del Escribano, los pasos de Ferro. */
	bucle?: boolean;
	/** El texto del subtítulo, sin corchetes. Los efectos que no lo tienen no salen en la banda. */
	subtitulo?: string;
}

export type TablaDeSonidos = Record<IdEfecto, FichaDeSonido>;

// ---------------------------------------------------------------------------------------------
// Los archivos
// ---------------------------------------------------------------------------------------------

/** Cómo viene un sonido: Opus en WebM o, si el navegador no lo entiende, AAC en `.m4a` (5.13.8). */
export type Formato = 'webm' | 'm4a';

/** La dirección del mismo sonido en cada formato. */
export type Archivos = Record<Formato, string>;

/** Un trozo de un archivo, en segundos. */
export interface Trozo {
	inicio: number;
	duracion: number;
}

/** Muchos efectos en un solo archivo, uno detrás de otro: una sola descarga (5.13.8). */
export interface Paquete {
	archivos: Archivos;
	/** Cuándo se descarga: con el primer gesto o al entrar en la primera caja. */
	cuando: 'inicio' | 'caja';
	/** Dónde está cada variación de cada efecto. */
	efectos: Partial<Record<IdEfecto, Trozo[]>>;
}

/** Los sonidos del dial que se venden en el Mercado (3.11.2), por su `id`. El de serie es `dial_trinquete`. */
export interface PaqueteDelDial {
	archivos: Archivos;
	sonidos: Record<string, Trozo[]>;
}

/** Algo que se oye de vez en cuando en un lugar, por encima del bucle: un silbato, una gota (5.13.2). */
export interface Suelto {
	id: string;
	/** Sus grabaciones. */
	trozos: Trozo[];
	/** Lo que sale por cada vez que salen los demás. Si falta, 1. */
	veces?: number;
	/** Tiene notas, y la música suena a la vez: no se le cambia el tono. */
	afinado?: boolean;
}

/** Lo que suena de fondo en un lugar de la ciudad. Los subtítulos van sin corchetes. */
export interface Lugar {
	ambiente?: {
		archivos: Archivos;
		/** Dónde empieza el bucle. Lo de antes es un poco de su final, para unirlos (`bucle.ts`). Si falta, en 0. */
		inicio?: number;
		/** Lo que dura el bucle, sin el relleno que añade el códec. */
		duracion: number;
		subtitulo?: string;
	};
	/** Lo que suena de vez en cuando. Van todos en un archivo, y sus grabaciones, en un solo canal. */
	sueltos?: {
		archivos: Archivos;
		/** Todo lo que puede sonar, en una línea: se escribe una vez, al poco de llegar. */
		subtitulo?: string;
		sonidos: Suelto[];
	};
	musica?: {
		ritmo: Ritmo;
		/** Dónde empieza el bucle en cada archivo, menos en el remate, que no se repite. Como el del ambiente. */
		inicio?: number;
		/** Las cuatro pistas de 5.13.4. Puede faltar cualquiera. */
		capas?: Partial<Record<Capa, Archivos>>;
		/** Todo mezclado en una sola pista, para cuando no se usan las capas. */
		pista?: Archivos;
		subtitulo?: string;
		/** Lo que se escribe cuando entra una capa: «entra la trompeta». El de la base, si se entra con ella sola. */
		entradas?: Partial<Record<Capa, string>>;
	};
}

/** Todos los sonidos que hay, por archivo. */
export interface Manifiesto {
	paquetes: Paquete[];
	dial?: PaqueteDelDial;
	lugares: Record<string, Lugar>;
}

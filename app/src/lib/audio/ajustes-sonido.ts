// Los ajustes de Sonido (plan 3.12.6; canon K62 y K63), tal como se guardan en la sección `sonido` de
// `rc.ajustes.v1`.
//
// Aquí solo se traduce entre el bloque guardado y unos valores con tipo, como hacen `desdeBloque` y
// `enBloque` con los de aspecto.
import type { Bloque } from '../estado/documento.ts';
import type { Bus } from './tipos.ts';

/** Cómo suena la alarma general en la caja del distrito: Timbre, Campanilla suave o Solo visual. */
export type AlarmaDistrito = 'timbre' | 'campanilla_suave' | 'solo_visual';
export type TamanoSubtitulos = 'normal' | 'grande';

/** Los reguladores de volumen, de 0 a 100. */
export type Volumenes = Record<Bus | 'general', number>;

export interface AjustesDeSonido extends Volumenes {
	/** Voces y murmullos, de 0 a 100. No se enseña mientras no haya voces (U16). */
	voces: number;
	subtitulos: boolean;
	subtitulosTamano: TamanoSubtitulos;
	/** Música que crece con las ruedas. Con «No», una sola pista por lugar. */
	musicaCapas: boolean;
	/** Bajar la música al leer. */
	bajarAlLeer: boolean;
	mono: boolean;
	/** Modo calma: sin alarmas sonoras ni música de tensión. */
	calma: boolean;
	/** Silenciar al cambiar de ventana. */
	sinFoco: boolean;
	alarmaDistrito: AlarmaDistrito;
}

export const SONIDO_POR_DEFECTO: AjustesDeSonido = {
	general: 80,
	musica: 60,
	ambiente: 50,
	efectos: 80,
	interfaz: 60,
	voces: 70,
	subtitulos: true,
	subtitulosTamano: 'normal',
	musicaCapas: true,
	bajarAlLeer: true,
	mono: false,
	calma: false,
	sinFoco: true,
	alarmaDistrito: 'timbre'
};

/** Un volumen guardado, si es un número de 0 a 100; si no, el de por defecto. */
function volumen(valor: unknown, defecto: number): number {
	return typeof valor === 'number' && valor >= 0 && valor <= 100 ? Math.round(valor) : defecto;
}

function siONo(valor: unknown, defecto: boolean): boolean {
	return typeof valor === 'boolean' ? valor : defecto;
}

function uno<T extends string>(valor: unknown, permitidos: readonly T[], defecto: T): T {
	return permitidos.includes(valor as T) ? (valor as T) : defecto;
}

/** Lee la sección `sonido` de un bloque. Lo que falte o no se entienda vale lo de por defecto (3.12.13). */
export function sonidoDesdeBloque(bloque: Bloque): AjustesDeSonido {
	const s = bloque.sonido ?? {};
	const d = SONIDO_POR_DEFECTO;
	return {
		general: volumen(s.general, d.general),
		musica: volumen(s.musica, d.musica),
		ambiente: volumen(s.ambiente, d.ambiente),
		efectos: volumen(s.efectos, d.efectos),
		interfaz: volumen(s.interfaz, d.interfaz),
		voces: volumen(s.voces, d.voces),
		subtitulos: siONo(s.subtitulos, d.subtitulos),
		subtitulosTamano: uno(s.subtitulos_tamano, ['normal', 'grande'], d.subtitulosTamano),
		musicaCapas: siONo(s.musica_capas, d.musicaCapas),
		bajarAlLeer: siONo(s.bajar_al_leer, d.bajarAlLeer),
		mono: siONo(s.mono, d.mono),
		calma: siONo(s.calma, d.calma),
		sinFoco: siONo(s.sin_foco, d.sinFoco),
		alarmaDistrito: uno(
			s.alarma_distrito,
			['timbre', 'campanilla_suave', 'solo_visual'],
			d.alarmaDistrito
		)
	};
}

/** Escribe los ajustes de Sonido en el bloque, sin tocar las demás claves que ya tuviera. */
export function sonidoEnBloque(bloque: Bloque, a: AjustesDeSonido): Bloque {
	return {
		...bloque,
		sonido: {
			...bloque.sonido,
			general: a.general,
			musica: a.musica,
			ambiente: a.ambiente,
			efectos: a.efectos,
			interfaz: a.interfaz,
			voces: a.voces,
			subtitulos: a.subtitulos,
			subtitulos_tamano: a.subtitulosTamano,
			musica_capas: a.musicaCapas,
			bajar_al_leer: a.bajarAlLeer,
			mono: a.mono,
			calma: a.calma,
			sin_foco: a.sinFoco,
			alarma_distrito: a.alarmaDistrito
		}
	};
}

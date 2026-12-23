// Cuánto suena cada bus (plan 5.13.5 a 5.13.7): de los reguladores de Ajustes y de lo que pasa en la
// pantalla a la ganancia de cada `GainNode`.
//
// El Modo calma no aparece aquí a propósito: no baja ningún volumen, cambia qué suena. La alarma la cambia
// `alarmas.ts` y la música, `musica.ts`.
import type { AjustesDeSonido, Volumenes } from './ajustes-sonido.ts';

/** Cuánto baja la música mientras se lee, en decibelios. */
const AL_LEER = -8;
/** Lo que tarda en apartarse y en volver, en segundos. */
export const RAMPA_AL_LEER = 0.12;

/** De decibelios a ganancia: -20 dB es la décima parte de la amplitud. */
export function decibelios(db: number): number {
	return 10 ** (db / 20);
}

/**
 * La ganancia de un regulador de 0 a 100: el cuadrado de su recorrido.
 *
 * El oído no nota la amplitud en línea recta: para que algo parezca la mitad de fuerte hay que bajarlo
 * unos 10 dB, que es dejarlo en un tercio y no en la mitad. Con una recta, casi todo el cambio se oiría en
 * el primer tramo del regulador. El cuadrado es la curva sencilla que más se acerca (a medio recorrido, -12
 * dB) y, al revés que una escala de decibelios, llega al silencio en el 0 sin un caso aparte.
 */
export function ganancia(volumen: number): number {
	const recorrido = Math.min(100, Math.max(0, volumen)) / 100;
	return recorrido * recorrido;
}

/** Lo que pasa en la pantalla y cambia el volumen. */
export interface Escucha {
	/** Se ha silenciado todo con la tecla `M` o con el botón de sonido. */
	silenciado: boolean;
	/** El juego está a la vista: ni otra ventana delante ni otra pestaña. */
	delante: boolean;
	/** Se está leyendo un plan, una ficha, una lámina o una explicación. */
	leyendo: boolean;
}

/**
 * «Silenciar al cambiar de ventana»: el audio entero se suspende y al volver sigue por donde iba. Con el
 * ajuste en «No», suena aunque el juego no esté delante.
 */
export function enPausa(ajustes: AjustesDeSonido, escucha: Escucha): boolean {
	return ajustes.sinFoco && !escucha.delante;
}

/** La ganancia de cada bus y la del general, por el que pasan todos. */
export function mezclar(ajustes: AjustesDeSonido, escucha: Escucha): Volumenes {
	const callado = escucha.silenciado || enPausa(ajustes, escucha);
	const apartada = escucha.leyendo && ajustes.bajarAlLeer;
	return {
		general: callado ? 0 : ganancia(ajustes.general),
		musica: ganancia(ajustes.musica) * (apartada ? decibelios(AL_LEER) : 1),
		ambiente: ganancia(ajustes.ambiente),
		efectos: ganancia(ajustes.efectos),
		interfaz: ganancia(ajustes.interfaz)
	};
}

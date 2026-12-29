// Las direcciones de las pantallas del juego que dependen de la partida.
import type { Indice } from '#lib/nucleo/indice.ts';
import type { Parada, VistaCaja, VistaPartida } from '#lib/nucleo/motor.ts';
import { cualCaja, minuscula } from '#lib/textos.ts';

/** `/distrito/5`, `/distrito/banco`. */
export const rutaDeParada = (parada: Parada): string => `/distrito/${parada}`;

export const rutaDelPlan = (parada: Parada): string => `${rutaDeParada(parada)}/plan`;

/**
 * El nombre de una caja en la dirección. Su identificador lleva delante la carpeta de su distrito
 * (`00-estacion-del-norte/cantina`), que aquí sobra: el distrito ya está en la dirección.
 */
export const nombreEnLaRuta = (caja: string): string => caja.slice(caja.lastIndexOf('/') + 1);

export const rutaDeCaja = ({ parada, id }: Pick<VistaCaja, 'parada' | 'id'>): string =>
	`${rutaDeParada(parada)}/caja/${nombreEnLaRuta(id)}`;

/** Sin saber la rueda se pone la 1: al entrar, la cerradura pone la que toca. */
export const rutaDeRueda = (caja: Pick<VistaCaja, 'parada' | 'id'>, rueda = 1): string =>
	`${rutaDeCaja(caja)}/rueda/${rueda}`;

export const rutaDelResumen = (caja: Pick<VistaCaja, 'parada' | 'id'>): string =>
	`${rutaDeCaja(caja)}/resumen`;

/**
 * Una lámina a pantalla completa. Su nombre lleva el capítulo (`G07-la-letra-partida`), y dos capítulos pueden ser de
 * la misma parada: la dicen sus llaves. `hasta`: el último paso que se enseña, si aún se está pensando la respuesta.
 */
export function rutaDeLamina(indice: Indice | undefined, guion: string, hasta?: number): string {
	const capitulo = guion.slice(1, 3);
	const suya = indice?.conceptos.find((c) => c.id.startsWith(`C${capitulo}.`))?.parada ?? Number(capitulo);
	return `${rutaDeParada(suya)}/lamina/${guion}${hasta === undefined ? '' : `?hasta=${hasta}`}`;
}

/** Escribir entera la caja del distrito, en el taller de la versión de escritorio. */
export const rutaParaEscribir = (caja: Pick<VistaCaja, 'parada' | 'id'>): string =>
	`${rutaDeCaja(caja)}/taller`;

/** Montarla por piezas, aunque el taller esté listo. */
export const rutaDelMontaje = (caja: Pick<VistaCaja, 'parada' | 'id'>): string =>
	`${rutaDeRueda(caja)}?montaje`;

/** La caja a la que lleva una dirección, si existe. */
export const cajaDeLaRuta = (
	vista: VistaPartida,
	parada: Parada,
	nombre: string
): VistaCaja | undefined =>
	vista.cajas.find((c) => c.parada === parada && nombreEnLaRuta(c.id) === nombre);

/** El golpe del siglo ya está hecho: desde aquí, las noches son libres. */
export const finalSuperado = ({ paradas }: VistaPartida): boolean =>
	paradas.some((p) => p.parada === 'banco' && p.estado === 'terminada');

/**
 * Por dónde se sigue, con el lugar en palabras: «El Puerto, caja fuerte 2 de 4». Primero, la caja que hay a
 * medias; si no, la primera que se pueda abrir. Las blindadas, que son opcionales, solo si no queda otra cosa. En
 * una parada sin empezar se entra por su ficha, que cuenta la llegada. Con el golpe del siglo hecho y todo abierto
 * no hay nada que seguir.
 */
export function dondeSeguir(vista: VistaPartida): { ruta: string; lugar: string } | undefined {
	const caja =
		vista.cajas.find((c) => c.acceso === 'AMedias') ??
		vista.cajas.find((c) => c.acceso === 'Disponible' && c.clase !== 'CajaBlindada') ??
		vista.cajas.find((c) => c.acceso === 'Disponible');
	const parada = vista.paradas.find((p) => p.parada === caja?.parada);
	if (!caja || !parada) {
		return finalSuperado(vista) ? undefined : { ruta: '/plano', lugar: 'Plano de Herrumbre' };
	}
	const nueva = vista.cajas.every(
		(c) => c.parada !== caja.parada || c.acceso === 'Disponible' || c.acceso === 'Bloqueada'
	);
	return nueva
		? { ruta: rutaDeParada(caja.parada), lugar: parada.nombre }
		: { ruta: rutaDeRueda(caja), lugar: `${parada.nombre}, ${minuscula(cualCaja(caja))}` };
}

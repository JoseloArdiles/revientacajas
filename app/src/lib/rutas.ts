// Las direcciones de las pantallas del juego que dependen de la partida.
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

/**
 * Por dónde se sigue, con el lugar en palabras: «El Puerto, caja fuerte 2 de 4». Primero, la caja que hay a
 * medias; si no, la primera que se pueda abrir. En una parada sin empezar se entra por su ficha, que cuenta
 * la llegada.
 */
export function dondeSeguir(vista: VistaPartida): { ruta: string; lugar: string } {
	const caja =
		vista.cajas.find((c) => c.acceso === 'AMedias') ??
		vista.cajas.find((c) => c.acceso === 'Disponible');
	const parada = vista.paradas.find((p) => p.parada === caja?.parada);
	if (!caja || !parada) return { ruta: '/plano', lugar: 'Plano de Herrumbre' };
	const nueva = vista.cajas.every(
		(c) => c.parada !== caja.parada || c.acceso === 'Disponible' || c.acceso === 'Bloqueada'
	);
	return nueva
		? { ruta: rutaDeParada(caja.parada), lugar: parada.nombre }
		: { ruta: rutaDeRueda(caja), lugar: `${parada.nombre}, ${minuscula(cualCaja(caja))}` };
}

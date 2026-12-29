// Los números del expediente en palabras (P19, plan 4.9.4). Con menos de 10 casos no se dan porcentajes: «3 de 7»
// dice lo mismo sin prometer más de lo que se sabe.
import type { Cuenta, Parada, VistaDia, Zona } from '#lib/nucleo/motor.ts';
import { cuantasCajas, cuantos } from '#lib/textos.ts';

const BASTANTES = 10;
const PORCENTAJE = new Intl.NumberFormat('es-ES', { style: 'percent', maximumFractionDigits: 0 });

export const parte = ({ cuantas, total }: Cuenta): number => (total === 0 ? 0 : cuantas / total);

export const hayBastantes = ({ total }: Cuenta): boolean => total >= BASTANTES;

/** «82 %», o «3 de 7» si hay pocos casos. */
export const proporcion = (cuenta: Cuenta): string =>
	hayBastantes(cuenta) ? PORCENTAJE.format(parte(cuenta)) : `${cuenta.cuantas} de ${cuenta.total}`;

/** Las ruedas que tiene, como poco, una caja. */
const POR_CAJA = 4;

/**
 * Lo que falta para poder decir qué cuesta y qué no: «Juega 2 cajas más y sabrás…». Hace falta que alguna parada tenga
 * bastantes ruedas. `undefined`: ya se sabe.
 */
export function cuandoSeSabra(paradas: readonly { aciertos: Cuenta }[]): string | undefined {
	const mejor = Math.max(0, ...paradas.map((p) => p.aciertos.total));
	if (mejor >= BASTANTES) return undefined;
	const cajas = Math.ceil((BASTANTES - mejor) / POR_CAJA);
	return `Juega ${cuantos(cajas, 'caja', 'cajas')} más y sabrás qué parada te cuesta y cuál tienes dominada.`;
}

/** «9 fichas del Escribano leídas, 14 errores arreglados sin pistas». */
export const lecturaDeErrores = (fichas: number, arreglos: number): string =>
	[
		cuantos(fichas, 'ficha del Escribano leída', 'fichas del Escribano leídas'),
		cuantos(arreglos, 'error arreglado sin pistas', 'errores arreglados sin pistas')
	].join(', ');

/** Lo que se ha escrito entero en el taller: «2 cajas del distrito y 1 encargo, escritos y compilados». */
export function codigoReal(cajas: number, encargos: number): string | undefined {
	const suyas = cajas > 0 ? cuantos(cajas, 'caja del distrito', 'cajas del distrito') : undefined;
	const otros = encargos > 0 ? cuantos(encargos, 'encargo', 'encargos') : undefined;
	if (suyas && otros) return `${suyas} y ${otros}, escritos y compilados`;
	if (suyas) return `${suyas} ${cajas === 1 ? 'escrita y compilada' : 'escritas y compiladas'}`;
	return otros && `${otros} ${encargos === 1 ? 'escrito y compilado' : 'escritos y compilados'}`;
}

/** «14 h 20 min», «52 min». */
export function tiempo(minutos: number): string {
	const horas = Math.floor(minutos / 60);
	const resto = minutos % 60;
	if (horas === 0) return `${resto} min`;
	return resto === 0 ? `${horas} h` : `${horas} h ${resto} min`;
}

export const ZONAS: Record<Zona, string> = {
	mas_guiadas: 'más guiadas',
	normales: 'normales',
	mas_exigentes: 'más exigentes'
};

/** La parada de una caja y cómo se llama. Una caja que ya no está no tiene parada. */
export interface ParadaDeUnaCaja {
	parada?: Parada;
	nombre: string;
}

/** Lo que se hizo un día, en frases sin el punto. `paradaDe`: en qué parada está cada caja. */
export function loDelDia(dia: VistaDia, paradaDe: (caja: string) => ParadaDeUnaCaja): string[] {
	const porParada = new Map<string, { parada?: Parada; cuantas: number }>();
	for (const caja of dia.cajas) {
		const { parada, nombre } = paradaDe(caja);
		porParada.set(nombre, { parada, cuantas: (porParada.get(nombre)?.cuantas ?? 0) + 1 });
	}
	const frases = [...porParada].map(([nombre, { parada, cuantas }]) => `${nombre}: ${cuantasCajas(parada, cuantas)}`);
	if (dia.repasos > 0) {
		const limpias = dia.llaves_desoxidadas;
		frases.push(
			limpias > 0 ? `Repaso: ${cuantos(limpias, 'llave desoxidada', 'llaves desoxidadas')}` : 'Repaso terminado'
		);
	}
	if (dia.golpe_del_dia) frases.push('Golpe del día');
	if (dia.llaves_talladas > 0) frases.push(`Llaves talladas: ${dia.llaves_talladas}`);
	if (dia.llaves_pulidas > 0) frases.push(`Llaves pulidas: ${dia.llaves_pulidas}`);
	return frases.length > 0 ? frases : [`${cuantos(dia.ruedas, 'rueda', 'ruedas')}, sin terminar ninguna caja`];
}

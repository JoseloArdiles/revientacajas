// Cómo se cuenta una partida guardada: hasta dónde llega y cuándo se jugó.
import type { ResumenPartida } from '#lib/nucleo/motor.ts';
import * as textos from '#lib/textos.ts';

/** Las paradas de la línea, sin contar el prólogo ni el banco. */
export const PARADAS = 15;

/** «4 de 15 paradas», o el prólogo si aún no hay ninguna. */
export const hastaDonde = ({ pestillos }: ResumenPartida): string =>
	pestillos.length === 0 ? 'Empezando' : `${pestillos.length} de ${PARADAS} paradas`;

/** «2 distritos terminados, 12 insignias y 34 llaves». */
export const loQueTiene = ({ pestillos, insignias, llaves }: ResumenPartida): string =>
	`${textos.cuantos(pestillos.length, 'distrito terminado', 'distritos terminados')}, ${textos.insignias(insignias)} y ${textos.llaves(llaves)}`;

const HORA = new Intl.DateTimeFormat('es-ES', { hour: 'numeric', minute: '2-digit' });
const DIA = new Intl.DateTimeFormat('es-ES', { day: 'numeric', month: 'long' });
const DIA_Y_ANO = new Intl.DateTimeFormat('es-ES', { day: 'numeric', month: 'long', year: 'numeric' });

/** «hoy, 22:40», «ayer, 9:05» o «3 de diciembre, 22:40». */
export function cuando(milisegundos: number, ahora = new Date()): string {
	const fecha = new Date(milisegundos);
	const medianoche = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
	// Redondeado: el día que cambia la hora no dura 24 horas.
	const dias = Math.round((medianoche(ahora) - medianoche(fecha)) / 86_400_000);
	const hora = HORA.format(fecha);
	if (dias === 0) return `hoy, ${hora}`;
	if (dias === 1) return `ayer, ${hora}`;
	const mismoAno = fecha.getFullYear() === ahora.getFullYear();
	return `${(mismoAno ? DIA : DIA_Y_ANO).format(fecha)}, ${hora}`;
}

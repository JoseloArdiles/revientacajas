// Los números del expediente en palabras (P19, plan 4.9.4). Con menos de 10 casos no se dan porcentajes: «3 de 7»
// dice lo mismo sin prometer más de lo que se sabe.
import type { Cuenta, VistaDia, Zona } from '#lib/nucleo/motor.ts';
import { cuantos } from '#lib/textos.ts';

const BASTANTES = 10;
const PORCENTAJE = new Intl.NumberFormat('es-ES', { style: 'percent', maximumFractionDigits: 0 });

export const parte = ({ cuantas, total }: Cuenta): number => (total === 0 ? 0 : cuantas / total);

export const hayBastantes = ({ total }: Cuenta): boolean => total >= BASTANTES;

/** «82 %», o «3 de 7» si hay pocos casos. */
export const proporcion = (cuenta: Cuenta): string =>
	hayBastantes(cuenta) ? PORCENTAJE.format(parte(cuenta)) : `${cuenta.cuantas} de ${cuenta.total}`;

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

/** Lo que se hizo un día, en frases sin el punto. `nombre`: cómo se llama la parada de una caja. */
export function loDelDia(dia: VistaDia, nombre: (caja: string) => string): string[] {
	const porParada = new Map<string, number>();
	for (const caja of dia.cajas) porParada.set(nombre(caja), (porParada.get(nombre(caja)) ?? 0) + 1);
	const frases = [...porParada].map(([parada, n]) => `${parada}: ${cuantos(n, 'caja', 'cajas')}`);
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

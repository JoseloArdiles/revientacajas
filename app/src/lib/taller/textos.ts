// Lo que se dice al terminar cada cosa del taller, en una frase: es lo único que se anuncia al lector de
// pantalla, y no línea por línea (plan 4.10.5).
import type { Rubrica } from '#lib/nucleo/motor.ts';
import type {
	FinPrograma,
	InformeEjecucion,
	InformeProyecto,
	InformeReto,
	PropiaHecha,
	PruebaHecha,
	Rustc
} from '#lib/taller.ts';
import { cuantos } from '#lib/textos.ts';
import { errores } from './diagnosticos.ts';

/** «rustc 1.100.0 (4b1a6d5e2 2026-11-05)»: con el principio basta. */
export const nombreDeRust = ({ version }: Rustc): string => version.split(' ').slice(0, 2).join(' ');

/** «1.79» */
export const versionDeRust = ({ version }: Rustc): string => /\d+\.\d+/.exec(version)?.[0] ?? version;

/** Como se escribirían detrás del nombre del programa: `alarma radio.txt`. Con espacios, entre comillas. */
export const comoSeTeclean = (argumentos: readonly string[]): string =>
	argumentos.map((a) => (a === '' || /\s/.test(a) ? `"${a}"` : a)).join(' ');

const SIN_TIEMPO =
	'Tu programa llevaba demasiado tiempo ejecutándose y lo hemos parado. Suele pasar con un `loop` que nunca llega a `break`.';

/** Cómo ha acabado un programa. */
export function comoAcabo(fin: FinPrograma): string {
	switch (fin.tipo) {
		case 'termina':
			return 'El programa ha terminado sin errores.';
		case 'codigo':
			return `El programa ha terminado con el código de salida ${fin.codigo}.`;
		case 'panico':
			return `Pánico${fin.linea ? ` en la línea ${fin.linea}` : ''}: ${fin.mensaje}`;
		case 'espera_entrada':
			return 'Tu programa espera que escribas algo.';
		case 'sin_tiempo':
			return SIN_TIEMPO;
		case 'pila_agotada':
			return 'Tu programa se ha quedado sin pila. Suele pasar cuando una función se llama a sí misma sin parar.';
		case 'sin_memoria':
			return 'Tu programa ha pedido más memoria de la que permite el taller: 64 MB.';
		case 'salida_demasiado_larga':
			return 'Tu programa ha escrito más de 64 KB, y lo hemos parado.';
		case 'otro':
			return fin.detalle;
	}
}

export const cuantosErrores = (informe: Pick<InformeEjecucion, 'diagnosticos'>): string =>
	cuantos(errores(informe.diagnosticos).length, 'error', 'errores');

type Corte = Pick<InformeEjecucion, 'parado' | 'error' | 'rechazo' | 'compila' | 'diagnosticos'>;

/** Por qué no ha llegado a ejecutarse. `undefined`: ha compilado. `que`: «La etapa», «Tu programa». */
export function sinCompilar(informe: Corte, que: string): string | undefined {
	if (informe.parado) return 'Parado.';
	if (informe.error) return informe.error;
	if (informe.rechazo) return informe.rechazo;
	return informe.compila ? undefined : `${que} no compila: ${cuantosErrores(informe)}.`;
}

/** «La etapa terminó sin errores.», «La etapa no compila: 1 error.» */
export function resumenDeEjecutar(informe: InformeEjecucion, que: string): string {
	const corte = sinCompilar(informe, que);
	if (corte) return corte;
	const fin = informe.ejecucion?.fin ?? { tipo: 'termina' };
	return fin.tipo === 'termina' ? `${que} terminó sin errores.` : comoAcabo(fin);
}

export const pasa = ({ resultado }: { resultado: { tipo: string } }): boolean =>
	resultado.tipo === 'Pasa';

/** De la prueba de un programa que falla, lo que se ve en una terminal: lo que ha escrito y lo que tenía que salir. */
export function salidasDe({ resultado, distinto }: PruebaHecha): { titulo: string; texto: string }[] {
	if (resultado.tipo !== 'Falla') return [];
	const { obtenido, esperado } = resultado;
	if (distinto === 'Salida') {
		return [
			{ titulo: 'Ha escrito:', texto: obtenido },
			{ titulo: 'Tenía que escribir:', texto: esperado }
		];
	}
	// Lo que tenía que decir y el código de salida ya van en la explicación.
	return distinto === 'Errores' ? [{ titulo: 'Por la salida de error ha escrito:', texto: obtenido }] : [];
}

/**
 * Las que fallan, primero; y las que fallan por lo mismo, seguidas: el motivo se dice una vez. Solo se juntan los
 * pánicos y lo que escribe un programa: dos comparaciones que dan lo mismo pueden venir de sitios distintos.
 */
export function enOrden(pruebas: readonly PruebaHecha[]): { prueba: PruebaHecha; repetida: boolean }[] {
	const grupos = new Map<unknown, PruebaHecha[]>();
	for (const p of pruebas.filter((p) => !pasa(p))) {
		const igual = p.resultado.tipo === 'Panico' || p.distinto === 'Salida';
		const motivo = igual ? JSON.stringify([p.explicacion, salidasDe(p)]) : p;
		grupos.set(motivo, [...(grupos.get(motivo) ?? []), p]);
	}
	return [
		...[...grupos.values()].flatMap((g) => g.map((prueba, i) => ({ prueba, repetida: i > 0 }))),
		...pruebas.filter(pasa).map((prueba) => ({ prueba, repetida: false }))
	];
}

/** «2 de 4 pruebas pasan.» */
export function resumenDePruebas(informe: Corte, propias: readonly PropiaHecha[], que: string): string {
	const corte = sinCompilar(informe, que);
	if (corte) return corte;
	if (propias.length === 0) return 'No hay ninguna prueba: una prueba es una función con `#[test]` delante.';
	return cuantasPasan(propias);
}

function cuantasPasan(pruebas: readonly { resultado: { tipo: string } }[]): string {
	const bien = pruebas.filter(pasa).length;
	if (bien === pruebas.length) {
		return bien === 1 ? 'La prueba pasa.' : `Las ${bien} pruebas pasan.`;
	}
	return `${bien} de ${cuantos(pruebas.length, 'prueba pasa', 'pruebas pasan')}.`;
}

/** El de «Medir el proyecto». */
export const resumenDeMedir = (informe: InformeProyecto, rubrica?: Rubrica): string =>
	sinCompilar(informe, 'Tu proyecto') ??
	(rubrica?.orfebre
		? 'Medido: pan de oro en los cinco criterios.'
		: 'Medido. Debajo está cada criterio, con lo que pide el metal siguiente.');

/** El de «Compilar y probar» un reto. */
export function resumenDelReto(informe: InformeReto): string {
	const corte = sinCompilar(informe, 'Tu código');
	if (corte) return corte;
	if (informe.superado) return 'Conforme. Doy fe.';
	if (informe.atraco?.alarma) return `Salta la alarma en el intento ${informe.atraco.alarma.turno}.`;
	const pruebas = [...informe.pruebas, ...informe.propias];
	const falla = informe.pruebas.find((p) => !pasa(p));
	if (falla) return `${cuantasPasan(pruebas)} Falla «${falla.nombre}».`;
	const coladas = informe.chapuzas.filter((c) => !c.descubierta).length;
	if (coladas === 0 || !pruebas.every(pasa)) return cuantasPasan(pruebas);
	const todas = informe.chapuzas.length;
	const cuales = todas === 1 ? 'la chapuza' : `${coladas} de las ${todas} chapuzas`;
	return `${cuantasPasan(pruebas).slice(0, -1)}, pero se ${coladas === 1 ? 'cuela' : 'cuelan'} ${cuales}.`;
}

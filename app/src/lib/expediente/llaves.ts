// Lo que se dice de cada llave en el llavero (P16, plan 4.9.1). La talla dice cuánto se domina un concepto y el
// óxido, si toca repasarlo: son dos cosas distintas, y se cuentan por separado.
import { fechaDelDia } from '#lib/nucleo/reloj.ts';
import type { Desenlace, TipoReto, VistaLlave } from '#lib/nucleo/motor.ts';
import { cuandoVuelve } from '#lib/ronda/rondas.ts';
import { comoEstaLaLlave, cuantos } from '#lib/textos.ts';

export type Filtro = 'todas' | 'repaso' | 'pulir' | 'bruto';

export const FILTROS: Record<Filtro, string> = {
	todas: 'Todas',
	repaso: 'Piden repaso',
	pulir: 'Por pulir',
	bruto: 'En bruto'
};

export const TIPOS: Record<TipoReto, string> = {
	opcion_multiple: 'Opción múltiple',
	predecir_salida: '¿Qué imprime?',
	compila: '¿Compila?',
	rellenar_hueco: 'Rellenar el hueco',
	ordenar_lineas: 'Ordenar las líneas',
	arreglar_error: 'Arreglar el error',
	elegir_tipo: 'Elegir el tipo',
	encontrar_bug: 'Encontrar el fallo',
	completar_match: 'Completar el match',
	traza: 'La traza',
	leer_ficha: 'Leer la ficha del Escribano',
	senalar: 'Señalar',
	escribir_codigo: 'Escribir código'
};

const DESENLACES: Record<Desenlace, string> = {
	limpio: 'acierto limpio',
	con_dudas: 'acierto con dudas',
	con_estetoscopio: 'acierto con estetoscopio',
	con_rayos_x: 'acierto con rayos X',
	con_chuleta: 'acierto con chuleta',
	tras_fallo: 'acierto después de un fallo',
	tras_no_lo_se: 'acierto después de mirarlo',
	fallo: 'fallo',
	no_lo_se: '«No lo sé todavía»'
};

const DIA_Y_MES = new Intl.DateTimeFormat('es-ES', { day: 'numeric', month: 'long' });
const FECHA = new Intl.DateTimeFormat('es-ES', { day: 'numeric', month: 'long', year: 'numeric' });

/** «3 de enero». */
export const diaYMes = (dia: number): string => DIA_Y_MES.format(fechaDelDia(dia));

/** «14 de diciembre de 2026». */
export const fecha = (dia: number): string => FECHA.format(fechaDelDia(dia));

/** Está pulida ahora: también lo está la consolidada. */
export const brilla = ({ talla }: Pick<VistaLlave, 'talla'>): boolean =>
	talla === 'pulida' || talla === 'consolidada';

/** Toca hoy, o tocaba hace días. */
export const pideRepaso = ({ proximo_repaso }: VistaLlave, hoy: number): boolean =>
	proximo_repaso !== null && proximo_repaso <= hoy;

export function pasa(llave: VistaLlave, filtro: Filtro, hoy: number): boolean {
	switch (filtro) {
		case 'todas':
			return true;
		case 'repaso':
			return pideRepaso(llave, hoy);
		case 'pulir':
			return llave.talla === 'tallada';
		case 'bruto':
			return llave.talla === 'en_bruto';
	}
}

/** El óxido en dos palabras, para debajo de la llave. `undefined` si está limpia y no toca. */
export function oxidoCorto(llave: VistaLlave, hoy: number): string | undefined {
	switch (llave.oxido) {
		case 'leve':
			return 'empieza a oxidarse';
		case 'medio':
			return 'oxidada';
		case 'fuerte':
			return 'muy oxidada';
		case 'ninguno':
			return pideRepaso(llave, hoy) ? 'toca hoy' : undefined;
	}
}

/** «tallada, 2 de 3 dientes, oxidada»: todo lo que se ve en el dibujo. */
export function enPocasPalabras(llave: VistaLlave, hoy: number): string {
	const partes = [comoEstaLaLlave(llave.talla, llave.dientes), oxidoCorto(llave, hoy)];
	if (llave.pulida_el !== null && !brilla(llave)) partes.push('estuvo pulida');
	return partes.filter(Boolean).join(', ');
}

/** Cuánto se domina y cuándo vuelve, en frases sin el punto final. */
export function talla(llave: VistaLlave, hoy: number): string[] {
	const vuelve = llave.proximo_repaso ?? 0;
	const repaso = vuelve > hoy ? `Repaso ${cuandoVuelve(vuelve, hoy)}` : undefined;
	const frases = (() => {
		switch (llave.talla) {
			case 'en_bruto':
				return llave.historial.length > 0
					? ['En bruto. Su primer diente sale con el primer acierto']
					: ['En bruto. Aún no la has trabajado'];
			case 'tallada':
				return llave.dientes < 3
					? [`Tallada: ${llave.dientes} de 3 dientes`]
					: ['Tallada: 3 de 3 dientes', paraPulirla(llave)];
			case 'pulida':
				return ['Pulida'];
			case 'consolidada':
				return ['Consolidada'];
		}
	})();
	return llave.talla !== 'en_bruto' && repaso ? [...frases, repaso] : frases;
}

/** Lo que falta: aciertos limpios en dos tipos de reto y en dos días (canon K66). */
function paraPulirla({ tipos_limpios, dias_limpios }: VistaLlave): string {
	const otroTipo = tipos_limpios.length < 2;
	const otroDia = dias_limpios < 2;
	if (otroTipo && otroDia) return 'Para pulirla, acierta con otro tipo de reto otro día';
	if (otroTipo) return 'Para pulirla, acierta con otro tipo de reto';
	if (otroDia) return 'Para pulirla, acierta otro día';
	return 'Para pulirla, acierta en su próximo repaso';
}

/** Desde cuándo pide repaso. */
export function oxido(llave: VistaLlave, hoy: number): string | undefined {
	const hace = `tocaba hace ${cuantos(hoy - (llave.proximo_repaso ?? hoy), 'día', 'días')}`;
	switch (llave.oxido) {
		case 'leve':
			return `Empieza a oxidarse: ${hace}`;
		case 'medio':
			return `Oxidada: ${hace}`;
		case 'fuerte':
			return `Muy oxidada: ${hace}. Un repaso la deja como nueva`;
		case 'ninguno':
			return pideRepaso(llave, hoy) ? 'Toca hoy' : undefined;
	}
}

export function limpios({ tipos_limpios, dias_limpios }: VistaLlave): string {
	const tipos = tipos_limpios.length;
	if (tipos === 0) return 'Todavía sin aciertos limpios';
	return `Aciertos limpios en ${cuantos(tipos, 'tipo', 'tipos')} de reto y en ${cuantos(dias_limpios, 'día', 'días')}`;
}

/** «12 de diciembre, acierto limpio», del más reciente al más antiguo. */
export const historial = ({ historial }: VistaLlave): string[] =>
	historial.map(({ dia, como }) => `${diaYMes(dia)}, ${DESENLACES[como]}`).reverse();

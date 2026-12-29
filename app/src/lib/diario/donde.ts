// El número que tiene cada pantalla en el plan (4.2): con él se dice dónde ha salido un error.

/** Por la última parte fija de su ruta: en `/(juego)/distrito/[id]/plan`, `plan`. */
const PANTALLAS: Record<string, string> = {
	'': 'P01',
	partidas: 'P02',
	bienvenida: 'P03',
	plano: 'P05',
	distrito: 'P06',
	plan: 'P07',
	rueda: 'P08',
	contrarreloj: 'P08',
	practica: 'P08',
	'golpe-del-dia': 'P08',
	prueba: 'P08',
	examen: 'P08',
	revision: 'P08',
	lamina: 'P12',
	resumen: 'P14',
	llavero: 'P16',
	repaso: 'P17',
	insignias: 'P18',
	expediente: 'P19',
	diario: 'P19',
	cuaderno: 'P20',
	ajustes: 'P22',
	creditos: 'P24',
	taller: 'P25',
	preparar: 'P25',
	etapa: 'P25',
	escritorio: 'P33',
	mercado: 'P34',
	trastienda: 'P35',
	clasico: 'P36',
	privacidad: 'P37',
	enviados: 'P38'
};

/** `ruta`: la de SvelteKit, sin lo que haya en la dirección. Las que no existen no tienen: son la de los errores. */
export function pantallaDe(ruta: string | null | undefined): string {
	if (ruta === null || ruta === undefined) return 'P28';
	const fijas = ruta.split('/').filter((parte) => parte && !/^[([]/.test(parte));
	const ultima = fijas.at(-1) ?? '';
	// Los dos resúmenes se llaman igual: el de una caja y el de su distrito.
	if (ultima === 'resumen' && !fijas.includes('caja')) return 'P15';
	return PANTALLAS[ultima] ?? 'P28';
}

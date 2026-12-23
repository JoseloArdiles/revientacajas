// Las insignias en palabras (P18, plan 4.9.3 y 5.6.4): cómo se agrupan en el estuche, qué dice cada metal y qué
// falta para conseguirlas.
import type { NombreIcono } from '#lib/interfaz/iconos.ts';
import type { CategoriaLogro, Metal, VistaInsignia } from '#lib/nucleo/motor.ts';
import { cuantos, frases, sinMarcas } from '#lib/textos.ts';

/** Los apartados del estuche, en su orden (canon K107). */
export const APARTADOS: { categoria: CategoriaLogro; nombre: string }[] = [
	{ categoria: 'distritos', nombre: 'Del golpe' },
	{ categoria: 'habitos', nombre: 'De oficio' },
	{ categoria: 'maestria', nombre: 'De maestría' },
	{ categoria: 'perseverancia', nombre: 'De aguante' },
	{ categoria: 'exploracion', nombre: 'De calle' },
	{ categoria: 'curiosidad', nombre: 'De mirón' },
	{ categoria: 'coleccionismo', nombre: 'De colección' },
	{ categoria: 'secretos', nombre: 'Secretos' }
];

export const METALES: Record<Metal, string> = {
	hierro: 'Hierro',
	laton: 'Latón',
	plata: 'Plata',
	pan_de_oro: 'Pan de oro'
};

/** Para qué es cada metal: dice su papel, no cuánta gente la tiene (canon K112). */
const PAPELES: Record<Metal, string> = {
	hierro: 'primeros pasos y hábitos',
	laton: 'distritos y hábitos sostenidos',
	plata: 'maestría',
	pan_de_oro: 'las que guardan un secreto'
};

export const metalYPapel = (metal: Metal): string => `${METALES[metal]}: ${PAPELES[metal]}`;

/** El dibujo del centro, mientras cada una no tenga el suyo (ART-I01). */
const EMBLEMAS: Record<CategoriaLogro, NombreIcono> = {
	distritos: 'dial',
	habitos: 'ojo',
	maestria: 'llave',
	perseverancia: 'manivela',
	exploracion: 'tranvia',
	curiosidad: 'lupa',
	coleccionismo: 'llavero',
	secretos: 'candado'
};
const PROPIOS: Partial<Record<string, NombreIcono>> = {
	ya_eres_de_la_banda: 'tranvia',
	lacre_y_bisagra: 'archivo',
	ojo_de_tasador: 'moneda',
	con_su_permiso: 'insignia',
	raton_de_biblioteca: 'libro',
	el_libro_entero: 'libro',
	primera_vuelta_de_manivela: 'manivela',
	mecanico_de_laminas: 'engranaje',
	marcha_atras: 'principio',
	hilo_de_laton: 'ondas',
	telegrama_devuelto: 'campana',
	pase_de_visita: 'ojo',
	una_llave_un_dueno: 'llave'
};

export const emblema = ({ id, categoria }: Pick<VistaInsignia, 'id' | 'categoria'>): NombreIcono =>
	PROPIOS[id] ?? EMBLEMAS[categoria];

/** «Llevas 6 de 10. Te faltan 4.» */
export function cuantoFalta({ progreso }: VistaInsignia): string | undefined {
	if (!progreso) return undefined;
	const faltan = progreso.total - progreso.cuantas;
	return `Llevas ${progreso.cuantas} de ${progreso.total}. ${faltan === 1 ? 'Te falta 1' : `Te faltan ${faltan}`}.`;
}

/** Lo que va debajo de su nombre: el metal si se tiene y, si no, cuánto se lleva. */
export function pie({ metal, texto, conseguida, progreso }: VistaInsignia): string {
	if (conseguida !== null) return METALES[metal].toLocaleLowerCase('es');
	if (progreso) return `${progreso.cuantas} de ${progreso.total}`;
	return texto ? 'por conseguir' : 'sigue jugando';
}

/**
 * Lo que se ve en el estuche, para quien no lo ve: «Manos limpias, plata, conseguida». Empieza por lo que está
 * escrito y en el mismo orden: así también la encuentra quien maneja el ordenador con la voz.
 */
export function enPalabras(insignia: VistaInsignia, nueva = false): string {
	const { metal, texto, conseguida } = insignia;
	if (!texto) return `Secreta, ${pie(insignia)}`;
	if (conseguida !== null) return `${texto.nombre}, ${pie(insignia)}, ${nueva ? 'nueva, ' : ''}conseguida`;
	return `${texto.nombre}, ${pie(insignia)}, ${METALES[metal].toLocaleLowerCase('es')}: ${sinMarcas(texto.descripcion)}`;
}

export const enElEstuche = (conseguidas: number, total: number): string =>
	frases(`${conseguidas} de ${cuantos(total, 'insignia', 'insignias')} en el estuche`);

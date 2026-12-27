// Las insignias en palabras (P18, plan 4.9.3 y 5.6.4): cómo se agrupan en el estuche, qué dice cada metal y qué
// falta para conseguirlas.
import type { NombreIcono } from '#lib/interfaz/iconos.ts';
import type { CategoriaLogro, Metal, VistaInsignia } from '#lib/nucleo/motor.ts';
import { enLaParada } from '#lib/ronda/rondas.ts';
import { cuantos, frases, minuscula, sinMarcas } from '#lib/textos.ts';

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

/** El icono de las que todavía no tengan su dibujo en `emblemas.ts`: el de su apartado. */
const GENERICOS: Record<CategoriaLogro, NombreIcono> = {
	distritos: 'dial',
	habitos: 'ojo',
	maestria: 'llave',
	perseverancia: 'manivela',
	exploracion: 'tranvia',
	curiosidad: 'lupa',
	coleccionismo: 'llavero',
	secretos: 'candado'
};

export const generico = (categoria: CategoriaLogro): NombreIcono => GENERICOS[categoria];

/**
 * Después del final, cada secreta da una pista de una línea (plan 3.10.1): dónde mirar, nunca qué se encuentra. No
 * cuentan nada de la historia.
 */
export const PISTAS_DE_LAS_SECRETAS: Record<string, string> = {
	leer_el_plano: 'Los planes del Jefe guardan seis detalles para quien lee despacio. Se buscan antes del final.',
	me_debes_un_cafe: 'En la Jefatura hay una luz encendida de noche. Pasa a saludar.',
	vuelta_al_cero: 'El dial de la portada se puede tocar. Insiste siempre en el mismo número.',
	un_cangrejo_conocido: 'Ferro no es el único de su familia. Mira bien en La Conservera.',
	herrumbre: 'Reme sabe de dónde viene el nombre de la ciudad. Solo hay que preguntárselo.',
	el_palanca_ensaya: 'En La Maqueta, el Palanca practica algo a solas. Le vendría bien compañía.',
	la_ultima_pagina: 'En el taller de Ferrán hay un libro abierto. Léelo hasta el final.'
};

/** Lo que se dice de una secreta sin conseguir. */
export const loDeUnaSecreta = (id: string, trasElFinal: boolean): string =>
	(trasElFinal && PISTAS_DE_LAS_SECRETAS[id]) || 'Insignia secreta: sigue jugando.';

/** «Conseguida en el Puerto, el 14 de diciembre de 2026.» Sin el lugar, si no se estaba en ninguna parada. */
export const dondeYCuando = (parada: string | undefined, cuando: string): string =>
	`Conseguida ${parada ? `${minuscula(enLaParada(parada))}, ` : ''}el ${cuando}.`;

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

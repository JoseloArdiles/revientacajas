// Lo que se puede elegir de quien juega: se pregunta antes de subir al tren y se cambia en Ajustes, Tu perfil.
import type { AjustesDeJuego, Perfil } from '#lib/nucleo/motor.ts';

/** Las letras que caben en el alias. */
export const LETRAS = 20;
/** Cómo se llama quien no elige nombre. */
export const SIN_NOMBRE = 'Gato';

/** Lo que se guarda, el nombre y un saludo de ejemplo. */
export const TRATOS: [Perfil['trato'], string, string][] = [
	['neutro', 'Sin género', 'Te esperan en el Puerto'],
	['femenino', 'En femenino', 'Bienvenida'],
	['masculino', 'En masculino', 'Bienvenido']
];

export const DIFICULTADES: [AjustesDeJuego['dificultad'], string, string][] = [
	['aprendiz', 'Aprendiz', 'pistas más baratas y alarmas que avisan sin costar nada.'],
	['oficial', 'Oficial', 'el equilibrio con el que está pensado el juego.'],
	['maestro', 'Maestro', 'pistas más caras, sin lámina durante el reto y más botín.']
];

export const PANUELOS: Record<Perfil['panuelo'], [string, string]> = {
	panuelo_laton: ['Latón', 'var(--laton)'],
	panuelo_granate: ['Granate', 'var(--granate)'],
	panuelo_azul_telegrafo: ['Azul telégrafo', '#3b6ea5'],
	panuelo_cardenillo: ['Cardenillo', 'var(--cardenillo)']
};

export const SILUETAS: Perfil['silueta'][] = ['a', 'b', 'c'];

export const POR_DEFECTO: Perfil = {
	alias: SIN_NOMBRE,
	trato: 'neutro',
	silueta: 'a',
	panuelo: 'panuelo_laton'
};

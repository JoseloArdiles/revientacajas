// Quién habla: el nombre que se escribe y el color de su bocadillo. El color es solo un adorno: al lado está
// siempre el nombre.
import type { Personaje } from '#lib/nucleo/motor.ts';

export const PERSONAJES: Record<Personaje, { nombre: string; color: string }> = {
	Jefe: { nombre: 'El Jefe', color: 'var(--laton)' },
	Reme: { nombre: 'Reme', color: 'var(--cardenillo)' },
	Tuerto: { nombre: 'El Tuerto', color: 'var(--borde)' },
	Palanca: { nombre: 'El Palanca', color: 'var(--herrumbre)' },
	Montero: { nombre: 'La inspectora Montero', color: 'var(--luz-sodio)' },
	Escribano: { nombre: 'El Escribano', color: 'var(--pan-de-oro)' }
};

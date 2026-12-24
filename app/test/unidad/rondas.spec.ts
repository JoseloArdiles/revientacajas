// Los textos y las reglas de las rondas que no necesitan pantalla.
import { expect, test } from '@playwright/test';
import { cuandoVuelve, deLaParada, origenDeLaRueda } from '../../src/lib/ronda/rondas.ts';

type Cerradura = Parameters<typeof origenDeLaRueda>[1];
type Indice = NonNullable<Parameters<typeof origenDeLaRueda>[2]>;

/** Una rueda del reto `id` que viene de la parada `viene_de`: lo que mira la etiqueta, y nada más. */
const rueda = (id: string, viene_de: number | null) => ({ tipo: 'Ruedas', reto: { id }, viene_de }) as unknown as Cerradura;

const indice = {
	distritos: [
		{ parada: 4, nombre: 'Cocheras del Tranvía' },
		{ parada: 5, nombre: 'El Puerto' }
	],
	rarezas: ['R05.99']
} as unknown as Indice;

test('de qué parada viene una rueda, con su artículo', () => {
	expect(deLaParada('El Puerto')).toBe('Del Puerto');
	expect(deLaParada('La Jefatura')).toBe('De la Jefatura');
	expect(deLaParada('Estación del Norte')).toBe('De la Estación del Norte');
	expect(deLaParada('Cocheras del Tranvía')).toBe('De las Cocheras del Tranvía');
	expect(deLaParada('Barrio de los Casilleros')).toBe('Del Barrio de los Casilleros');
	expect(deLaParada('Correos y Telégrafos')).toBe('De Correos y Telégrafos');
});

test('en una caja se anuncian las ruedas de otras paradas, y solo esas', () => {
	expect(origenDeLaRueda(null, rueda('R05.1', 5), indice)).toBe('Del Puerto');
	expect(origenDeLaRueda(null, rueda('R06.1', null), indice)).toBeUndefined();
	// Las rarezas son del golpe del día.
	expect(origenDeLaRueda(null, rueda('R05.99', 5), indice)).toBe('Del Puerto');
});

test('en el golpe del día se dice siempre; en el repaso, nunca', () => {
	const golpe = { tipo: 'GolpeDelDia' } as Parameters<typeof origenDeLaRueda>[0];
	expect(origenDeLaRueda(golpe, rueda('R04.1', 4), indice)).toBe('De las Cocheras del Tranvía');
	expect(origenDeLaRueda(golpe, rueda('R05.99', 5), indice)).toBe('Rareza del Escribano');
	const repaso = { tipo: 'Repaso', filtro: { tipo: 'Todo' } } as Parameters<typeof origenDeLaRueda>[0];
	expect(origenDeLaRueda(repaso, rueda('R04.1', 4), indice)).toBeUndefined();
});

test('cuándo vuelve una llave', () => {
	expect(cuandoVuelve(10, 10)).toBe('hoy');
	expect(cuandoVuelve(9, 10)).toBe('hoy');
	expect(cuandoVuelve(11, 10)).toBe('mañana');
	expect(cuandoVuelve(19, 10)).toBe('dentro de 9 días');
});

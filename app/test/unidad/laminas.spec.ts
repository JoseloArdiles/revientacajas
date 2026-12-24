// Lo que la interfaz calcula de una lámina (`visual/lamina.ts`). La memoria la lleva el motor de Rust.
import { expect, test } from '@playwright/test';
import { cintasAbiertas, type CintaContada } from '../../src/lib/visual/lamina.ts';

test('mientras se piensa, una cinta no dice hasta dónde llega', () => {
	const cintas: CintaContada[] = [
		{ id: 'a', clase: 'dueno', variable: 'plano', desde: 2, hasta: 7, movido: 6, texto: 'dueño, de la línea 2 a la 7' },
		{ id: 'b', clase: 'visita', variable: 'ojo', desde: 3, hasta: 6, sobresale: 5, texto: 'pase de visita' },
		{ id: 'c', clase: 'obra', variable: 'lapiz', desde: 5, hasta: 5, texto: 'pase de obra' }
	];
	const vistas = cintasAbiertas(cintas, 3);
	// La del lápiz empieza más abajo: todavía no existe.
	expect(vistas.map((c) => [c.variable, c.hasta, c.abierta])).toEqual([
		['plano', 3, true],
		['ojo', 3, true]
	]);
	expect(vistas.map((c) => c.texto)).toEqual([
		'dueño, desde la línea 2. ¿Hasta dónde llega?',
		'pase de visita, desde la línea 3. ¿Hasta dónde llega?'
	]);
	// Ni que va a entregar la llave, ni que lo que mira deja de existir.
	expect(vistas.some((c) => c.movido || c.sobresale)).toBe(false);
	expect(cintasAbiertas(cintas, 6)[0]?.movido).toBe(6);
});

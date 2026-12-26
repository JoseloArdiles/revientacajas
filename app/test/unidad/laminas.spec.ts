// Lo que la interfaz calcula de una lámina (`visual/lamina.ts`). La memoria la lleva el motor de Rust.
import { expect, test } from '@playwright/test';
import type { GuionResuelto } from '../../src/lib/nucleo/laminas.ts';
import { cintasAbiertas, cintasDe, type CintaContada } from '../../src/lib/visual/lamina.ts';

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

test("un hilo `'a` ata la cinta de lo que sale a las de los dos dueños", () => {
	const dueno = { movido: null };
	const cintas = cintasDe({
		codigo: 'x\n'.repeat(13),
		duenos: [
			{ ...dueno, casillero: 'c1', variable: 'plano', desde: 6, hasta: null },
			{ ...dueno, casillero: 'c2', variable: 'rumor', desde: 9, hasta: 11 },
			// El casillero que guarda un pase no lleva cinta de dueño: ya tiene la de su pase.
			{ ...dueno, casillero: 'c3', variable: 'elegido', desde: 7, hasta: null }
		],
		cintas: [
			// Un parámetro que se llama como el dueño no le quita su cinta.
			{ pase: 'p1', variable: 'rumor', titular: 'c4', tipo: 'visita', desde: 10, hasta: 10 },
			{ pase: 'p2', variable: 'elegido', titular: 'c3', tipo: 'visita', desde: 10, hasta: 12, sobresale: 11, hilo: "'a", atado: ['c1', 'c2'] }
		]
	} as unknown as GuionResuelto);
	expect(cintas.map((c) => c.variable)).toEqual(['plano', 'rumor', 'rumor', 'elegido']);
	const [, , suelta, atada] = cintas;
	expect(suelta?.atadas).toBeUndefined();
	// Puede llegar hasta donde llegue la más corta de las dos.
	expect(atada).toMatchObject({ atadas: ['c1', 'c2'], tope: 11 });
	expect(atada?.texto).toBe(
		"pase de visita, de la línea 10 a la 12, atado con 'a a plano y rumor: no puede pasar de la 11. Desde la 11, lo que mira ya no existe"
	);
	// Mientras se piensa se ve el hilo, que está en la firma, pero no el tope.
	const pensando = cintasAbiertas(cintas, 10).at(-1);
	expect(pensando?.tope).toBeUndefined();
	expect(pensando?.texto).toBe("pase de visita, desde la línea 10, atado con 'a a plano y rumor. ¿Hasta dónde llega?");
});

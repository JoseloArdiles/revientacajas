// La aguja del dial de la portada (`lib/plano/aguja.ts`, plan 4.4.1): adónde apunta y cuántas marcas salta.
import { expect, test } from '@playwright/test';
import { DIENTE, haciaDonde, saltos } from '../../src/lib/plano/aguja.ts';

const caja = (left: number, top: number) => ({ left, top, right: left + 400, bottom: top + 60 });

test('apunta al punto más cercano de la opción, de marca en marca', () => {
	const centro = [800, 400] as const;
	// Un menú a la izquierda: enfrente, arriba y abajo.
	expect(haciaDonde(centro, caja(100, 370))).toBeCloseTo(-90);
	const arriba = haciaDonde(centro, caja(100, 40));
	const abajo = haciaDonde(centro, caja(100, 700));
	expect(arriba).toBeGreaterThan(-90);
	expect(arriba).toBeLessThan(0);
	expect(abajo).toBeLessThan(-90);
	expect(abajo).toBeGreaterThan(-180);
	for (const angulo of [arriba, abajo]) expect(Math.abs(angulo / DIENTE - Math.round(angulo / DIENTE))).toBeLessThan(1e-9);
	// Con el dial debajo de la opción, hacia arriba.
	expect(haciaDonde([300, 400], caja(100, 40))).toBe(0);
});

test('un salto por cada marca, y al menos uno si se mueve', () => {
	expect(saltos(-90, -90)).toBe(0);
	expect(saltos(-90, -90 + DIENTE * 5)).toBe(5);
	expect(saltos(-66, -66.5)).toBe(1);
});

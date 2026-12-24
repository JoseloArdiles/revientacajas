// Cómo se pintan los cosméticos (`lib/coleccion/pinturas.ts`), contra los que hay en el contenido.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import {
	ESMALTE_DE_SERIE,
	ESMALTES,
	TELAS
} from '../../src/lib/coleccion/pinturas.ts';

const cosmeticos = readFileSync(new URL('../../../contenido/cosmeticos.toml', import.meta.url), 'utf8');
const deLaCategoria = (cual: string) =>
	cosmeticos
		.split('[[cosmetico]]')
		.filter((c) => c.includes(`categoria = "${cual}"`))
		.map((c) => /^id = "(\w+)"$/m.exec(c)![1]!);

test('cada esmalte y cada pañuelo del catálogo tiene su pintura, y no sobra ninguna', () => {
	expect(Object.keys(ESMALTES).sort()).toEqual(deLaCategoria('esmalte_dial').sort());
	expect(Object.keys(TELAS).sort()).toEqual(deLaCategoria('panuelo').sort());
	expect(ESMALTES).toHaveProperty(ESMALTE_DE_SERIE);
});

test('no hay dos iguales: lo que se compra se distingue de lo demás', () => {
	for (const pinturas of [ESMALTES, TELAS]) {
		const distintas = new Set(Object.values(pinturas).map((p) => JSON.stringify(p)));
		expect(distintas.size).toBe(Object.keys(pinturas).length);
	}
});

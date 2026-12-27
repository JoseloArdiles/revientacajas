// Los tipos de reto que casi no salen en las primeras paradas: encontrar el fallo (T08) y completar el `match`
// (T09). El `match` llega en la parada 8, así que aquí se mete un reto de ejemplo en el contenido de otra.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador } from './jugador.ts';
import { quieta, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

const probar = (page: Page) => page.getByRole('button', { name: 'Probar combinación' }).click();
const linea = (page: Page, n: number) => page.getByLabel(`Línea ${n}`, { exact: true });

async function sinFallosDeAccesibilidad(page: Page) {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(', ')}`)).toEqual([]);
}

test('encontrar el fallo: primero la línea, después el arreglo', async ({ page }) => {
	await abrirReto(page, 'R04.52');
	const respuesta = page.locator('.respuesta');
	await expect(respuesta).toContainText('Debería imprimir');
	await expect(respuesta).toContainText('Pero imprime');

	// Sin nada, dice qué falta y lleva hasta ahí.
	await probar(page);
	await expect(page.getByText('Toca en el código la línea que falla antes de probar')).toBeVisible();
	await expect(linea(page, 1)).toBeFocused();

	await linea(page, 4).check();
	const arreglo = page.getByLabel('2. El arreglo. Cambia lo que haga falta en la línea 4:');
	await expect(arreglo).toHaveValue('for i in 1..3 {');
	await probar(page);
	await expect(page.getByText('Cambia la línea 4 antes de probar')).toBeVisible();
	await expect(arreglo).toBeFocused();

	// Al mirar otra línea y volver, lo escrito sigue ahí.
	await arreglo.fill('for i in 0..3 {');
	await linea(page, 5).check();
	await linea(page, 4).check();
	await expect(arreglo).toHaveValue('for i in 0..3 {');
	await sinFallosDeAccesibilidad(page);
	await probar(page);
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
	await expect(page.locator('.codigo li.buena')).toHaveAttribute('data-linea', '4');
	await page.getByText('Otros arreglos que valen').click();
	await expect(page.locator('.otra')).toContainText('Línea 4: for i in 0..botines.len() {');
});

test('encontrar el fallo: un arreglo que hace caer el programa se explica con lo que pasa', async ({ page }) => {
	await abrirReto(page, 'R04.52');
	await linea(page, 4).check();
	await page.locator('.respuesta input[type="text"]').fill('for i in 1..=3 {');
	await probar(page);
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	const resultado = page.locator('section.resultado');
	await expect(resultado).toContainText('Lo que pasa con tu cambio');
	await expect(resultado).toContainText('index out of bounds: the len is 3 but the index is 3');
	await sinFallosDeAccesibilidad(page);

	// La línea que tienta dice por qué no era.
	await abrirReto(page, 'R04.52');
	await linea(page, 5).check();
	await page.locator('.respuesta input[type="text"]').fill('total += botines[i - 1];');
	await probar(page);
	await expect(page.locator('section.resultado')).toContainText('La suma está bien escrita');
});

test('encontrar el fallo: Jugador también sabe', async ({ page }) => {
	const jugador = new Jugador(page, 4);
	await abrirReto(page, 'R04.52');
	await jugador.contestar(true);
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
	await abrirReto(page, 'R04.52');
	await jugador.contestar(false);
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
});

const PROGRAMA = `enum Ficha {
    Roja,
    Negra,
    Verde(u32),
}

fn premio(ficha: Ficha) -> u32 {
    match ficha {
        Ficha::Roja => 2,
        Ficha::Negra => 2,
         => cantidad,
    }
}

fn main() {
    let jugadas = [Ficha::Roja, Ficha::Verde(36), Ficha::Negra];
    for ficha in jugadas {
        println!("{}", premio(ficha));
    }
}
`;
const E0425 = {
	codigo: 'E0425',
	linea: 11,
	texto:
		'error[E0425]: cannot find value `cantidad` in this scope\n  --> src/main.rs:11:14\n   |\n11 |         _ => cantidad,\n   |              ^^^^^^^^ not found in this scope',
	partes: []
};
/** El ejemplo del plan (6.7.6): R09.51, «La rampa de la ficha verde». */
const RAMPA = {
	id: 'R04.98',
	titulo: 'La rampa de la ficha verde',
	enunciado: 'Falta una rampa en la mesa de la ruleta. Elige el patrón para que cada ficha caiga en su sitio:',
	codigo: {
		texto: PROGRAMA,
		marcas: [{ id: 'verde', desde: PROGRAMA.indexOf(' => cantidad'), hasta: PROGRAMA.indexOf(' => cantidad') }]
	},
	dictamen: { tipo: 'Compila', salida: '2\n36\n2\n' },
	explicacion:
		'`Ficha::Verde(cantidad)` deja caer por esa rampa solo las fichas verdes y saca el número de dentro.',
	cuerpo: {
		CompletarMatch: {
			modo: 'Elegir',
			paleta: ['Ficha::Verde(cantidad)', '_'],
			fichas: [
				{ valor: '_', comentario: 'El cajón de restos `_` recoge la ficha, pero no le pone nombre a nada.' }
			],
			combinaciones: [
				{ valor: [0], correcta: true, dictamen: { tipo: 'Compila', salida: '2\n36\n2\n' } },
				{ valor: [1], dictamen: { tipo: 'NoCompila', errores: [E0425] } }
			]
		}
	}
};

/** Añade a la parada 4 el reto del `match` y otro de encontrar el fallo en el que se elige. */
async function conEjemplos(page: Page) {
	await page.route('**/contenido/distritos/04-*.json', async (ruta) => {
		const respuesta = await ruta.fetch();
		const distrito = (await respuesta.json()) as { retos: { id: string; cuerpo: object }[] };
		const base = distrito.retos.find((r) => r.id === 'R04.52');
		// La caja blindada viene en un archivo aparte, sin ese reto.
		if (!base) return ruta.fulfill({ response: respuesta });
		const bug = (base.cuerpo as { EncontrarBug: object }).EncontrarBug;
		distrito.retos.push(
			{ ...base, ...RAMPA },
			{ ...base, id: 'R04.99', cuerpo: { EncontrarBug: { ...bug, modo: 'Elegir' } } }
		);
		await ruta.fulfill({ response: respuesta, json: distrito });
	});
}

test('completar el match: con patrones que se pulsan', async ({ page }) => {
	await conEjemplos(page);
	await abrirReto(page, 'R04.98');
	const patrones = page.getByRole('group', { name: 'Patrones' });
	const brazo = page.getByLabel('Brazo 1 de 1, línea 11');
	await expect(brazo).toHaveValue('');
	await patrones.getByRole('button', { name: '_', exact: true }).click();
	await expect(brazo).toHaveValue('_');
	await sinFallosDeAccesibilidad(page);
	await probar(page);
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	const resultado = page.locator('section.resultado');
	await expect(resultado).toContainText('no le pone nombre a nada');
	await expect(resultado).toContainText('Artículo E0425');
	await expect(page.locator('.codigo li.error')).toHaveAttribute('data-linea', '11');

	await abrirReto(page, 'R04.98');
	await patrones.getByRole('button', { name: 'Ficha::Verde(cantidad)' }).click();
	await probar(page);
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
	await expect(resultado.locator('h3', { hasText: 'La respuesta' }).locator('+ p')).toHaveText(
		'Ficha::Verde(cantidad)'
	);
	// El programa que se lleva al Playground va ya completo.
	const enlace = await resultado.getByRole('link', { name: /Playground/ }).getAttribute('href');
	expect(new URL(enlace!).searchParams.get('code')).toContain('Ficha::Verde(cantidad) => cantidad,');
});

test('encontrar el fallo: eligiendo el arreglo, que no sale hasta tocar la línea', async ({ page }) => {
	await conEjemplos(page);
	await abrirReto(page, 'R04.99');
	const opciones = page.getByRole('radiogroup', { name: 'Tu arreglo' }).or(
		page.getByRole('group', { name: 'Tu arreglo' })
	);
	await expect(opciones).toHaveCount(0);
	await linea(page, 4).check();
	await expect(opciones.getByRole('radio')).toHaveCount(3);
	await opciones.getByRole('radio', { name: 'for i in 1..=3 {' }).check();
	await sinFallosDeAccesibilidad(page);
	await probar(page);
	expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	await expect(page.locator('section.resultado')).toContainText('la posición 3 no existe');
});

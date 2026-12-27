// El Banco Central (el final de la Línea 1), jugado entero: el plan, las seis fases, la cámara, el final y las noches libres.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, leerElPlan, quieta, seExplica, type Como } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/** Juega los pasos de una fase hasta girar la manivela. Fallando, cada paso se repite. Devuelve cuántos tiene. */
async function montarFase(jugador: Jugador, fase: number, como: Como): Promise<number> {
	const { page } = jugador;
	await page.waitForURL(`**/caja/PF${fase}/rueda/**`);
	const vistos = new Set<string>();
	const manivela = jugador.boton('Girar la manivela');
	for (let i = 0; i < 12; i++) {
		const titulo = await page.locator('#titulo-reto').innerText();
		const bien = como === 'bien' || vistos.has(titulo);
		await jugador.contestar(bien);
		vistos.add(titulo);
		const resultado = await seExplica(page);
		if (bien) expect(resultado).toMatch(/^La rueda encaja/);
		else expect(resultado).not.toMatch(/^La rueda encaja/);
		if (await manivela.isVisible()) break;
		await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();
	}
	await manivela.click();
	return vistos.size;
}

/** La escena que hay delante se salta sin más. Devuelve su título. */
async function saltarUna(page: Page): Promise<string> {
	const titulo = await page.getByRole('dialog').getByRole('heading', { level: 1 }).innerText();
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await expect(page.getByRole('dialog', { name: titulo })).toBeHidden();
	return titulo;
}

/** El resumen de una fase, que aquí no es una caja. */
async function resumenDe(page: Page, fase: number) {
	await page.waitForURL(`**/caja/PF${fase}/resumen`);
	await expect(page.getByRole('heading', { level: 1, name: 'Fase terminada' })).toBeVisible();
}

for (const como of ['bien', 'fallando'] as const) {
	const nombre = como === 'bien' ? 'con todo bien' : 'fallando cada paso una vez';
	test(`el golpe del siglo de principio a fin, ${nombre}`, async ({ page, browserName }) => {
		test.skip(browserName !== 'chromium', 'Es largo: en los demás navegadores bastan los retos sueltos');
		test.setTimeout(300_000);
		await entrarCon(page, partidaEnLaParada(16, 'Rosa'));
		const jugador = new Jugador(page, 'banco');
		await page.getByRole('link', { name: /Banco Central de Herrumbre/ }).click();
		await jugador.verEscena('La puerta redonda');
		await leerElPlan(jugador, como, 10, 6);

		let pasos = 0;
		for (let fase = 1; fase <= 4; fase++) {
			pasos += await montarFase(jugador, fase, como);
			await resumenDe(page, fase);
			await jugador.boton(`Seguir con la fase ${fase + 1}`).click();
		}
		// Antes de la quinta, alguien habla por la radio.
		await jugador.verEscena('Una palabra en la radio');
		pasos += await montarFase(jugador, 5, como);

		// Con la quinta se abre la cámara. Sin animación, se queda abierta hasta que se pide seguir: hay quince nombres que leer.
		const camara = page.getByRole('img', { name: 'La cámara del Banco Central, abierta' });
		await expect(camara).toBeVisible();
		await jugador.boton('Seguir').click();
		await resumenDe(page, 5);
		await expect(page.getByText('Insignia nueva: El golpe del siglo')).toBeVisible();
		await jugador.boton('Seguir con la fase 6').click();
		await jugador.verEscena('La cámara');

		pasos += await montarFase(jugador, 6, como);
		await resumenDe(page, 6);
		expect(pasos).toBe(4 + 4 + 4 + 4 + 5 + 3);
		await expect(page.getByText('El golpe del siglo está hecho.')).toBeVisible();
		await expect(page.getByText(/Llave maestra de Herrumbre/).first()).toBeVisible();
		await expect(page.getByRole('link', { name: 'Ver la versión de escritorio' })).toBeVisible();
		await jugador.boton('Ver cómo acaba').click();
		await jugador.verEscena('Amanece');
		await page.waitForURL('**/creditos');

		// En la portada ya no hay nada que seguir: las noches son libres.
		await page.waitForTimeout(700);
		await page.goto('/');
		await expect(page.getByRole('link', { name: /Repetir una caja/ })).toBeVisible();
		await expect(page.getByRole('link', { name: /^Seguir el golpe/ })).toHaveCount(0);
		await page.goto('/plano');
		await expect(page.getByRole('link', { name: /Banco Central de Herrumbre/ })).toContainText('Terminada: 6 de 6 fases');

		// Dos cosas que solo se encuentran volviendo.
		await page.goto('/distrito/banco');
		await jugador.boton('El libro de la mesa').click();
		await jugador.verEscena('El libro de la mesa');
		await expect(jugador.boton('El libro de la mesa')).toBeHidden();
		await page.goto('/distrito/7');
		// La partida está hecha a mano, sin ver ninguna escena: las de La Jefatura van delante, una detrás de otra.
		const secreta = jugador.boton('Dos tazas');
		await expect(async () => {
			if (await page.getByRole('dialog').isVisible()) await saltarUna(page);
			await expect(secreta).toBeVisible({ timeout: 700 });
		}).toPass({ timeout: 30_000 });
		await secreta.click();
		await jugador.verEscena('Dos tazas');
	});
}

test('saltar la escena de la cámara se pregunta antes', async ({ page, browserName }) => {
	test.skip(browserName !== 'chromium', 'La pregunta es la misma en todos');
	test.setTimeout(120_000);
	await entrarCon(page, partidaEnLaParada(16, 'Rosa', { fases: 5 }), '/distrito/banco');
	expect(await saltarUna(page)).toBe('La puerta redonda');
	const escena = page.getByRole('dialog', { name: 'La cámara' });
	await expect(escena).toBeVisible();
	await page.keyboard.press('Escape');
	const pregunta = page.getByRole('dialog', { name: '¿Saltar el final de la historia?' });
	await expect(pregunta).toBeVisible();
	await pregunta.getByRole('button', { name: 'Seguir viéndola' }).click();
	await expect(pregunta).toBeHidden();
	await expect(escena).toBeVisible();
	await escena.getByRole('button', { name: 'Saltar la escena' }).click();
	await pregunta.getByRole('button', { name: 'Saltar la escena' }).click();
	await expect(escena).toBeHidden();
});

test('con algún pestillo echado, el Banco dice cuáles faltan', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(15, 'Rosa'), '/distrito/banco');
	await expect(page.getByText(/te queda 1/)).toBeVisible();
	await expect(page.getByText(/La Conservera del Muelle/).first()).toBeVisible();
	await expect(page.getByRole('link', { name: 'Empezar el golpe del siglo' })).toHaveCount(0);
});

/** Abre un reto suelto. */
async function abrirReto(page: Page, reto: string) {
	await page.goto(`/dev/reto/${reto}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
}

// Un paso de cada idea: el signo de cada pista, la cinta, la lectura, el chivato y las líneas que manda el juego.
for (const [reto, tipo] of [
	['PF1.2', 'ver qué insignia le falta a la pista'],
	['PF2.2', 'montar la cinta que compara'],
	['PF3.2', 'montar la lectura, cifra a cifra'],
	['PF4.2', 'montar un intento de principio a fin'],
	['PF5.2', 'decir de quién son las líneas'],
	['PF5.5', 'predecir la radio con la variable puesta'],
	['PF6.1', 'llamar a la biblioteca por su nombre'],
	['PF6.3', 'contestar lo que contesta la cerradura']
] as const) {
	test(`${tipo}: se contesta bien y mal, y se explica`, async ({ page }) => {
		const jugador = new Jugador(page, 'banco');
		await abrirReto(page, reto);
		await jugador.contestar(true);
		expect(await seExplica(page)).toMatch(/^La rueda encaja/);
		await abrirReto(page, reto);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
	});
}

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en los retos del Banco', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const jugador = new Jugador(page, 'banco');
			const problemas: string[] = [];
			const mirar = async (pantalla: string) => {
				await quieta(page);
				const { violations } = await new AxeBuilder({ page })
					.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
					.analyze();
				for (const { id, help, nodes } of violations) {
					problemas.push(`${pantalla}: ${id}: ${help}: ${nodes.map((n) => n.target.join(' ')).join(', ')}`);
				}
			};
			for (const reto of ['PF1.1', 'PF2.3', 'PF4.4', 'PF5.4', 'PF6.3']) {
				await abrirReto(page, reto);
				await mirar(reto);
				await jugador.contestar(false);
				await seExplica(page);
				await mirar(`${reto}, resultado`);
			}
			expect(problemas).toEqual([]);
		});
	});
}

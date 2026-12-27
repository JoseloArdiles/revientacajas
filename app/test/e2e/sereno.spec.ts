// La ronda del sereno (P08.17; plan 4.6.5 y 3.12.7): se enciende en los ajustes, se juega con un farol que se apaga, se
// para sin perder nada y, si se acaba el tiempo, tampoco. Sus cuentas están en `unidad/sereno.spec.ts`.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador } from './jugador.ts';
import { partidaParaElSereno } from './llaves-pulidas.ts';
import { descansar, entrarCon, quieta, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const titulo = (page: Page, nombre: string) => page.getByRole('heading', { level: 1, name: nombre });
const boton = (page: Page, name: string | RegExp) => page.getByRole('button', { name });
const farol = (page: Page) => page.getByTestId('farol');

/** Entra en su pantalla. Sin los consejos de Ferro: quien tiene diez llaves pulidas ya los ha visto todos. */
async function entrar(page: Page, como: Parameters<typeof partidaParaElSereno>[0] = {}) {
	await entrarCon(page, partidaParaElSereno(como), '/contrarreloj');
	await expect(titulo(page, 'La ronda del sereno')).toBeVisible();
	await page.evaluate(() => {
		const documento = JSON.parse(localStorage.getItem('rc.ajustes.v1') ?? '{}');
		const suyos = ((documento.partidas ??= {})[documento.activa] ??= {});
		suyos.juego = { ...suyos.juego, consejos_ferro: false };
		localStorage.setItem('rc.ajustes.v1', JSON.stringify(documento));
	});
	await page.reload();
}

/** Entra en la ronda y la empieza. Con el reloj de la página en la mano: las pruebas no esperan a que se gaste la vela. */
async function empezar(page: Page, como: Parameters<typeof partidaParaElSereno>[0] = {}): Promise<Jugador> {
	await page.clock.install();
	await entrar(page, como);
	await boton(page, 'Empezar una ronda').click();
	await expect(page.locator('#titulo-reto')).toBeVisible();
	return new Jugador(page, 0, 1);
}

/** Los segundos que dura la rueda que se ve. */
async function loQueDura(page: Page): Promise<number> {
	const texto = await farol(page).locator('strong').innerText();
	const [, minutos = '0', segundos = '0'] = /^Esta rueda: (?:(\d+) minutos?)?(?: y )?(?:(\d+) segundos?)?\.$/.exec(texto) ?? [];
	const dura = Number(minutos) * 60 + Number(segundos);
	expect(dura, texto).toBeGreaterThanOrEqual(30);
	return dura;
}

/** Apunta desde ahora todo lo que se le dice a un lector de pantalla. */
async function oir(page: Page): Promise<() => Promise<string[]>> {
	await page.evaluate(() => {
		const oido: string[] = [];
		Object.assign(window, { oido });
		const region = document.querySelector('body > [aria-live="polite"]')!;
		new MutationObserver((cambios) => {
			for (const n of cambios.flatMap((c) => [...c.addedNodes])) oido.push(n.textContent ?? '');
		}).observe(region, { childList: true });
	});
	return () => page.evaluate(() => (window as unknown as { oido: string[] }).oido);
}

test('de serie no está; se enciende en los ajustes, con su tiempo, y aparece en la trastienda', async ({ page }) => {
	await entrarCon(page, partidaParaElSereno({ encendida: false }), '/trastienda');
	const entrada = page.getByRole('link', { name: 'Empezar una ronda' });
	await expect(page.getByRole('link', { name: 'Practicar una llave' })).toBeVisible();
	await expect(entrada).toHaveCount(0);

	await page.goto('/contrarreloj');
	await expect(titulo(page, 'La ronda del sereno')).toBeVisible();
	await expect(page.getByText('La ronda del sereno está apagada.')).toBeVisible();
	await expect(boton(page, 'Empezar una ronda')).toHaveCount(0);
	await page.getByRole('link', { name: 'Ir a los ajustes de juego' }).click();

	const encenderla = page.getByRole('switch', { name: 'Mostrar el contrarreloj' });
	const tiempo = page.getByRole('radiogroup', { name: 'Tiempo del contrarreloj' });
	await expect(encenderla).not.toBeChecked();
	await expect(tiempo).toHaveCount(0);
	await encenderla.click();
	await expect(tiempo.getByRole('radio', { name: '×1,5' })).toBeChecked();
	await tiempo.getByRole('radio', { name: '×2' }).check();
	await expect(page.getByText('Cambio guardado.')).toBeVisible();
	await descansar(page);

	await page.goto('/trastienda');
	await entrada.click();
	await expect(titulo(page, 'La ronda del sereno')).toBeVisible();
	await expect(page.getByText('Con el tiempo ×2, cada rueda dura de 1 minuto a 1 minuto y 30 segundos')).toBeVisible();
	await expect(boton(page, 'Empezar una ronda')).toBeVisible();
});

test('sin llaves pulidas, dice cuántas faltan', async ({ page }) => {
	await entrar(page, { pulidas: false });
	await expect(page.getByText('La ronda usa llaves pulidas. Te faltan 10.')).toBeVisible();
	await expect(page.getByRole('link', { name: 'Ver el llavero' })).toBeVisible();
	await expect(boton(page, 'Empezar una ronda')).toHaveCount(0);
});

test('una ronda entera: diez ruedas, su resumen, la marca y las dos insignias', async ({ page }) => {
	test.setTimeout(120_000);
	const jugador = await empezar(page, { tiempo: 'justo' });
	await expect(titulo(page, 'La ronda del sereno')).toBeVisible();
	await expect(farol(page)).toContainText('Tiempo ×1. Aún sin marca.');
	// Aquí no hay nada de lo que se compra o se pierde en una caja.
	await expect(page.getByTestId('alarmas')).toHaveCount(0);
	await expect(boton(page, /pista/i)).toHaveCount(0);

	for (let i = 1; i <= 10; i++) {
		// Un fallo no repite la rueda: sigue con la siguiente.
		await jugador.contestar(i > 1);
		expect(await seExplica(page)).toMatch(i > 1 ? /^La rueda encaja/ : /^(?!La rueda encaja)/);
		await expect(farol(page)).toContainText(/Te han sobrado .+ segundos?\./);
		if (i < 10) await boton(page, 'Siguiente rueda').click();
	}
	await boton(page, 'Ver el resumen').click();

	await expect(titulo(page, 'Ronda del sereno terminada')).toBeFocused();
	await expect(page.getByText('Ruedas abiertas con el farol encendido: 9 de 10.')).toBeVisible();
	await expect(page.getByText(/^Es tu primera marca con el tiempo ×1: 9 de 10, en .+\.$/)).toBeVisible();
	await expect(page.getByText(/^No pierdes nada: /)).toBeVisible();
	await descansar(page);

	await page.goto('/insignias');
	for (const nombre of ['La ronda del sereno', 'Sereno de oficio']) {
		await expect(page.getByText(nombre, { exact: true }).first()).toBeVisible();
	}
	await page.goto('/contrarreloj');
	await expect(page.getByRole('heading', { level: 2, name: 'Tus marcas' })).toBeVisible();
	await expect(page.getByText(/^Tiempo ×1: 9 de 10, en /)).toBeVisible();
});

test('la pausa para el farol y tapa el código, y al recargar se sigue por la misma rueda', async ({ page }) => {
	const jugador = await empezar(page, { tiempo: 'justo' });
	const mesa = page.getByTestId('mesa');
	const pausa = page.getByRole('dialog', { name: 'Pausa' });
	await expect(mesa).toHaveCSS('opacity', '1');

	await boton(page, 'Pausar').click();
	await expect(pausa).toContainText('El farol espera y el código está tapado');
	await expect(mesa).toHaveCSS('opacity', '0');
	// Más de lo que dura cualquier rueda.
	await page.clock.runFor(300_000);
	await boton(page, 'Seguir la ronda').click();
	await expect(mesa).toHaveCSS('opacity', '1');
	await expect(farol(page).getByRole('timer')).toHaveText(/^Quedan .+, más o menos\.$/);
	await expect(page.getByText('Con calma: el farol avisa cuando quedan 10 segundos.')).toBeVisible();

	// Con Escape, igual. Y con la pestaña tapada no se está jugando: la pausa se pone sola.
	await page.keyboard.press('Escape');
	await expect(mesa).toHaveCSS('opacity', '0');
	await page.keyboard.press('Escape');
	await expect(pausa).toBeHidden();
	await expect(mesa).toHaveCSS('opacity', '1');
	await page.evaluate(() => {
		Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true });
		document.dispatchEvent(new Event('visibilitychange'));
		Reflect.deleteProperty(document, 'visibilityState');
	});
	await expect(pausa).toBeVisible();
	await expect(mesa).toHaveCSS('opacity', '0');
	await boton(page, 'Seguir la ronda').click();

	await jugador.contestar(true);
	expect(await seExplica(page)).toMatch(/^La rueda encaja/);
	await boton(page, 'Siguiente rueda').click();
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await descansar(page);
	await page.reload();
	await boton(page, 'Seguir la ronda por la rueda 2').click();
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await expect(farol(page)).toBeVisible();
});

test('avisa una vez a los 10 segundos, y si el farol se apaga se puede responder y no se pierde nada', async ({ page }) => {
	const jugador = await empezar(page);
	const dicho = await oir(page);
	const dura = await loQueDura(page);
	await page.clock.runFor((dura - 12) * 1000);
	await expect(page.getByText('Quedan 10 segundos.', { exact: true })).toHaveCount(0);
	await page.clock.runFor(2500);
	await expect(page.locator('.queda')).toHaveText('Quedan 10 segundos.');
	await page.clock.runFor(12_000);
	await expect(page.locator('.queda')).toHaveText(/^El farol se ha apagado\. .+ puedes responder igual\.$/);
	await expect(farol(page).getByRole('timer')).toHaveText('El farol está apagado.');
	// A quien no lo ve se le dice lo mismo, y nada más: ni la cuenta atrás ni dos veces el aviso.
	const deLaRueda = (await dicho()).filter((d) => /segundos|farol/.test(d));
	expect(deLaRueda.filter((d) => d === 'Quedan 10 segundos.')).toHaveLength(1);
	expect(deLaRueda.filter((d) => d.startsWith('El farol se ha apagado.'))).toHaveLength(1);
	expect(deLaRueda.length).toBeLessThanOrEqual(3);

	await jugador.contestar(true);
	expect(await seExplica(page)).toBe('Bien, pero fuera de tiempo');
	await expect(page.getByText('El farol ya se había apagado: esta rueda no cuenta en la ronda.')).toBeVisible();

	// Rendirse tampoco cuesta: la ronda acaba igual.
	for (let i = 2; i <= 10; i++) {
		await boton(page, 'Siguiente rueda').click();
		await boton(page, 'No lo sé todavía').click();
		await seExplica(page);
	}
	await boton(page, 'Ver el resumen').click();
	await expect(titulo(page, 'Ronda del sereno terminada')).toBeVisible();
	await expect(page.getByText('Ruedas abiertas con el farol encendido: 0 de 10.')).toBeVisible();
	await expect(page.getByText(/^No pierdes nada: /)).toBeVisible();
	await expect(page.getByText(/marca/)).toHaveCount(0);
	await boton(page, 'Empezar otra ronda').click();
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await expect(farol(page)).toContainText('Aún sin marca.');
});

test('en 320 px no se sale nada, y los botones quedan a la vista', async ({ page }) => {
	await page.setViewportSize({ width: 320, height: 640 });
	const cabe = async () => expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
	await entrar(page);
	await expect(boton(page, 'Empezar una ronda')).toBeVisible();
	await cabe();
	await boton(page, 'Empezar una ronda').click();
	// Mientras se contesta, los botones y el aviso no se pierden de vista.
	await page.locator('#titulo-reto').evaluate((e) => e.scrollIntoView({ block: 'start' }));
	await expect(boton(page, 'Probar combinación')).toBeInViewport({ ratio: 1 });
	await expect(boton(page, 'No lo sé todavía')).toBeInViewport({ ratio: 1 });
	await expect(page.locator('.queda')).toBeInViewport({ ratio: 1 });
	await cabe();
	await boton(page, 'No lo sé todavía').click();
	await seExplica(page);
	await cabe();
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en la ronda del sereno', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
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
			await entrar(page, { encendida: false });
			await expect(page.getByText('La ronda del sereno está apagada.')).toBeVisible();
			await mirar('apagada');
			await page.goto('/ajustes/juego');
			await page.getByRole('switch', { name: 'Mostrar el contrarreloj' }).click();
			await expect(page.getByRole('radiogroup', { name: 'Tiempo del contrarreloj' })).toBeVisible();
			await mirar('sus ajustes');
			await descansar(page);
			await page.goto('/contrarreloj');
			await expect(boton(page, 'Empezar una ronda')).toBeVisible();
			await mirar('antes de empezar');
			await boton(page, 'Empezar una ronda').click();
			await expect(page.locator('#titulo-reto')).toBeVisible();
			await mirar('en ronda');
			for (let i = 1; i <= 10; i++) {
				await boton(page, 'No lo sé todavía').click();
				await seExplica(page);
				if (i === 1) await mirar('una rueda resuelta');
				await boton(page, i < 10 ? 'Siguiente rueda' : 'Ver el resumen').click();
			}
			await expect(titulo(page, 'Ronda del sereno terminada')).toBeVisible();
			await mirar('el resumen');
			expect(problemas).toEqual([]);
		});
	});
}

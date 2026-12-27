// El llavero, las insignias, el expediente y el Cuaderno (plan 4.9): lo que cuentan después de haber jugado las dos
// primeras paradas.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, quieta } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const partida = () => partidaEnLaParada(2, 'Rosa', { haceDias: 5 });
/** La misma partida, con otro oficio. */
const conOficio = (puntos: number) => partida().replace(/(?<="oficio":\{"puntos":)\d+/, String(puntos));
const titulo = (page: Page, nombre: string) => page.getByRole('heading', { level: 1, name: nombre });

test('curiosear también cuenta: el dial al cero y los créditos hasta el final', async ({ page }) => {
	await page.setViewportSize({ width: 1366, height: 768 });
	await entrarCon(page, partida(), '/');
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	const secreto = page.getByRole('dialog', { name: 'De donde viene todo' });
	// Dos veces y otra cosa no vale: tienen que ser seguidas.
	for (const tecla of ['0', '0', 'x', '0', '0']) await page.keyboard.press(tecla);
	await expect(secreto).toBeHidden();
	await page.keyboard.press('0');
	await expect(secreto).toBeVisible();
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
	await page.keyboard.press('Escape');

	// Con el ratón, en el cero de la esfera.
	const puerta = (await page.locator('.puerta svg').first().boundingBox())!;
	const cero = { x: puerta.x + puerta.width / 2, y: puerta.y + (puerta.width * 242) / 600 };
	for (let i = 0; i < 3; i++) await page.mouse.click(cero.x, cero.y);
	await expect(secreto).toBeVisible();
	await secreto.getByRole('button', { name: 'Cerrar el cajón' }).click();

	await page.goto('/creditos');
	await page.getByRole('img', { name: /^Dibujo en ASCII/ }).scrollIntoViewIfNeeded();
	await page.waitForTimeout(1200);
	await page.goto('/insignias');
	for (const nombre of ['Vuelta al cero', 'Gente de oficio']) {
		await expect(page.getByRole('button', { name: new RegExp(`^${nombre}`) })).toBeVisible();
	}
});

test('el llavero: se elige una llave, se ve qué le falta y se repasa', async ({ page, browserName }) => {
	test.slow(browserName === 'firefox', 'La pantalla va fluida, pero Playwright tarda en buscar por nombre entre tantas');
	await entrarCon(page, partida(), '/llavero');
	await expect(titulo(page, 'Llavero')).toBeVisible();
	await expect(page.getByText(/piden repaso: unos \d+ minutos?\./)).toBeVisible();

	const llave = page.getByRole('button', { name: /^Inmutable por defecto.*: tallada, \d de 3 dientes/ });
	await llave.click();
	await expect(llave).toHaveAttribute('aria-pressed', 'true');
	const detalle = page.getByRole('region', { name: /Inmutable por defecto/ });
	await expect(detalle.getByText('Parada 1. En el llavero:')).toBeVisible();
	await expect(detalle.getByText(/oxidarse|[Oo]xidada/)).toBeVisible();
	await expect(detalle.getByRole('listitem').first()).toHaveText(/^\d+ de \w+, /);

	// Las flechas pasan a la llave de al lado.
	await llave.press('ArrowRight');
	await expect(llave).not.toBeFocused();

	// La misma información, en una tabla.
	await page.keyboard.press('t');
	await expect(page.getByRole('columnheader', { name: 'Próximo repaso' })).toBeVisible();
	await page.getByRole('radio', { name: 'En bruto' }).check();
	await expect(page.getByRole('row', { name: /Inmutable por defecto/ })).toHaveCount(0);
	await page.getByRole('radio', { name: 'Todas' }).check();
	await page.getByRole('button', { name: 'Ver como llavero' }).click();
	await detalle.getByRole('link', { name: 'Repasar esta llave' }).click();
	await expect(titulo(page, 'El trabajito de la noche')).toBeVisible();
});

test('el estuche: las conseguidas con su fecha y las demás con lo que piden', async ({ page }) => {
	await entrarCon(page, partida(), '/insignias');
	const banda = page.getByRole('button', { name: /^Ya eres de la banda, latón, (nueva, )?conseguida/ });
	await expect(banda).toContainText('Nueva');
	await banda.click();
	await expect(page.getByText(/^Conseguida el \d+ de \w+ de 20\d\d\.$/)).toBeVisible();
	await expect(banda).not.toContainText('Nueva');
	await page.getByRole('button', { name: 'Usar el título' }).click();
	await expect(page.getByRole('button', { name: 'Dejar de usar el título' })).toBeVisible();

	await page.getByRole('radio', { name: 'Por conseguir' }).check();
	await expect(banda).toHaveCount(0);
	await page.getByRole('button', { name: /^Secreta, sigue jugando/ }).first().click();
	await expect(page.getByText('Insignia secreta: sigue jugando.')).toBeVisible();

	// El título se lee en el expediente.
	await page.getByRole('link', { name: 'Resumen' }).click();
	await expect(page.getByRole('region', { name: 'Carné de la banda' })).toContainText('«De la banda»');
});

test('el expediente y el diario cuentan lo que se ha hecho', async ({ page }) => {
	await entrarCon(page, partida(), '/expediente');
	await expect(titulo(page, 'Tu expediente')).toBeVisible();
	await expect(page.getByRole('progressbar', { name: 'Pestillos' })).toHaveAttribute('aria-valuetext', '1 de 15');
	await expect(page.getByRole('progressbar', { name: 'Barrio de los Casilleros' })).toBeVisible();
	await page.getByRole('link', { name: 'Diario' }).click();
	const dia = page.getByRole('listitem').filter({ hasText: 'Barrio de los Casilleros:' }).first();
	await expect(dia).toBeVisible();
	await dia.getByText('Ver el día').click();
	await expect(dia.getByText(/^Ruedas jugadas: \d+$/)).toBeVisible();
});

test('el carné: con un rango nuevo sale en el resumen, y siempre está en el expediente', async ({ page }) => {
	const carne = page.getByRole('region', { name: 'Carné de la banda' });
	const oficio = carne.getByRole('progressbar', { name: 'Oficio' });

	await entrarCon(page, conOficio(450), '/expediente');
	await expect(carne).toContainText('Rosa');
	await expect(carne).toContainText('Rango 2 de 12: Carné de la banda');
	await expect(oficio).toHaveAttribute('aria-valuetext', 'Oficio 450. Faltan 50 para Mano ligera');

	await page.goto('/distrito/2/caja/especias/rueda/1');
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await abrirCaja(new Jugador(page, 0, 1, 2), 'especias', 'bien');
	// El rango llega con la tercera rueda, y lo cuenta el resumen.
	await expect(page.locator('main').getByText('Nuevo rango: Mano ligera')).toBeVisible();
	await expect(carne).toContainText('Rango 3 de 12: Mano ligera');
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
});

test('después del último rango, el carné lleva sus estrellas', async ({ page }) => {
	const terminada = conOficio(25_500).replace('"final_superado":false', '"final_superado":true');
	await entrarCon(page, terminada, '/expediente');
	const carne = page.getByRole('region', { name: 'Carné de la banda' });
	await expect(carne).toContainText('Rango 12 de 12: Llave maestra de Herrumbre');
	await expect(carne).toContainText('2 estrellas de oficio');
	await expect(carne.getByRole('progressbar', { name: 'Oficio' })).toHaveAttribute(
		'aria-valuetext',
		'Oficio 25.500. Faltan 1500 para la siguiente estrella'
	);
});

test('el Cuaderno: apuntes, búsqueda en todo a la vez y sellos', async ({ page }) => {
	await entrarCon(page, partida(), '/cuaderno');
	await expect(page).toHaveURL(/\/cuaderno\/apuntes$/);
	await page.getByRole('link', { name: /^Inmutable por defecto/ }).click();
	const hoja = page.getByRole('region', { name: /Inmutable por defecto/ });
	await expect(hoja.getByRole('heading', { name: 'Un ejemplo' })).toBeVisible();

	await page.keyboard.press('/');
	const buscador = page.getByRole('searchbox', { name: 'Buscar en el cuaderno' });
	await expect(buscador).toBeFocused();
	await buscador.fill('ambito');
	await page.getByRole('link', { name: 'ámbito', exact: true }).click();
	await expect(page).toHaveURL(/\/cuaderno\/glosario\/ambito$/);
	await expect(page.getByText('En inglés: scope.')).toBeVisible();
	await buscador.fill('zzz');
	await expect(page.getByText('No hay nada con «zzz» en tu cuaderno.')).toBeVisible();
	await buscador.fill('');

	await page.getByRole('link', { name: 'Láminas' }).click();
	await page.getByRole('link', { name: 'Los casilleros del barrio' }).click();
	// Recorrerla entera cuenta, y la insignia se dice al momento: aquí no hay ningún resumen que la cuente después.
	const adelante = page.getByRole('button', { name: 'Paso adelante' });
	await expect(adelante).toBeVisible();
	const pasos = page.getByText(/^Paso \d+ de \d+/).first();
	const cuantos = Number(/de (\d+)/.exec(await pasos.innerText())?.[1]);
	for (let paso = 1; paso < cuantos; paso++) await adelante.click();
	await expect(page.getByText('Insignia conseguida: Primera vuelta de manivela')).toBeVisible();
	await page.getByRole('link', { name: 'Sellos' }).click();
	await expect(page.getByText('El álbum está vacío.')).toBeVisible();
});

test('dentro de una caja, el Cuaderno se abre al lado y no saca de ella', async ({ page }) => {
	await entrarCon(page, partida(), '/practica/C01.1');
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await page.keyboard.press('c');
	const panel = page.getByRole('region', { name: 'Cuaderno', exact: true });
	await expect(panel.getByRole('link', { name: /^Inmutable por defecto/ })).toBeVisible();
	await panel.getByRole('link', { name: 'Glosario' }).click();
	await panel.getByRole('link', { name: 'mutable', exact: true }).click();
	await expect(panel.getByText('Que puede cambiar.')).toBeVisible();
	await expect(page).toHaveURL(/\/practica\/C01\.1$/);
	await panel.getByRole('button', { name: 'Volver a la lista' }).click();
	await page.keyboard.press('Escape');
	await expect(panel).toHaveCount(0);
	// En el repaso está cerrado: se trata de recordar.
	await page.goto('/repaso');
	await expect(titulo(page, 'El trabajito de la noche')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Cuaderno' })).toHaveCount(0);
});

for (const colorScheme of ['dark', 'light'] as const) {
	test.describe(colorScheme === 'dark' ? 'de noche' : 'de día', () => {
		test.use({ colorScheme });

		test('axe sin violaciones en el expediente y el Cuaderno', async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
			test.setTimeout(90_000);
			const problemas: string[] = [];
			await entrarCon(page, partida(), '/llavero');
			for (const [ruta, espera] of [
				['/llavero?llave=C01.4', 'Sus últimas ruedas'],
				['/insignias?ver=lacre_y_bisagra', 'Termina el Barrio de los Casilleros.'],
				['/expediente', 'Cómo aprendes'],
				['/expediente/diario', 'Ver el día'],
				['/cuaderno/apuntes/C01.4', 'Un ejemplo'],
				['/cuaderno/articulos/E0384', 'Cómo se arregla'],
				['/cuaderno/sellos', 'El álbum está vacío.']
			] as const) {
				await page.goto(ruta);
				await expect(page.getByText(espera).first()).toBeVisible();
				await quieta(page);
				const { violations } = await new AxeBuilder({ page }).analyze();
				for (const v of violations) {
					problemas.push(`${ruta}: ${v.id} ${v.nodes.map((n) => n.target.join(' ')).slice(0, 3).join(', ')}`);
				}
				const sobra = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
				if (sobra > 0) problemas.push(`${ruta}: se sale ${sobra} px`);
			}
			expect(problemas).toEqual([]);
		});
	});
}

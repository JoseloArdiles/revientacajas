// Lo que se repite al jugar una parada en las pruebas: leer el plan, abrir cajas y mirar que todo se explique.
import { expect, type Page } from '@playwright/test';
import type { Jugador } from './jugador.ts';

/** Cómo se juega: todo bien, o fallando la primera vez que sale cada reto. */
export type Como = 'bien' | 'fallando';

/**
 * Safari cuenta como excepción un aviso: que algo ha vuelto a cambiar de tamaño mientras se medía. No es un fallo, porque
 * se mide otra vez en el fotograma siguiente.
 */
export const esAvisoDeMedida = (e: Error) => e.message.includes('ResizeObserver loop');

/** Una excepción que nadie recoge en la página hace fallar la prueba. */
export function sinExcepciones(page: Page) {
	page.on('pageerror', (e) => {
		if (!esAvisoDeMedida(e)) throw e;
	});
}

/**
 * Jugando seguido se guarda cada medio segundo (ver `guardado.ts`), y las pruebas van más deprisa que nadie:
 * antes de salir de la página hay que darle ese tiempo.
 */
export const descansar = (page: Page) => page.waitForTimeout(700);

/** Ferro señala cada cosa la primera vez: se le dice «Entendido» y se sigue. Cómo lo hace, en `ferro.spec.ts`. */
export async function sinConsejos(page: Page) {
	const entendido = page.getByRole('button', { name: 'Entendido' });
	// Pulsar lo que señala también lo quita: el botón puede irse justo antes de darle, y entonces ya está hecho.
	// Y si el navegador va lento y no llega a tiempo, sin `noWaitAfter` esperaría a que se fuera, en vez de repetirlo.
	const decirlo = () => entendido.click({ timeout: 1000 }).catch(() => undefined);
	await page.addLocatorHandler(entendido, decirlo, { noWaitAfter: true });
}

/** Importa una partida ya empezada y entra con ella: en el plano o adonde se diga. */
export async function entrarCon(page: Page, partida: string, ruta = '/plano', conConsejos = false) {
	if (!conConsejos) await sinConsejos(page);
	const archivo = { name: 'partida.json', mimeType: 'application/json', buffer: Buffer.from(partida) };
	await page.goto('/dev/partidas');
	const ventana = page.waitForEvent('filechooser');
	await page.getByRole('button', { name: 'Importar' }).click();
	await (await ventana).setFiles(archivo);
	// «No hay ninguna.» también es un elemento de la lista.
	await expect(page.getByRole('listitem').getByRole('button', { name: 'Abrir' })).toHaveCount(1);
	await page.goto(ruta);
}

/** Empieza otra vez una caja que ya se abrió. Con su dirección no basta: se pide en su resumen. */
export async function repetirCaja(page: Page, parada: number, caja: string) {
	await page.goto(`/distrito/${parada}/caja/${caja}/resumen`);
	const repetir = page.getByRole('button', { name: 'Repetir esta caja' });
	await expect(repetir).toBeVisible();
	// Mientras el resumen se coloca, el botón se mueve y el clic puede caer al lado.
	await quieta(page);
	await repetir.click();
	await page.waitForURL(`**/caja/${caja}/rueda/**`);
}

/** Tras cada respuesta sale el resultado con su explicación. Falle o acierte: de eso depende que se aprenda. */
export async function seExplica(page: Page): Promise<string> {
	const porque = page.getByRole('heading', { name: 'Dígame por qué' });
	const titulo = page.locator('#titulo-resultado');
	await expect(porque.or(titulo)).toBeVisible();
	if (await porque.isVisible()) await page.locator('.razones button').first().click();
	await expect(titulo).toBeVisible();
	const explicacion = page.locator('section.resultado h3', { hasText: /^Por qué$/ }).locator('+ *');
	await expect(explicacion).toHaveText(/\S.{15,}/s);
	return (await titulo.innerText()).trim();
}

/**
 * Espera a que acaben las transiciones: a mitad de un fundido, los colores todavía no son los buenos. Una puede empezar un
 * fotograma después de que salga lo que la pone en marcha, o al acabar otra: por eso se mira hasta que no queda ninguna.
 * No se espera a que cada una avise de que acaba (`finished`): si se cancela a la vez, puede no avisar nunca.
 */
export const quieta = (page: Page) =>
	page.evaluate(async () => {
		const enMarcha = (a: Animation) =>
			a.playState === 'running' && Number.isFinite(a.effect?.getComputedTiming().endTime);
		const hasta = performance.now() + 10_000;
		do {
			for (let i = 0; i < 2; i++) {
				await new Promise((listo) => {
					requestAnimationFrame(listo);
					setTimeout(listo, 500);
				});
			}
		} while (document.getAnimations().some(enMarcha) && performance.now() < hasta);
	});

/** Lee el plan del Jefe entero, con sus preguntas. */
export async function leerElPlan(jugador: Jugador, como: Como, paginas: number, conPreguntas: number) {
	const { page } = jugador;
	let preguntas = 0;
	for (let pagina = 1; pagina <= paginas; pagina++) {
		await expect(page.getByText(`Página ${pagina} de ${paginas}`)).toBeVisible();
		if (await page.locator('#titulo-reto').isVisible()) {
			await jugador.contestar(como === 'bien');
			await seExplica(page);
			preguntas++;
		}
		if (pagina < paginas) await page.getByRole('button', { name: 'Siguiente' }).click();
	}
	expect(preguntas).toBe(conPreguntas);
	await page.getByRole('link', { name: /^Empezar la primera (caja|fase)$/ }).click();
}

/** Juega una caja de ruedas hasta su resumen: fallando cada reto una vez, son hasta 4 turnos por rueda. Devuelve los que han salido. */
export async function abrirCaja(jugador: Jugador, caja: string, como: Como): Promise<Set<string>> {
	const { page } = jugador;
	await page.waitForURL(`**/caja/${caja}/rueda/**`);
	const vistos = new Set<string>();
	const manivela = jugador.boton('Girar la manivela');
	for (let i = 0; i < 30; i++) {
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
	await page.waitForURL(`**/caja/${caja}/resumen`);
	await expect(page.getByRole('heading', { level: 1, name: 'Caja abierta' })).toBeVisible();
	return vistos;
}

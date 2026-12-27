// El golpe del siglo, escrito entero en la app de verdad: las seis fases, cada una primero mal y luego bien, con el
// `rustc` del equipo; el atraco, la rúbrica y el final. En el navegador se prueba montado por piezas (`e2e/banco.spec.ts`).
//
// Cómo compilar y lanzar: mira `playwright.escritorio.config.ts`.
import type { Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from '../e2e/jugador.ts';
import { leerElPlan, sinConsejos } from '../e2e/recorrido.ts';
import { expect, test } from './app.ts';
import { conPartida, delJefe, saltarEscenas, traeLaParada } from './en-el-taller.ts';

/** Con lo que se firma la primera pieza, para reconocerla en las fases de después. */
const FIRMA = '\n// Esta pieza la ha escrito Rosa.\n';

interface Fase {
	/** El archivo que se escribe. */
	ruta: string;
	/** Lo que se cambia para que salga mal… */
	mal: [buscar: string, poner: string];
	/** …y lo que contesta entonces el taller. */
	dice: RegExp;
}

const LAS_SEIS: Fase[] = [
	{
		ruta: 'src/pista.rs',
		mal: ["Pista::Ausente => '.'", "Pista::Ausente => ' '"],
		dice: /^\d de 5 pruebas pasan\. Falla «La que no está es un punto»\.$/
	},
	{ ruta: 'src/comparador.rs', mal: ['Pista::Ausente\n', 'Pista::Fuera\n'], dice: /no compila: 1 error/ },
	{
		ruta: 'src/entrada.rs',
		mal: ['if digitos.contains(&d) {', 'if false {'],
		dice: /pruebas pasan\. Falla «/
	},
	{ ruta: 'src/caja.rs', mal: ['self.intentos -= 1;', ''], dice: /pruebas pasan\. Falla «/ },
	{ ruta: 'src/main.rs', mal: ['l.contains(que)', 'l.starts_with(que)'], dice: /pruebas pasan\. Falla «/ },
	{
		ruta: 'src/main.rs',
		mal: ['println!("ERROR {motivo}")', 'println!("{motivo}")'],
		dice: /^Salta la alarma en el intento \d+\.$/
	}
];

async function escribirla(page: Page, n: number) {
	const { ruta, mal, dice } = LAS_SEIS[n - 1]!;
	const editor = page.getByRole('textbox', { name: 'Tu código' });
	await saltarEscenas(page, async () => page.url().endsWith(`/caja/PF${n}/taller`) && (await editor.isVisible()));
	const bueno = delJefe('banco', `PF${n}`).get(ruta)!;
	const malo = bueno.replace(...mal);
	expect(malo).not.toBe(bueno);

	const probar = page.getByRole('button', { name: 'Compilar y probar' });
	const estado = page.getByRole('region', { name: 'Resultado', exact: true }).getByRole('status').first();
	// Lo de antes se usa tal como se escribió.
	if (n === 2) {
		await page.getByRole('button', { name: /^src\/pista\.rs/ }).click();
		await expect(editor).toContainText('Esta pieza la ha escrito Rosa');
		await page.getByRole('button', { name: /^src\/comparador\.rs/ }).click();
	}
	await editor.fill(malo);
	await probar.click();
	await expect(estado).toHaveText(dice, { timeout: 60_000 });
	// De un programa se ve lo que ha escrito, al lado de lo que tenía que escribir.
	if (n === 5) await expect(page.getByText('Tenía que escribir:').first()).toBeVisible();
	if (n === 6) await expect(page.getByText('La del Jefe contesta')).toBeVisible();

	await editor.fill(n === 1 ? bueno + FIRMA : bueno);
	await probar.click();
	await expect(estado).toHaveText('Conforme. Doy fe.', { timeout: 60_000 });
}

test.skip(!traeLaParada('banco'), 'El Banco Central todavía no se publica');

test('el golpe del siglo se escribe entero en el taller, fase a fase', async ({ app }, info) => {
	test.skip(info.repeatEachIndex > 0, 'Es larga: con una vez basta');
	test.setTimeout(400_000);
	await conPartida(app, partidaEnLaParada(16, 'Rosa'));
	await sinConsejos(app.pagina);
	await app.pagina.evaluate(() => location.assign('/distrito/banco'));
	const jugador = new Jugador(app.pagina, 'banco');
	await jugador.verEscena('La puerta redonda');
	await leerElPlan(jugador, 'bien', 10, 6);

	for (let fase = 1; fase <= 6; fase++) {
		const { pagina } = app;
		await escribirla(pagina, fase);
		if (fase === 5) {
			// La puerta se abre por encima de la mesa y, al acabar, se va sola.
			const puerta = pagina.getByRole('img', { name: /^La cámara del Banco Central/ });
			await expect(puerta).toBeVisible();
			await expect(puerta).toBeHidden();
		}
		if (fase === 6) {
			await pagina.getByRole('button', { name: 'Medir el proyecto' }).click();
			await expect(pagina.getByRole('button', { name: 'Medir otra vez' })).toBeVisible({ timeout: 120_000 });
			// Lo que hizo el Jefe, con las seis fases escritas, no se puede pulir más.
			await expect(pagina.getByText('Trabajo de orfebre.')).toBeVisible();
		}
		await pagina.getByRole('link', { name: 'Ver lo que te llevas' }).click();
		await expect(pagina.getByText('La has escrito entera')).toBeVisible();
		if (fase === 3) {
			// Se cierra el juego y se sigue otro día: la partida y lo escrito están en el disco.
			await app.reabrir();
			await sinConsejos(app.pagina);
			await app.pagina.getByRole('link', { name: /^Seguir el golpe/ }).click({ timeout: 30_000 });
		} else if (fase < 6) await pagina.getByRole('button', { name: `Seguir con la fase ${fase + 1}` }).click();
	}
	const { pagina } = app;
	await pagina.getByRole('button', { name: 'Ver cómo acaba' }).click();
	const fin = await saltarEscenas(pagina, async () => new URL(pagina.url()).pathname === '/creditos');
	expect(fin).toHaveLength(1);
});

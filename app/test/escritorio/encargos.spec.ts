// Los encargos de las 14 etapas (T14), hechos en la app de verdad con el `rustc` del equipo: la etapa sin tocar no cumple
// ninguno, y con su cambio (`soluciones.ts`) los cumple todos.
//
// Cómo compilar y lanzar: mira `playwright.escritorio.config.ts`.
import type { Etapa, InformeEtapa } from '../../src/lib/nucleo/generado/taller.d.ts';
import { initSync, Motor, archivo_de_partida } from '../../src/lib/nucleo/generado/nucleo.js';
import { readdirSync, readFileSync } from 'node:fs';
import { porEtapa } from '../../src/lib/taller/encargos.ts';
import { sinConsejos } from '../e2e/recorrido.ts';
import { expect, pedir, test } from './app.ts';
import { conPartida } from './en-el-taller.ts';
import { resolver } from './soluciones.ts';

const distritos = new URL('../../static/contenido/distritos/', import.meta.url);
const archivos = readdirSync(distritos).filter((n) => !n.includes('.facil.'));
const encargos = porEtapa(archivos.map((n) => readFileSync(new URL(n, distritos), 'utf8')));

test('cada encargo se puede hacer, y con la etapa sin tocar no pasa ninguno', async ({ app }, info) => {
	test.skip(info.repeatEachIndex > 0, 'Es larga: con una vez basta');
	test.setTimeout(600_000);
	const { pagina } = app;
	const etapas = await pedir<Etapa[]>(pagina, 'etapas_del_taller');
	expect(etapas).toHaveLength(14);
	for (const { id: etapa } of etapas) {
		await test.step(etapa, async () => {
			const copia = await pedir<string>(pagina, 'copia_de_etapa', { etapa });
			for (const { id: encargo } of encargos.get(etapa)!) {
				const comprobar = (codigo: string) =>
					pedir<InformeEtapa>(pagina, 'comprobar_encargo', { encargo, codigo, escrito: '' });
				const antes = await comprobar(copia);
				expect.soft([antes.superado, antes.apunte], `${encargo}, sin tocar nada`).toEqual([false, null]);
				expect.soft(antes.nota, `${encargo} dice qué falta`).toMatch(/^\*\*/);
				const { superado, nota, apunte } = await comprobar(resolver(encargo, copia));
				expect.soft({ superado, nota, apunte }, encargo).toEqual({
					superado: true,
					nota: '**Encargo hecho.** Conforme.',
					apunte: { tipo: 'Encargo', etapa, encargo }
				});
			}
		});
	}
});

test('un encargo se hace en la pantalla, se cobra y sigue hecho al volver', async ({ app }) => {
	test.setTimeout(180_000);
	initSync({ module: readFileSync(new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url)) });
	await conPartida(app, archivo_de_partida(new Motor(undefined, undefined, 5n).exportar()));
	const { pagina } = app;
	await sinConsejos(pagina);
	await pagina.evaluate(() => location.assign('/taller/etapa/1'));

	const [primero] = encargos.get('etapa01_hola')!;
	const suyo = pagina.getByRole('region', { name: 'Encargos', exact: true }).getByRole('button', { name: primero!.titulo });
	await suyo.click();
	const comprobar = pagina.getByRole('button', { name: 'Comprobar el encargo' });
	const estado = pagina.getByRole('region', { name: 'Resultado', exact: true }).getByRole('status').first();
	await comprobar.click();
	await expect(estado).toHaveText(/^Todavía no sale el texto del encargo/, { timeout: 60_000 });

	const copia = await pedir<string>(pagina, 'copia_de_etapa', { etapa: 'etapa01_hola' });
	await pagina.getByRole('textbox', { name: 'Tu código' }).fill(resolver(primero!.id, copia));
	await comprobar.click();
	await expect(estado).toHaveText(/^Encargo hecho\. Conforme\. Te llevas 25 monedas/, { timeout: 60_000 });
	await expect(suyo).toContainText('Hecho');
	await pagina.reload();
	await expect(suyo).toContainText('Hecho');
});

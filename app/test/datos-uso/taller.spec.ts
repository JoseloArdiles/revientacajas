// Lo que se escribe en el taller no sale del equipo (plan 6.11.6): se escribe un programa con unas marcas que no pueden
// salir de otro sitio, se compila y se mira todo lo que la app de escritorio envía. Es de mentira y contesta la prueba.
import { expect, test } from '@playwright/test';
import type { Lote } from '../../src/lib/nucleo/generado/hechos.d.ts';
import type { Archivo, Diagnostico, InformeReto } from '../../src/lib/nucleo/generado/taller.d.ts';
import { Escritorio } from '../e2e/escritorio.ts';
import { partidaEnLaParada } from '../e2e/jugador.ts';
import { sinConsejos } from '../e2e/recorrido.ts';

/** En el código, en un nombre, en un texto y en el mensaje de un pánico. */
const PROGRAMA = `struct ZzMarcaDelNombre;
fn bonus(zz_marca_del_codigo: u32) -> u32 {
    println!("ZZ marca del texto");
    panic!("ZZ marca del pánico")
}
`;
const MARCA = /zz[_ ]?marca/i;

const AVISO: Diagnostico = {
	nivel: 'warning',
	codigo: 'unused_variables',
	mensaje: 'unused variable: `zz_marca_del_codigo`',
	archivo: 'src/main.rs',
	linea: 2,
	columna: 10,
	texto: PROGRAMA,
	partes: [
		{
			clase: 'Mensaje',
			original: 'unused variable: `zz_marca_del_codigo`',
			traduccion: 'La variable `zz_marca_del_codigo` no se usa.',
			en: 0
		}
	]
};

const informe: InformeReto = {
	reto: 'J03',
	superado: false,
	parado: false,
	error: null,
	rechazo: null,
	compila: true,
	diagnosticos: [AVISO],
	firmas: [],
	nota: null,
	pruebas: [
		{
			nombre: 'Con 4 intentos, 40 monedas',
			visible: true,
			resultado: { tipo: 'Panico', mensaje: 'ZZ marca del pánico', linea: 4 },
			explicacion: 'Pánico en la línea 4: ZZ marca del pánico',
			distinto: null
		}
	],
	propias: [],
	chapuzas: [],
	atraco: null,
	solucion: [],
	ms_compilacion: 500,
	ms_total: 700,
	apunte: { tipo: 'Escrito', reto: 'J03', superado: false, compilaciones: 1, pruebas_propias: 0 }
};

test('de un programa del taller solo salen los códigos de sus errores y cuántas pruebas pasan', async ({
	page
}) => {
	test.setTimeout(90_000);
	page.on('pageerror', (e) => {
		throw e;
	});
	const app = await Escritorio.en(
		page,
		{
			reto_del_taller: () => ({
				id: 'J03',
				forma: 'funciones',
				firmas: ['fn bonus(intentos: u32) -> u32'],
				archivos: [{ ruta: 'src/main.rs', codigo: 'fn bonus(intentos: u32) -> u32 {\n    todo!()\n}\n' }],
				hechos: [],
				archivos_libres: false,
				visibles: [{ nombre: 'Con 4 intentos, 40 monedas', codigo: 'comparar(bonus(4), 40);\n', programa: null }],
				ocultas: 1,
				pruebas_propias: 0,
				chapuzas: 0
			}),
			probar_reto: () => informe,
			datos_uso_enviar: () => ({ codigo: 202, esperar: null }),
			datos_uso_borrar: () => ({ codigo: 200, esperar: null })
		},
		partidaEnLaParada(4, 'Rosa', { sinLaUltima: true })
	);
	const saltar = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(saltar, () => saltar.click(), { noWaitAfter: true });
	await sinConsejos(page);

	await page.goto('/ajustes/datos');
	await page.getByRole('switch', { name: 'Compartir datos de uso' }).click();
	const pregunta = page.getByRole('dialog', { name: '¿Quieres compartir datos de uso?' });
	await pregunta.getByRole('checkbox', { name: 'Tengo 16 años o más' }).check();
	await pregunta.getByRole('button', { name: 'Compartir datos de uso' }).click();
	await expect(pregunta).toHaveCount(0);

	await page.goto('/distrito/3/caja/J03/taller');
	await page.getByRole('textbox', { name: 'Tu código' }).fill(PROGRAMA);
	await page.getByRole('button', { name: 'Compilar y probar' }).click();
	const resultado = page.getByRole('region', { name: 'Resultado', exact: true });
	await expect(resultado.getByText(MARCA).first()).toBeVisible();
	await expect.poll(() => (app.trabajos.get('J03') as Archivo[] | undefined)?.[0]?.codigo).toBe(PROGRAMA);

	// Al salir de la página se cuenta el reto, y lo que falte se envía al volver a abrir la partida.
	const lotes = () => app.de('datos_uso_enviar').map(({ lote }) => JSON.parse(String(lote)) as Lote);
	const delTaller = () => lotes().flatMap((l) => l.hechos.filter((h) => h.tipo === 'taller'));
	await page.getByRole('link', { name: 'Salir' }).click();
	await page.waitForURL(/\/distrito\/3$/);
	await page.goto('/plano');
	await expect.poll(delTaller, { timeout: 15_000 }).toMatchObject([
		{
			reto: 'J03',
			compilaciones: 1,
			errores: ['unused_variables'],
			pruebas_pasan: 0,
			pruebas_total: 2,
			resultado: 'dejado'
		}
	]);
	expect(JSON.stringify(app.de('datos_uso_enviar'))).not.toMatch(MARCA);
});

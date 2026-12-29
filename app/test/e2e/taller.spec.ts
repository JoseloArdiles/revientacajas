// El taller (P25), con una app de escritorio de mentira: lo que se ve en cada estado y lo que se le pide a Rust.
// Compilar de verdad se prueba en `test/escritorio/humo.spec.ts`.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import type {
	Archivo,
	Diagnostico,
	EstadoTaller,
	InformeEjecucion,
	InformeReto,
	PruebaHecha
} from '../../src/lib/nucleo/generado/taller.d.ts';
import { ConAvisos, Escritorio } from './escritorio.ts';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, quieta, seExplica, sinConsejos, sinExcepciones } from './recorrido.ts';

const RUSTC = { ruta: 'C:/rustc.exe', rustup: 'C:/', version: 'rustc 1.100.0 (4b1a6d5e2 2026-11-05)' };

const TIPOS: Diagnostico = {
	nivel: 'error',
	codigo: 'E0308',
	mensaje: 'mismatched types',
	archivo: 'src/main.rs',
	linea: 2,
	columna: 9,
	linea_final: 2,
	columna_final: 12,
	texto: 'error[E0308]: mismatched types\n --> src/main.rs:2:9\n  |\n2 |     let a: u32 = "tres";\n  |         ^^^\n',
	partes: [
		{ clase: 'Mensaje', original: 'mismatched types', traduccion: 'Los tipos no coinciden.', en: 0 }
	],
	ficha: {
		codigo: 'E0308',
		titulo: 'Los tipos no coinciden',
		articulo: 'Donde se espera un tipo, no se pone otro.',
		libro: '3.2',
		arreglos: [{ texto: 'Escribe un valor de ese tipo.', coste: 'ninguno' }]
	}
};

const AVISO: Diagnostico = {
	nivel: 'warning',
	codigo: 'unused_variables',
	mensaje: 'unused variable: `x`',
	archivo: 'src/main.rs',
	linea: 1,
	columna: 1,
	texto: 'warning: unused variable: `x`\n',
	partes: [{ clase: 'Mensaje', original: 'unused variable', traduccion: 'La variable `x` no se usa.', en: 0 }]
};

const ejecutado = (cambios: Partial<InformeEjecucion> = {}): InformeEjecucion => ({
	parado: false,
	error: null,
	rechazo: null,
	compila: true,
	diagnosticos: [],
	ejecucion: { salida: 'Hola, Herrumbre\n', errores: '', fin: { tipo: 'termina' }, ms: 3 },
	ms_compilacion: 400,
	...cambios
});

/** `fill` deja vacío el editor en Firefox, y el taller solo existe en la app de escritorio, que nunca lo es. */
const SIN_FIREFOX = 'El taller no se abre nunca en Firefox, y ahí las pruebas no pueden pegar el código entero';

/** Cambia el código como quien lo pega. */
async function escribir(page: Page, codigo: string) {
	await page.getByRole('textbox', { name: 'Tu código' }).fill(codigo);
}

/** La historia no es lo que se prueba aquí: la escena que salga, se salta. Pueden venir varias seguidas. */
async function sinEscenas(page: Page) {
	const saltar = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(saltar, () => saltar.click(), { noWaitAfter: true });
	return () => page.removeLocatorHandler(saltar);
}

async function sinFallosDeAxe(page: Page) {
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`)).toEqual([]);
}

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	sinExcepciones(page);
});

/** Entra y espera al editor, que llega después y empuja lo que tiene debajo: un clic de antes puede caer al lado. */
async function alEditor(page: Page, ruta: string) {
	await page.goto(ruta);
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toBeVisible();
}

test('en la web se dice dónde está, y la caja del distrito se monta por piezas', async ({ page }) => {
	await page.goto('/taller');
	await expect(page.getByText('Solo está en la versión de escritorio')).toBeVisible();
	await page.getByRole('link', { name: 'Versión de escritorio' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Versión de escritorio' })).toBeVisible();
	await sinFallosDeAxe(page);

	const partida = partidaEnLaParada(4, 'Rosa', { sinLaUltima: true });
	await entrarCon(page, partida, '/distrito/3/caja/J03/taller');
	await page.waitForURL('**/caja/J03/rueda/1');
});

test('se prepara con un botón, y siempre después de confirmarlo', async ({ page }) => {
	const app = await Escritorio.en(page, {
		preparar_taller: () => {
			app.estado = { tipo: 'Listo', rustc: RUSTC };
			return new ConAvisos(["info: downloading component 'rust-std'"], 'bien');
		}
	});
	app.estado = { tipo: 'FaltaObjetivo', rustc: RUSTC };
	await page.goto('/taller/preparar');
	await expect(page.getByText('Rust encontrado: rustc 1.100.0')).toBeVisible();
	await expect(page.getByTestId('taller')).toHaveText('Taller sin preparar');
	await sinFallosDeAxe(page);

	await page.getByRole('button', { name: 'Preparar el taller' }).click();
	const dialogo = page.getByRole('dialog', { name: '¿Preparar el taller?' });
	await dialogo.getByRole('button', { name: 'Ahora no' }).click();
	await expect(dialogo).toBeHidden();
	expect(app.de('preparar_taller')).toHaveLength(0);

	await page.getByRole('button', { name: 'Preparar el taller' }).click();
	await dialogo.getByRole('button', { name: 'Preparar el taller' }).click();
	await expect(page.getByText("info: downloading component 'rust-std'")).toBeVisible();
	await expect(page.getByText('Taller listo.')).toBeVisible();
	await page.getByRole('link', { name: 'Ir al taller' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'El taller' })).toBeVisible();
});

test('sin Rust, con uno antiguo o si falla, se dice qué hacer', async ({ page }) => {
	const app = await Escritorio.en(page, {
		preparar_taller: () => Promise.reject('error: could not download file')
	});
	const mirar = async (estado: EstadoTaller) => {
		app.estado = estado;
		await page.getByRole('button', { name: 'Comprobar otra vez' }).click();
	};
	app.estado = { tipo: 'SinRust' };
	await page.goto('/taller/preparar');
	await expect(page.getByText('No encontramos Rust en este equipo.')).toBeVisible();
	await expect(page.locator('main ol li')).toHaveCount(4);
	await sinFallosDeAxe(page);

	await mirar({ tipo: 'RustAntiguo', rustc: { ...RUSTC, version: 'rustc 1.79.0 (129f3b996 2024-06-10)' } });
	await expect(page.getByText('Tu Rust es la versión 1.79.')).toBeVisible();
	await expect(page.getByText('rustup update')).toBeVisible();

	await mirar({ tipo: 'FaltaObjetivo', rustc: RUSTC });
	await page.getByRole('button', { name: 'Preparar el taller' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Preparar el taller' }).click();
	await expect(page.getByText('error: could not download file')).toBeVisible();
	await expect(page.getByRole('heading', { name: 'No se ha podido preparar el taller' })).toBeVisible();
});

test('práctica libre: se escribe, se guarda, se compila y se ejecuta', async ({ page, browserName }) => {
	test.skip(browserName === 'firefox', SIN_FIREFOX);
	let toca = ejecutado({ compila: false, ejecucion: null, diagnosticos: [TIPOS] });
	const app = await Escritorio.en(page, {
		etapas_del_taller: () => [],
		probar_programa: () => toca,
		comprobar_codigo: () => ({ ...toca, firmas: [], nota: null, ms: 80 })
	});
	await page.goto('/taller');
	await expect(page.getByTestId('taller')).toHaveText('Taller listo');
	const programa = 'fn main() {\n    let a: u32 = "tres";\n}\n';
	await escribir(page, programa);
	// Se comprueba solo un rato después, y se guarda.
	await expect(page.getByText('1 error. Línea 2: Los tipos no coinciden.')).toBeVisible();
	await expect.poll(() => app.trabajos.get('libre')?.[0]?.codigo).toBe(programa);

	const compilar = page.getByRole('button', { name: 'Compilar y ejecutar' });
	const resultado = page.getByRole('region', { name: 'Resultado', exact: true });
	await compilar.click();
	await expect(resultado.getByRole('status')).toHaveText('Tu programa no compila: 1 error.');
	await expect(page.getByRole('region', { name: 'Ficha del Escribano: artículo E0308' })).toBeVisible();
	await sinFallosDeAxe(page);

	// Uno que pregunta: se ejecuta otra vez con lo que se ha tecleado.
	toca = ejecutado({
		diagnosticos: [AVISO],
		ejecucion: { salida: '¿Cuántas?\n', errores: '', fin: { tipo: 'espera_entrada' }, ms: 2 }
	});
	await compilar.click();
	await expect(resultado.getByRole('status')).toHaveText('Tu programa espera que escribas algo.');
	await expect(resultado.getByText('Nota al margen.')).toBeVisible();
	toca = ejecutado();
	await page.getByLabel('Tu programa espera que escribas algo').fill('3');
	await page.keyboard.press('Enter');
	await expect(resultado.getByText('Hola, Herrumbre')).toBeVisible();
	await expect(resultado.getByRole('status')).toHaveText('Tu programa terminó sin errores.');
	expect(app.de('probar_programa').at(-1)).toMatchObject({ escrito: '3\n' });

	// Con Ctrl + Intro también, y al volver sigue ahí. Restaurarlo pide permiso.
	await page.getByRole('textbox', { name: 'Tu código' }).press('Control+Enter');
	await expect.poll(() => app.de('probar_programa').length).toBe(4);
	await page.reload();
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toContainText('"tres"');
	await page.getByRole('button', { name: 'Restaurar el original' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Restaurar el original' }).click();
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toContainText('Herrumbre');
	expect(app.trabajos.has('libre')).toBe(false);
});

test('lo que se cambia en otro editor vuelve al volver', async ({ page }) => {
	const app = await Escritorio.en(page, { etapas_del_taller: () => [] });
	await alEditor(page, '/taller');
	await page.getByRole('button', { name: 'Abrir en mi editor' }).click();
	await expect(page.getByText('Abierto en Visual Studio Code.')).toBeVisible();
	app.trabajos.set('libre', [{ ruta: 'src/main.rs', codigo: 'fn main() {}\n// Desde fuera.\n' }]);
	await page.evaluate(() => window.dispatchEvent(new Event('focus')));
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toContainText('Desde fuera.');
	await expect(page.getByText('Aquí está lo que has cambiado en tu editor.')).toBeVisible();
});

test('desde el repaso de una parada se va al taller y se vuelve al mismo repaso', async ({ page }) => {
	await Escritorio.en(page, { etapas_del_taller: () => [] }, partidaEnLaParada(3, 'Rosa', { haceDias: 40 }));
	await sinConsejos(page);
	await page.goto('/repaso?parada=1');
	const jugador = new Jugador(page, 1);
	const alTaller = page.getByRole('button', { name: 'Probarlo en el taller' });
	const donde = page.getByText(/Rueda \d+ de \d+\./).first();
	for (let i = 0; i < 8; i++) {
		await jugador.contestar(true);
		await seExplica(page);
		if (await alTaller.isVisible()) break;
		await jugador.boton('Siguiente rueda').click();
	}
	const total = /de (\d+)\./.exec(await donde.innerText())?.[1];
	await alTaller.click();
	await page.getByRole('link', { name: 'Volver a la caja' }).click();
	await expect(page).toHaveURL(/\/repaso\?parada=1$/);
	await expect(donde).toContainText(`de ${total}.`);
});

test('taparse la ventana no pisa lo que se ha guardado en el otro editor', async ({ page }) => {
	const app = await Escritorio.en(page, { etapas_del_taller: () => [] });
	await alEditor(page, '/taller');
	await page.getByRole('button', { name: 'Abrir en mi editor' }).click();
	await expect(page.getByText('Abierto en Visual Studio Code.')).toBeVisible();
	const fuera = 'fn main() {}\n// Desde fuera.\n';
	app.trabajos.set('libre', [{ ruta: 'src/main.rs', codigo: fuera }]);
	// Se minimiza (o se cierra) sin haber vuelto antes a ella.
	const visibilidad = (como: string) =>
		page.evaluate((v) => {
			Object.defineProperty(document, 'visibilityState', { value: v, configurable: true });
			document.dispatchEvent(new Event('visibilitychange'));
		}, como);
	await visibilidad('hidden');
	await page.waitForTimeout(300);
	expect(app.trabajos.get('libre')?.[0]?.codigo).toBe(fuera);
	await visibilidad('visible');
	await page.evaluate(() => window.dispatchEvent(new Event('focus')));
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toContainText('Desde fuera.');
});

test('una etapa se ejecuta, pasa sus pruebas y cuenta para el expediente', async ({ page }) => {
	const etapa = 'etapa11_pruebas';
	const apunte = { tipo: 'Etapa', etapa };
	const propia = (nombre: string, bien: boolean) => ({
		prueba: { nombre, linea: 3, columna: 1, archivo: 'src/main.rs', panico: { tipo: 'ninguno' }, ignorada: false },
		resultado: bien ? { tipo: 'Pasa' } : { tipo: 'Panico', mensaje: 'no son iguales', linea: 9 },
		explicacion: bien ? 'Pasa' : 'Pánico en la línea 9: no son iguales',
		cargo_test: null
	});
	const informe = (propias: unknown[]) => ({
		etapa,
		superado: false,
		nota: null,
		informe: ejecutado(propias.length ? { ejecucion: null } : {}),
		propias,
		apunte
	});
	const app = await Escritorio.en(page, {
		etapas_del_taller: () => [
			{ id: etapa, numero: 11, titulo: 'Pruebas, o el ensayo del golpe', con_azar: true, con_pruebas: true }
		],
		copia_de_etapa: () => 'fn main() {}\n',
		ejecutar_etapa: () => informe([]),
		probar_etapa: () => informe([propia('acierta', true), propia('falla', false)])
	});
	await alEditor(page, '/taller');
	await page.getByRole('link', { name: 'Pruebas, o el ensayo del golpe' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Etapa 11' })).toBeVisible();
	const resultado = page.getByRole('region', { name: 'Resultado', exact: true });
	await page.getByRole('button', { name: 'Ejecutar la etapa' }).click();
	await expect(resultado.getByRole('status')).toHaveText('La etapa terminó sin errores.');
	await page.getByRole('button', { name: 'Pasar las pruebas' }).click();
	await expect(resultado.getByRole('status')).toHaveText('1 de 2 pruebas pasan.');
	// La que falla va delante, con el motivo.
	await expect(resultado.getByRole('listitem').first()).toContainText('Pánico en la línea 9');
	await sinFallosDeAxe(page);
	expect(app.de('probar_etapa')).toEqual([{ etapa, codigo: 'fn main() {}\n' }]);
	await page.goto('/taller/etapa/15');
	await expect(page.getByRole('heading', { name: 'Esta página no existe en Herrumbre' })).toBeVisible();
});

test('el fallo de una etapa que ya se ha dejado no sale en la siguiente', async ({ page }) => {
	const una = (numero: number) => ({ id: `etapa${numero}`, numero, titulo: `La ${numero}`, con_azar: false, con_pruebas: false });
	let fallar = () => {};
	await Escritorio.en(page, {
		etapas_del_taller: () => [una(1), una(2)],
		copia_de_etapa: ({ etapa }: { etapa: string }) =>
			etapa === 'etapa1' ? 'fn main() {}\n' : new Promise((_, no) => (fallar = () => no('No se puede leer.')))
	});
	await alEditor(page, '/taller/etapa/1');
	await page.getByRole('link', { name: 'Etapa 2' }).click();
	await expect(page.getByRole('heading', { level: 1, name: 'Etapa 2' })).toBeVisible();
	await expect(page.getByText('Abriendo la etapa…')).toBeVisible();
	await page.waitForTimeout(300);
	await page.goBack();
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toBeVisible();
	fallar();
	await page.waitForTimeout(300);
	await expect(page.getByRole('textbox', { name: 'Tu código' })).toBeVisible();
	await expect(page.getByText('No se ha podido abrir esta etapa')).toHaveCount(0);
});

test('la caja del distrito se escribe, se pone a prueba y se abre', async ({ page, browserName }) => {
	test.skip(browserName === 'firefox', SIN_FIREFOX);
	const plantilla = 'fn bonus(intentos: u32) -> u32 {\n    todo!()\n}\n';
	const buena: Archivo = { ruta: 'src/main.rs', codigo: 'fn bonus(intentos: u32) -> u32 {\n    intentos * 10\n}\n' };
	const prueba = (nombre: string, bien: boolean): PruebaHecha => ({
		nombre,
		visible: true,
		resultado: bien ? { tipo: 'Pasa', ms: 1 } : { tipo: 'Falla', obtenido: '0', esperado: '40' },
		explicacion: bien ? 'Pasa' : 'Se esperaba 40 y tu función dejó 0',
		distinto: null
	});
	const informe = (bien: boolean): InformeReto => ({
		reto: 'J03',
		superado: bien,
		parado: false,
		error: null,
		rechazo: null,
		compila: true,
		diagnosticos: bien ? [] : [AVISO, { ...AVISO, linea: 7 }],
		firmas: [],
		nota: null,
		pruebas: [prueba('Si el reparto es exacto, no sobra nada', true), prueba('Con 4 intentos, 40 monedas', bien)],
		propias: [],
		chapuzas: bien ? [{ nombre: 'Se olvida de lo que sobra', descubierta: true, por: 'tests::con_resto' }] : [],
		atraco: null,
		solucion: bien ? [buena] : [],
		ms_compilacion: 500,
		ms_total: 700,
		apunte: { tipo: 'Escrito', reto: 'J03', superado: bien, compilaciones: 2, pruebas_propias: 0 }
	});
	const app = await Escritorio.en(
		page,
		{
			reto_del_taller: () => ({
				id: 'J03',
				forma: 'funciones',
				firmas: ['fn bonus(intentos: u32) -> u32'],
				archivos: [{ ruta: 'src/main.rs', codigo: plantilla }],
				hechos: [],
				archivos_libres: false,
				visibles: [{ nombre: 'Con 4 intentos, 40 monedas', codigo: 'comparar(bonus(4), 40);\n', programa: null }],
				ocultas: 1,
				pruebas_propias: 0,
				chapuzas: 0
			}),
			probar_reto: ({ archivos }: { archivos: Archivo[] }) =>
				new ConAvisos(
					[{ tipo: 'Compilando' }, { tipo: 'Probando', numero: 1, total: 2 }],
					informe(archivos[0]!.codigo === buena.codigo)
				)
		},
		partidaEnLaParada(4, 'Rosa', { sinLaUltima: true })
	);
	await sinConsejos(page);
	const conEscenas = await sinEscenas(page);
	// Con el taller listo, seguir lleva a escribirla. Antes sale lo que toque de la historia.
	await page.goto('/distrito/3');
	await page.getByRole('link', { name: 'Empezar la caja del distrito' }).click();
	await page.waitForURL('**/caja/J03/taller');
	await expect(page.getByRole('heading', { name: 'Las herramientas del cerrajero' })).toBeVisible();
	await expect(page.getByText('son 2 en total')).toBeVisible();
	// La del final no puede tapar el resultado: espera a que se salga del resumen.
	await conEscenas();
	await page.getByRole('button', { name: 'Pedir pista al Tuerto' }).click();
	await expect(page.getByText('Las tres firmas prometen')).toBeVisible();

	const probar = page.getByRole('button', { name: 'Compilar y probar' });
	const resultado = page.getByRole('region', { name: 'Resultado', exact: true });
	await probar.click();
	await expect(resultado.getByRole('status')).toHaveText(
		'1 de 2 pruebas pasan. Falla «Con 4 intentos, 40 monedas».'
	);
	await expect(resultado.getByRole('listitem').first()).toContainText('Se esperaba 40');
	// El mismo aviso en dos líneas es una sola nota.
	await expect(resultado.getByRole('group')).toHaveCount(1);
	await expect(resultado.getByRole('group')).toContainText(`: líneas ${AVISO.linea} y 7`);
	await sinFallosDeAxe(page);

	await escribir(page, buena.codigo);
	await probar.click();
	await expect(resultado.getByRole('status')).toHaveText('Conforme. Doy fe.');
	await expect(page.getByRole('heading', { name: 'Cómo lo hizo el Jefe' })).toBeVisible();
	await expect(resultado.getByText('Se olvida de lo que sobra: la descubre tests::con_resto.')).toBeVisible();
	await sinFallosDeAxe(page);
	expect(app.trabajos.get('J03')).toEqual([buena]);
	await page.getByRole('link', { name: 'Ver lo que te llevas' }).click();
	await expect(page.getByText('La has escrito entera')).toBeVisible();
	await expect(page.getByText(/Botín de la caja: \d+ monedas/)).toBeVisible();
	await expect(page.getByText('Calle de los Oficios: parada terminada.')).toBeVisible();
});

test('si falta preparar el taller, la caja se monta por piezas', async ({ page }) => {
	const app = await Escritorio.en(page, {}, partidaEnLaParada(4, 'Rosa', { sinLaUltima: true }));
	app.estado = { tipo: 'SinRust' };
	await sinConsejos(page);
	await sinEscenas(page);
	await page.goto('/distrito/3');
	await page.getByRole('link', { name: 'Empezar la caja del distrito' }).click();
	await page.waitForURL('**/caja/J03/rueda/*');
});

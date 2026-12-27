// Las cajas de distrito que se escriben, jugadas en la app de verdad con el `rustc` del equipo: tal como vienen, con un
// error de los que se cometen en esa parada, con código que compila y no hace lo que se pide, y bien.
//
// Cómo compilar y lanzar: mira `playwright.escritorio.config.ts`.
import type { Page } from '@playwright/test';
import { partidaEnLaParada } from '../e2e/jugador.ts';
import { sinConsejos } from '../e2e/recorrido.ts';
import { expect, test } from './app.ts';
import { conPartida, delJefe, saltarEscenas, traeLaParada } from './en-el-taller.ts';

interface Prueba {
	/** Lo que se cambia en el código del Jefe… */
	cambia: [buscar: string, poner: string];
	/** …y en qué archivo suyo. */
	en?: string;
	/** Lo que contesta entonces el taller. */
	dice: string;
	/** Una línea que tiene que salir más abajo. */
	ademas?: string;
}

interface Caja {
	reto: string;
	parada: number;
	/** Lo que contesta el taller si se prueba sin tocar nada. */
	plantilla: string;
	mal: Prueba[];
}

const CAJAS: Caja[] = [
	{
		reto: 'J03',
		parada: 3,
		plantilla: '0 de 7 pruebas pasan. Falla «900 monedas entre 3: 300 para cada uno».',
		mal: [
			{
				cambia: ['botin / ladrones\n', 'botin / ladrones;\n'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['intentos * 10', 'intentos + 10'],
				dice: '5 de 7 pruebas pasan. Falla «Con 4 intentos sin gastar, 40 monedas».'
			}
		]
	},
	{
		reto: 'J04',
		parada: 4,
		plantilla: '0 de 4 pruebas pasan. Falla «Los quince pisos, uno por línea y en orden».',
		mal: [
			{
				cambia: ['{piso}', '{pisos}'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['1..=15', '1..15'],
				dice: '0 de 4 pruebas pasan. Falla «Los quince pisos, uno por línea y en orden».'
			}
		]
	},
	{
		reto: 'J05',
		parada: 5,
		plantilla: '0 de 7 pruebas pasan. Falla «Los relojes pesan 7».',
		mal: [
			{
				cambia: ['(bulto, peso)', '(bulto, bulto.len())'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['" [sellado]"', '"[sellado]"'],
				dice: '5 de 7 pruebas pasan. Falla «El sello va detrás».'
			}
		]
	},
	{
		reto: 'J06',
		parada: 6,
		plantilla: '0 de 5 pruebas pasan. Falla «Una mochila vacía no tiene herramientas».',
		mal: [
			{
				cambia: ['mochila.push_str(nueva)', 'mochila.push(nueva)'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['.count() + 1', '.count()'],
				dice: '1 de 5 pruebas pasan. Falla «La primera herramienta va sin coma».'
			}
		]
	},
	{
		reto: 'J07',
		parada: 6,
		plantilla: '0 de 5 pruebas pasan. Falla «La última de dos palabras».',
		mal: [
			{
				cambia: ['return &texto[i..]', 'return texto[i..]'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['&texto[i..]', '&texto[i - 1..]'],
				dice: '2 de 5 pruebas pasan. Falla «La última de dos palabras».'
			}
		]
	},
	{
		reto: 'J08',
		parada: 7,
		plantilla: '0 de 9 pruebas pasan. Falla «Con su código, se abre».',
		mal: [
			{
				cambia: ['probar(&mut self', 'probar(&self'],
				dice: 'Tu código no compila: 2 errores.'
			},
			{
				cambia: ['self.intentos -= 1;', ''],
				dice: '3 de 9 pruebas pasan. Falla «Con otro código, no se abre y gasta un intento».'
			}
		]
	},
	{
		reto: 'J09',
		parada: 8,
		plantilla: '0 de 8 pruebas pasan. Falla «Sin ruido, sigue apagada».',
		mal: [
			{
				cambia: ['            Self::Policia => Self::Policia,\n', ''],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['segundos >= 2', 'segundos > 2'],
				dice: '6 de 8 pruebas pasan. Falla «Tres segundos sonando y llega la policía».'
			}
		]
	},
	{
		reto: 'J10',
		parada: 9,
		plantilla: '7 de 8 pruebas pasan. Falla «Cada departamento tiene su .rs, dado de alta en src/main.rs».',
		mal: [
			{
				cambia: ['cliente.dinero()', 'cliente.dinero'],
				en: 'src/tienda.rs',
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['precio > self.dinero', 'precio >= self.dinero'],
				en: 'src/banda.rs',
				dice: '7 de 8 pruebas pasan. Falla «Con el dinero justo, se puede pagar».'
			},
			{
				cambia: ['    dinero: u32,', '    pub dinero: u32,'],
				en: 'src/banda.rs',
				dice: '7 de 8 pruebas pasan. Falla «Desde fuera de banda, el campo dinero está cerrado».'
			}
		]
	},
	{
		reto: 'J11',
		parada: 10,
		plantilla: '0 de 7 pruebas pasan. Falla «Si nadie ha contado, sale vacío».',
		mal: [
			{
				cambia: ['apodo.to_string()', '*apodo'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['or_insert(0) += bultos', 'or_insert(0) = *bultos'],
				dice: '4 de 7 pruebas pasan. Falla «Suma lo de cada nombre».'
			}
		]
	},
	{
		reto: 'J12',
		parada: 11,
		plantilla: '0 de 11 pruebas pasan. Falla «Tres dígitos distintos, con un espacio y un Intro de más».',
		mal: [
			{
				cambia: ['c.to_digit(10).ok_or(motivo)?', 'c.to_digit(10)?'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['texto.trim().chars()', 'texto.chars()'],
				dice: '7 de 11 pruebas pasan. Falla «Tres dígitos distintos, con un espacio y un Intro de más».'
			}
		]
	},
	{
		reto: 'J13',
		parada: 12,
		plantilla: '0 de 12 pruebas pasan. Falla «El estetoscopio dice el primer dígito».',
		mal: [
			{
				cambia: ["    fn tecla(&self) -> char { 'r' }\n", ''],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['caja.intentos += 3', 'caja.intentos += 2'],
				dice: '9 de 12 pruebas pasan. Falla «El silenciador suma tres intentos, y los dice».'
			}
		]
	},
	{
		reto: 'J14',
		parada: 13,
		plantilla: '0 de 9 pruebas pasan. Falla «Una línea la lleva, y otra casi».',
		mal: [
			{
				cambia: ["contenido: &'a str", 'contenido: &str'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['linea.contains', 'linea.starts_with'],
				dice: '3 de 9 pruebas pasan. Falla «Una línea la lleva, y otra casi».'
			}
		]
	},
	{
		reto: 'J15',
		parada: 14,
		plantilla: '0 de 1 prueba pasa.',
		mal: [
			{
				cambia: ['(3, 0));', '(3, "0"));'],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: ['(3, 1));', '(3, 2));'],
				dice: '2 de 3 pruebas pasan.'
			},
			{
				cambia: ['#[should_panic(expected = "cero ladrones")]', '#[should_panic]'],
				dice: 'Las 3 pruebas pasan, pero se cuela 1 de las 3 chapuzas.',
				ademas: 'No comprueba el cero, y para por otro motivo: no la descubre ninguna prueba.'
			}
		]
	},
	{
		reto: 'J16',
		parada: 15,
		plantilla: '0 de 7 pruebas pasan. Falla «Cuenta solo las abiertas».',
		mal: [
			{
				cambia: ['        .collect()\n', ''],
				dice: 'Tu código no compila: 1 error.'
			},
			{
				cambia: [
					'cajas.iter().filter(|c| c.1).count()',
					'let mut n = 0;\n    for c in cajas {\n        if c.1 {\n            n += 1;\n        }\n    }\n    n'
				],
				dice: 'En este reto no puede salir for, y está en la línea 3. Lo pide el enunciado: el mismo trabajo se puede hacer de otra manera.'
			},
			{
				cambia: ['b.1.cmp(&a.1)', 'a.1.cmp(&b.1)'],
				dice: '4 de 7 pruebas pasan. Falla «Ordena de más a menos y pone los puestos».'
			}
		]
	}
];

/** Marcas del contenido que se hayan quedado sin convertir, en lo que se lee fuera del código. */
const restos = (page: Page) =>
	page.locator('main').evaluate((main) => {
		const copia = main.cloneNode(true) as HTMLElement;
		const codigo = 'code, pre, .cm-editor, svg, textarea, button, [translate="no"]';
		for (const n of copia.querySelectorAll(codigo)) n.remove();
		return copia.textContent?.match(/.{0,40}(`|\[\[|\]\]|\*\*|undefined|NaN|\{\w+\}|:::).{0,40}/g) ?? [];
	});

for (const { reto, parada, plantilla, mal } of CAJAS) {
	test(`${reto} se escribe en el taller: explica lo que falla, y se abre cuando está bien`, async ({ app }, info) => {
		test.skip(!traeLaParada(parada), `La parada ${parada} todavía no se publica`);
		test.skip(info.repeatEachIndex > 0, 'Con una vez basta');
		const { pagina } = app;
		await conPartida(app, partidaEnLaParada(parada + 1, 'Rosa', { antesDe: reto }));
		await sinConsejos(pagina);
		await pagina.evaluate((n) => location.assign(`/distrito/${n}`), parada);
		const seguir = pagina.getByRole('link', { name: /^(Seguir en |Empezar la caja del distrito)/ });
		await saltarEscenas(pagina, () => seguir.isVisible());
		await seguir.click();
		const editor = pagina.getByRole('textbox', { name: 'Tu código' });
		await saltarEscenas(pagina, () => editor.isVisible());
		expect(new URL(pagina.url()).pathname).toBe(`/distrito/${parada}/caja/${reto}/taller`);

		const resultado = pagina.getByRole('region', { name: 'Resultado', exact: true });
		const probar = async (dice: string): Promise<string[]> => {
			await pagina.getByRole('button', { name: 'Compilar y probar' }).click();
			// Dos intentos seguidos nunca acaban igual: si sale lo que se espera, es de este.
			await expect(resultado.getByRole('status').first()).toHaveText(dice, { timeout: 60_000 });
			expect(await restos(pagina)).toEqual([]);
			const lineas = (await resultado.innerText()).split('\n').map((l) => l.trim());
			// Los pánicos de cada día se cuentan en español, y cada motivo y cada nota salen una vez.
			expect(lineas.join('\n')).not.toMatch(/not yet implemented|(left|right):|unused/);
			const motivos = lineas.filter((l) => /^(Línea \d|Nota al margen)/.test(l));
			expect(motivos).toEqual([...new Set(motivos)]);
			return lineas;
		};
		const escribir = async (archivos: Map<string, string>) => {
			for (const [ruta, codigo] of archivos) {
				if (archivos.size > 1) {
					await pagina.getByRole('button', { name: new RegExp(`^${ruta.replace('.', '\\.')}`) }).click();
				}
				await editor.fill(codigo);
			}
		};

		const alEmpezar = (await probar(plantilla)).join('\n');
		// La de `J10` está escrita entera: lo que hay que hacer es repartirla en archivos.
		if (reto !== 'J10') expect(alEmpezar).toMatch(/ínea \d+: todavía hay un todo!\(\)\. Falta escribir esa parte\./);
		const bueno = delJefe(parada, reto);
		for (const { cambia, en = 'src/main.rs', dice, ademas } of mal) {
			const malo = new Map(bueno).set(en, bueno.get(en)!.replace(...cambia));
			expect(malo.get(en)).not.toBe(bueno.get(en));
			await escribir(malo);
			const lineas = await probar(dice);
			if (ademas) expect(lineas).toContain(ademas);
		}
		await escribir(bueno);
		await probar('Conforme. Doy fe.');
		await pagina.getByRole('link', { name: 'Ver lo que te llevas' }).click();
		await saltarEscenas(pagina, () => pagina.getByText('La has escrito entera').isVisible());
		expect(await restos(pagina)).toEqual([]);
	});
}

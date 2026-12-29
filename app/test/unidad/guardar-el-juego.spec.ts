// «Guardar el juego en este equipo» (plan 5.14.2 y 6.11.1): qué archivos pide cada navegador, cuánto pesan, y qué pasa si
// se para, si falla uno o si se acaba el sitio. Con el service worker de verdad, en `test/despliegue/sin-conexion.spec.ts`.
import { readFileSync, statSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { SONIDO_POR_DEFECTO } from '../../src/lib/audio/ajustes-sonido.ts';
import { MANIFIESTO } from '../../src/lib/audio/manifiesto.ts';
import { PESOS } from '../../src/lib/audio/pesos.ts';
import { guardable, limpiar } from '../../src/lib/cache-de-recursos.ts';
import { RENDERS, type Escala, type Formato, type TipoDeCaja } from '../../src/lib/caja/apertura.ts';
import {
	bajar,
	delArte,
	delSonido,
	losQueFaltan,
	megas,
	peso,
	type Archivo,
	type Traer
} from '../../src/lib/guardar-el-juego.ts';

const enStatic = (ruta: string) => new URL(`../../static${ruta}`, import.meta.url);
const deVerdad = (ruta: string) => statSync(enStatic(ruta)).size;
const rutas = (archivos: readonly Archivo[]) => archivos.map((a) => a.ruta);

const CAJAS = Object.entries(RENDERS) as [TipoDeCaja, { base: string; frontal: string }][];
const arte = (imagen: Formato, escala: Escala) =>
	CAJAS.flatMap(([tipo, render]) => {
		const manifiesto = JSON.parse(readFileSync(enStatic(`${render.base}/manifiesto.json`), 'utf8'));
		return delArte(tipo, render, manifiesto, { imagen, escala });
	});

test.describe('el arte', () => {
	for (const [imagen, escala] of [['avif', '2x'], ['webp', '1x']] as const) {
		test(`en ${imagen} a ${escala} es solo eso, de noche y de día, y pesa lo que dice`, () => {
			const archivos = arte(imagen, escala);
			expect(new Set(rutas(archivos)).size).toBe(archivos.length);
			for (const { ruta } of archivos) expect(ruta).toMatch(new RegExp(`\\.${imagen}$`));
			// La caja cerrada la elige el navegador en un `<picture>`: va en las dos densidades. Los fotogramas, en una.
			for (const [, { frontal }] of CAJAS) {
				const suyas = rutas(archivos).filter((r) => r.includes(frontal));
				for (const cual of ['noche_1x', 'noche_2x', 'dia_1x', 'dia_2x']) {
					expect(suyas.filter((r) => r.includes(cual)), `${frontal} ${cual}`).toHaveLength(1);
				}
			}
			const fotogramas = rutas(archivos).filter((r) => r.includes('apertura'));
			// La hucha, 16; la caja fuerte, los 12 de la corta; la del distrito, 24. Y cada una, de noche y de día.
			expect(fotogramas).toHaveLength((16 + 12 + 24) * 2);
			for (const ruta of fotogramas) expect(ruta).toContain(`_${escala}_`);
			expect(peso(archivos)).toBeCloseTo(rutas(archivos).reduce((suma, r) => suma + deVerdad(r), 0), 3);
		});
	}
});

test.describe('el sonido', () => {
	const conCapas = { ajustes: SONIDO_POR_DEFECTO, memoria: 8 };
	const unaPista = { ajustes: { ...SONIDO_POR_DEFECTO, musicaCapas: false }, memoria: 8 };

	test('en `pesos.ts` está lo que pesa de verdad cada archivo del manifiesto', () => {
		const nombrados = [...JSON.stringify(MANIFIESTO).matchAll(/\/audio\/[^"]+/g)].map(([ruta]) => ruta);
		expect(Object.keys(PESOS).toSorted()).toEqual([...new Set(nombrados)].toSorted());
		for (const [ruta, bytes] of Object.entries(PESOS)) expect(bytes, ruta).toBe(deVerdad(ruta));
	});

	test('va en un solo formato y sin repetir nada, con lo de todos los lugares', () => {
		for (const sonido of ['webm', 'm4a'] as const) {
			const archivos = delSonido({ sonido, ...conCapas });
			expect(new Set(rutas(archivos)).size).toBe(archivos.length);
			for (const { ruta, bytes } of archivos) {
				expect(ruta).toMatch(new RegExp(`\\.${sonido}$`));
				expect(bytes, ruta).toBeGreaterThan(0);
			}
			for (const { ambiente, sueltos } of Object.values(MANIFIESTO.lugares)) {
				for (const suyo of [ambiente, sueltos]) if (suyo) expect(rutas(archivos)).toContain(suyo.archivos[sonido]);
			}
		}
	});

	test('la música va por capas o en una pista, como la va a pedir el motor', () => {
		const { pista, capas } = MANIFIESTO.lugares.p03!.musica!;
		const porCapas = rutas(delSonido({ sonido: 'webm', ...conCapas }));
		for (const capa of Object.values(capas!)) expect(porCapas).toContain(capa.webm);
		expect(porCapas).not.toContain(pista!.webm);
		// La portada solo tiene una pista.
		expect(porCapas).toContain(MANIFIESTO.lugares.plano!.musica!.pista!.webm);

		for (const equipo of [unaPista, { ...conCapas, memoria: 2 }]) {
			const entera = rutas(delSonido({ sonido: 'webm', ...equipo }));
			expect(entera).toContain(pista!.webm);
			expect(entera).not.toContain(capas!.melodia!.webm);
			// El remate de la apertura suena igual con las dos.
			expect(entera).toContain(capas!.remate!.webm);
		}
	});
});

test('los tamaños se dicen en megas, y si falta algo nunca son cero', () => {
	expect(megas(12.44 * 1024 ** 2)).toBe('12,4');
	expect(megas(900)).toBe('0,1');
	expect(megas(0)).toBe('0');
});

// ---------------------------------------------------------------------------------------------

const DIEZ: Archivo[] = Array.from({ length: 10 }, (_, i) => ({ ruta: `/arte/${i}.avif`, bytes: 100 }));
const conRed = () => true;
const nunca = new AbortController().signal;

/** Baja los diez y dice cómo ha acabado y cuáles han llegado. */
async function probar(traer: Traer, { senal = nunca, archivos = DIEZ, hayRed = conRed } = {}) {
	const llegados: string[] = [];
	const final = await bajar(archivos, senal, ({ ruta }) => llegados.push(ruta), traer, hayRed);
	return { final, llegados };
}

test.describe('al bajarlos', () => {
	test('se piden todos, y nunca más de cuatro a la vez', async () => {
		let ahora = 0;
		let maximo = 0;
		const { final, llegados } = await probar(async () => {
			maximo = Math.max(maximo, ++ahora);
			await new Promise((listo) => setTimeout(listo, 2));
			ahora--;
		});
		expect(final).toBe('entero');
		expect(llegados.toSorted()).toEqual(rutas(DIEZ));
		expect(maximo).toBe(4);
	});

	test('uno que falla no para a los demás, y no se da por guardado', async () => {
		const { final, llegados } = await probar(async (ruta) => {
			if (ruta === '/arte/3.avif') throw new Error('404');
		});
		expect(final).toBe('fallos');
		expect(llegados).toHaveLength(9);
		expect(llegados).not.toContain('/arte/3.avif');
	});

	test('sin red se para enseguida, lo diga el navegador o no', async () => {
		let pedidos = 0;
		const sinRespuesta: Traer = async () => {
			pedidos++;
			throw new TypeError('Failed to fetch');
		};
		expect((await probar(sinRespuesta, { hayRed: () => false })).final).toBe('sin-red');
		// Solo los cuatro que iban ya de camino.
		expect(pedidos).toBe(4);
		// Con wifi, pero sin internet: el navegador cree que hay red, y se nota en que no contesta nadie.
		pedidos = 0;
		expect((await probar(sinRespuesta)).final).toBe('sin-red');
		expect(pedidos).toBeLessThan(DIEZ.length);
	});

	test('una petición suelta que no llega no es quedarse sin red', async () => {
		const { final, llegados } = await probar(async (ruta) => {
			if (ruta === '/arte/0.avif') throw new TypeError('Failed to fetch');
		});
		expect(final).toBe('fallos');
		expect(llegados).toHaveLength(9);
	});

	test('cuando no cabe más se para y lo dice', async () => {
		let sitio = 5;
		const { final, llegados } = await probar(async () => {
			if (sitio-- <= 0) throw new DOMException('No queda sitio', 'QuotaExceededError');
		});
		expect(final).toBe('sin-espacio');
		expect(llegados).toHaveLength(5);
	});

	test('se puede parar, y al seguir solo se piden los que faltan', async () => {
		const guardados = new Set<string>();
		const control = new AbortController();
		const primera = await probar(
			async (ruta) => {
				guardados.add(ruta);
				if (guardados.size === 6) control.abort();
			},
			{ senal: control.signal }
		);
		expect(primera.final).toBe('parado');
		expect(guardados.size).toBeLessThan(DIEZ.length);

		// La caché del navegador, con lo que ha llegado a guardarse.
		const keys = async () => [...guardados].map((ruta) => ({ url: `https://juego.test${ruta}` }));
		Object.assign(globalThis, { caches: { open: async () => ({ keys }) } });
		const faltan = await losQueFaltan(DIEZ);
		expect(peso(faltan)).toBe((DIEZ.length - guardados.size) * 100);
		const { final, llegados } = await probar(async () => {}, { archivos: faltan });
		expect(final).toBe('entero');
		expect([...guardados, ...llegados].toSorted()).toEqual(rutas(DIEZ));
	});
});

test.describe('la caché de recursos', () => {
	const respuesta = (status: number, tipo: string, type = 'basic') =>
		({ status, type, headers: new Headers({ 'content-type': tipo }) }) as Response;

	test('solo se guarda un archivo entero y nuestro, y nunca una página en su lugar', () => {
		expect(guardable(respuesta(200, 'image/avif'))).toBe(true);
		expect(guardable(respuesta(200, 'text/html; charset=utf-8'))).toBe(false);
		expect(guardable(respuesta(206, 'audio/webm'))).toBe(false);
		expect(guardable(respuesta(404, 'image/avif'))).toBe(false);
		expect(guardable(respuesta(200, 'image/avif', 'opaque'))).toBe(false);
	});

	test('al cambiar de versión se va lo que ya no nombra nadie; si no se sabe qué hay, nada', async () => {
		const con = async (nombrados: string[]) => {
			const guardados = new Set(['/arte/a.1111.avif', '/arte/a.2222.avif', '/audio/b.3333.webm']);
			const cache = {
				keys: async () => [...guardados].map((ruta) => ({ url: `https://juego.test${ruta}` }) as Request),
				delete: async (p: RequestInfo | URL) => guardados.delete(new URL((p as Request).url).pathname)
			};
			await limpiar(cache, new Set(nombrados));
			return [...guardados];
		};
		expect(await con(['/arte/a.2222.avif', '/audio/b.3333.webm', '/arte/nuevo.4444.avif'])).toEqual([
			'/arte/a.2222.avif',
			'/audio/b.3333.webm'
		]);
		expect(await con([])).toHaveLength(3);
	});
});

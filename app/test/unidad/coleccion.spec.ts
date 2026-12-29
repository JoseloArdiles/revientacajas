// Cómo se pintan los cosméticos (`lib/coleccion`), contra los que hay en el contenido: ninguno sin su dibujo, ninguno
// igual que otro y, donde se escribe encima, que se lea.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { FORRO_DE_SERIE, INTERFACES, INTERFAZ_DE_SERIE, PLACA_DE_SERIE, PLACAS, TERCIOPELOS } from '../../src/lib/coleccion/piezas.ts';
import { MARCOS } from '../../src/lib/coleccion/marcos.ts';
import { MECANISMOS } from '../../src/lib/coleccion/mecanismos.ts';
import { ESMALTE_DE_SERIE, ESMALTES, TELAS } from '../../src/lib/coleccion/pinturas.ts';
import { SECCIONES, SOLO_SE_GANAN } from '../../src/lib/coleccion/secciones.ts';
import { initSync, Motor } from '../../src/lib/nucleo/generado/nucleo.js';

const leer = (ruta: string) => readFileSync(new URL(`../../${ruta}`, import.meta.url), 'utf8');

const fichas = leer('../contenido/cosmeticos.toml').split('[[cosmetico]]').slice(1);
const deLaCategoria = (cual: string) =>
	fichas
		.filter((c) => c.includes(`categoria = "${cual}"`))
		.map((c) => /^id = "(\w+)"$/m.exec(c)![1]!)
		.sort();

/** Lo que pinta la tienda. De Ferro, las portadas y las anillas responden sus propias pruebas. */
const PINTADOS: [string, Record<string, unknown>][] = [
	['esmalte_dial', ESMALTES],
	['panuelo', TELAS],
	['placa', PLACAS],
	['marco', MARCOS],
	['sonido_dial', MECANISMOS],
	['terciopelo', TERCIOPELOS],
	['esmalte_interfaz', INTERFACES]
];

for (const [categoria, dibujos] of PINTADOS) {
	test(`${categoria}: cada uno del catálogo tiene su dibujo, no sobra ninguno y no hay dos iguales`, () => {
		expect(Object.keys(dibujos).sort()).toEqual(deLaCategoria(categoria));
		const distintos = new Set(Object.values(dibujos).map((d) => JSON.stringify(d)));
		expect(distintos.size).toBe(Object.keys(dibujos).length);
		expect(JSON.stringify(dibujos)).not.toMatch(/NaN|undefined/);
	});
}

test('lo que se lleva sin comprar nada está entre lo que se pinta', () => {
	expect(ESMALTES).toHaveProperty(ESMALTE_DE_SERIE);
	expect(PLACAS).toHaveProperty(PLACA_DE_SERIE);
	expect(TERCIOPELOS).toHaveProperty(FORRO_DE_SERIE);
});

test('todo lo que tiene precio tiene su sección en el mercado, menos las obras, que se pagan en la ciudad', () => {
	const conPrecio = fichas.filter((c) => /^precio = /m.test(c)).map((c) => /^categoria = "(\w+)"$/m.exec(c)![1]!);
	const secciones = SECCIONES.map((s) => s.categoria as string);
	expect([...new Set(conPrecio)].filter((c) => c !== 'obra').sort()).toEqual([...secciones].sort());
	// Y lo que solo se gana no sale en el mercado.
	for (const { categoria } of SOLO_SE_GANAN) expect(conPrecio).not.toContain(categoria);
	const direcciones = [...SECCIONES, ...SOLO_SE_GANAN].map((s) => s.ver);
	expect(new Set(direcciones).size).toBe(direcciones.length);
});

// --- Lo que se escribe encima se lee ----------------------------------------------------------------------

/** Los colores base, tal como están escritos: `--placa` → `#E2BC5E`. */
const tokens = new Map(
	[...leer('src/lib/tema/tokens.css').split('\n}')[0]!.matchAll(/^\t(--[\w-]+): ([^;]+);/gm)].map(
		([, nombre, valor]) => [nombre!, valor!]
	)
);

/** El color de día y el de noche, en rojo, verde y azul. */
function dosModos(color: string): number[][] {
	const nombre = /^var\((--[\w-]+)\)$/.exec(color)?.[1];
	if (nombre) return dosModos(tokens.get(nombre)!);
	const modos = /^light-dark\((#\w{6}), (#\w{6})\)$/.exec(color)?.slice(1) ?? [color, color];
	return modos.map((hex) => {
		expect(hex, color).toMatch(/^#[\da-f]{6}$/i);
		return [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
	});
}

/** El contraste de WCAG entre dos colores. */
function contraste(uno: number[], otro: number[]): number {
	const luz = (rgb: number[]) => {
		const [r, g, b] = rgb.map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
		return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
	};
	const [claro, oscuro] = [luz(uno), luz(otro)].sort((a, b) => b - a);
	return (claro! + 0.05) / (oscuro! + 0.05);
}

/** El peor de los dos modos. */
const elPeor = (letra: string, fondo: string) => {
	const fondos = dosModos(fondo);
	return Math.min(...dosModos(letra).map((rgb, i) => contraste(rgb, fondos[i]!)));
};

test('el alias se lee en todas las placas, y el nombre de una insignia, en todos los terciopelos', () => {
	for (const [id, { color, tinta }] of Object.entries(PLACAS)) {
		expect(elPeor(tinta, color), id).toBeGreaterThanOrEqual(4.5);
	}
	for (const [id, { color, hueco }] of Object.entries(TERCIOPELOS)) {
		expect(elPeor('var(--marfil-esfera)', color), id).toBeGreaterThanOrEqual(4.5);
		// La silueta de la que falta es un dibujo: 3:1.
		expect(elPeor(hueco, color), id).toBeGreaterThanOrEqual(3);
	}
});

test('la muestra de un esmalte de la interfaz lleva los mismos colores que pone', () => {
	const css = leer('src/lib/tema/tokens.css');
	const NOMBRES = ['--esmalte', '--esmalte-alto', '--pizarra', '--papel'];
	const colores = (selector: string) => {
		const bloque = css.slice(css.indexOf(`${selector} {`)).split('\n}')[0]!;
		return NOMBRES.map((n) => new RegExp(`^\\t${n}: ([^;]+);`, 'm').exec(bloque)![1]);
	};
	expect(INTERFAZ_DE_SERIE.superficies).toEqual(colores(':root'));
	for (const { ajuste, superficies } of Object.values(INTERFACES)) {
		expect(superficies, ajuste).toEqual(colores(`:root[data-esmalte='${ajuste}']`));
	}
});

// --- Las placas de fabricante -------------------------------------------------------------------------------

test('«Placas de fabricante» se puede conseguir: comprando las que se venden y llegando al último rango', () => {
	initSync({ module: readFileSync(new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url)) });
	const indice = leer('static/contenido/indice.json');
	const abrir = (guardada?: string) => {
		const motor = new Motor(indice, guardada, 1n);
		motor.cargar_coleccion(leer(`static/contenido/${motor.coleccion_por_cargar()!}`));
		motor.despachar({ tipo: 'Entrar' }, 600);
		return motor;
	};

	// Una partida con todos los distritos terminados y el último rango.
	const guardada = JSON.parse(abrir().exportar());
	const terminada = {
		cajas_abiertas: [],
		escritas: [],
		terminada: true,
		convalidada: false,
		examen: false,
		dorado: false,
		dia_prueba: null,
		alarmas: 0,
		ultimas: [],
		primeras: [0, 0]
	};
	const { distritos } = JSON.parse(indice) as { distritos: { parada: number | string }[] };
	guardada.historia.paradas = Object.fromEntries(
		distritos.filter((d) => d.parada !== 'banco').map((d) => [d.parada, terminada])
	);
	guardada.historia.final_superado = true;
	guardada.oficio.puntos = 30_000;
	guardada.economia.monedas = 5000;
	const motor = abrir(JSON.stringify(guardada));

	const placas = () => motor.trastienda().cosmeticos.filter((c) => c.cosmetico.categoria === 'placa');
	const conseguida = () => motor.estuche().find((i) => i.id === 'placas_de_fabricante')!.conseguida;
	expect(conseguida()).toBeNull();
	for (const { cosmetico, a_la_venta, tuyo } of placas()) {
		if (!tuyo && a_la_venta) motor.despachar({ tipo: 'Comprar', cosmetico: cosmetico.id }, 601);
	}
	expect(placas().filter((c) => !c.tuyo).map((c) => c.cosmetico.id)).toEqual([]);
	expect(conseguida()).not.toBeNull();
});

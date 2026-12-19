// Mide lo que pesa CodeMirror con brotli (spike S4; presupuesto de 160 KB del plan 6.12.1).
//
// Uso, después de `npm run build`:  node scripts/medir-editor.mjs
//
// Cómo mide: lee el manifiesto de Vite (`.svelte-kit/output/client/.vite/manifest.json`), busca
// el trozo que crea `import('./editor.ts')` y suma todo lo que ese trozo necesita, siguiendo sus
// importaciones estáticas. Es lo que descarga el navegador la primera vez que aparece un editor
// si no tuviera nada más cargado: una cota por arriba. Aparte, dice qué parte de eso comparte con
// `CodigoLeible` (la gramática de Lezer), que en una pantalla con código ya estaría descargada.
//
// También comprueba que ninguna página importa CodeMirror de forma estática: si alguien lo
// importara sin `import()`, entraría en la carga de esa página y el diferido no serviría.
//
// Brotli al máximo (calidad 11), como `cargo xtask medir` con el WASM. 1 KB = 1024 bytes.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { brotliCompressSync, constants } from 'node:zlib';

const PRESUPUESTO = 160 * 1024;
const salida = join(import.meta.dirname, '..', '.svelte-kit', 'output', 'client');
const manifiesto = JSON.parse(readFileSync(join(salida, '.vite', 'manifest.json'), 'utf8'));
const ENTRADA_EDITOR = 'src/lib/codigo/editor.ts';

const editor = manifiesto[ENTRADA_EDITOR];
if (!editor) {
	console.error(`No encuentro «${ENTRADA_EDITOR}» en el manifiesto. ¿Has ejecutado npm run build?`);
	process.exit(1);
}

/** Todos los trozos que hacen falta para cargar `clave`, siguiendo `imports` (no los dinámicos). */
function cierre(clave, vistos = new Set()) {
	if (vistos.has(clave)) return vistos;
	vistos.add(clave);
	for (const otra of manifiesto[clave]?.imports ?? []) cierre(otra, vistos);
	return vistos;
}

function brotli(ruta) {
	const datos = readFileSync(join(salida, ruta));
	const comprimido = brotliCompressSync(datos, {
		params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: datos.length }
	});
	return { bytes: datos.length, brotli: comprimido.length };
}

const kb = (n) => `${(n / 1024).toFixed(1)} KB`;

// Lo que ya traen las páginas por sí mismas (sus importaciones estáticas): eso no lo paga el editor.
const estaticos = new Set();
for (const [clave, trozo] of Object.entries(manifiesto)) {
	if (trozo.isEntry) for (const c of cierre(clave)) estaticos.add(c);
}

// 1. Nadie importa el editor de forma estática.
if (estaticos.has(ENTRADA_EDITOR)) {
	console.error('ERROR: editor.ts está en la carga estática de alguna página: ya no es diferido.');
	process.exit(1);
}

// 2. Peso total del editor y la parte compartida con las páginas.
let total = { bytes: 0, brotli: 0 };
let compartido = { bytes: 0, brotli: 0 };
const filas = [];
for (const clave of cierre(ENTRADA_EDITOR)) {
	const trozo = manifiesto[clave];
	const archivos = [trozo.file, ...(trozo.css ?? [])];
	for (const archivo of archivos) {
		const medida = brotli(archivo);
		total.bytes += medida.bytes;
		total.brotli += medida.brotli;
		const yaCargado = estaticos.has(clave);
		if (yaCargado) {
			compartido.bytes += medida.bytes;
			compartido.brotli += medida.brotli;
		}
		filas.push(
			`| \`${archivo}\` (${trozo.name ?? clave}) | ${kb(medida.bytes)} | ${kb(medida.brotli)} | ${yaCargado ? 'sí' : 'no'} |`
		);
	}
}

console.log('### Peso de CodeMirror (editor diferido)\n');
console.log('| Archivo | Sin comprimir | Brotli | ¿Lo comparte con alguna página? |');
console.log('|---|---|---|---|');
for (const fila of filas) console.log(fila);
console.log(
	`\n**Total del editor: ${kb(total.brotli)} con brotli** (${kb(total.bytes)} sin comprimir). ` +
		`Presupuesto: ${kb(PRESUPUESTO)}.`
);
console.log(
	`De eso, ${kb(compartido.brotli)} con brotli son trozos que también usa alguna página ` +
		`(la gramática de Lezer de \`CodigoLeible\`); lo propio del editor son ` +
		`${kb(total.brotli - compartido.brotli)}.`
);

if (total.brotli > PRESUPUESTO) {
	console.error(`ERROR: CodeMirror pesa ${kb(total.brotli)} con brotli y el presupuesto es ${kb(PRESUPUESTO)}.`);
	process.exit(1);
}

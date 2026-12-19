// Sella la CSP de `build/_headers` con los hashes de los scripts en línea de `build/index.html`
// (plan maestro 6.11.1, spike S7). Se ejecuta después de `vite build` (`npm run build`).
//
// Por qué hace falta: SvelteKit arranca la web con un script en línea y pone su hash en una
// etiqueta <meta> con la CSP de scripts y estilos. Pero el navegador aplica a la vez la <meta> y la
// cabecera, y un script solo se ejecuta si lo permiten las dos. Si la cabecera dijera solo
// `script-src 'self'`, bloquearía el arranque. Aquí se añaden a la cabecera los mismos hashes que
// lleva la <meta>, así que la cabecera es la política completa y la <meta> la repite.
//
// Falla (y la compilación con él) si:
// - falta `build/_headers` o su línea de Content-Security-Policy;
// - `index.html` no trae la <meta> de la CSP o tiene un script en línea sin su hash en ella;
// - la <meta> y la cabecera no dicen lo mismo en script-src o style-src (salvo los hashes).
//
// Uso: node scripts/sellar-cabeceras.mjs [carpeta]   (por defecto, build)

import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const carpeta = process.argv[2] ?? 'build';
const rutaCabeceras = join(carpeta, '_headers');
const rutaHtml = join(carpeta, 'index.html');

function fallar(mensaje) {
	console.error(`sellar-cabeceras: ${mensaje}`);
	process.exit(1);
}

/** Convierte «a b; c d» en un Map de directiva -> lista de fuentes. */
function leerPolitica(texto) {
	const politica = new Map();
	for (const trozo of texto.split(';')) {
		const [nombre, ...fuentes] = trozo.trim().split(/\s+/);
		if (nombre) politica.set(nombre.toLowerCase(), fuentes);
	}
	return politica;
}

function escribirPolitica(politica) {
	return [...politica].map(([nombre, fuentes]) => [nombre, ...fuentes].join(' ')).join('; ');
}

const html = readFileSync(rutaHtml, 'utf8');
let cabeceras;
try {
	cabeceras = readFileSync(rutaCabeceras, 'utf8');
} catch {
	fallar(`no existe ${rutaCabeceras} (¿falta app/static/_headers?)`);
}

// La <meta> que genera SvelteKit con `csp.mode: 'hash'`.
const meta = html.match(/<meta http-equiv="content-security-policy" content="([^"]*)">/i);
if (!meta) fallar(`${rutaHtml} no lleva la <meta> de la CSP (revisa «csp» en vite.config.ts)`);
const politicaMeta = leerPolitica(meta[1]);
const hashesMeta = (politicaMeta.get('script-src') ?? []).filter((f) => f.startsWith("'sha"));

// Cada script en línea tiene que tener su hash en la <meta>: si SvelteKit cambiara algo y dejara
// uno fuera, la web no arrancaría en ningún sitio, y es mejor saberlo aquí.
const enLinea = [...html.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/gi)].map(
	(m) => m[1]
);
if (enLinea.length === 0) fallar(`${rutaHtml} no tiene ningún script en línea: ¿ha cambiado SvelteKit?`);
for (const contenido of enLinea) {
	const hash = `'sha256-${createHash('sha256').update(contenido).digest('base64')}'`;
	if (!hashesMeta.includes(hash)) fallar(`un script en línea de ${rutaHtml} no tiene su hash (${hash}) en la <meta>`);
}

// La línea de la cabecera (la primera regla, `/*`).
const lineas = cabeceras.split('\n');
const indice = lineas.findIndex((l) => /^\s+Content-Security-Policy:/i.test(l));
if (indice < 0) fallar(`${rutaCabeceras} no tiene la línea Content-Security-Policy`);
const [sangria, valor] = lineas[indice].match(/^(\s+)Content-Security-Policy:\s*(.*?)\s*$/i).slice(1);
const politica = leerPolitica(valor);

// script-src y style-src tienen que coincidir con la <meta> (salvo los hashes, que se añaden).
for (const directiva of ['script-src', 'style-src']) {
	const enCabecera = (politica.get(directiva) ?? []).filter((f) => !f.startsWith("'sha"));
	const enMeta = (politicaMeta.get(directiva) ?? []).filter((f) => !f.startsWith("'sha"));
	if (enCabecera.join(' ') !== enMeta.join(' ')) {
		fallar(
			`${directiva} no coincide: la cabecera dice «${enCabecera.join(' ')}» y la <meta>, «${enMeta.join(' ')}»`
		);
	}
}

const scriptSrc = (politica.get('script-src') ?? []).filter((f) => !f.startsWith("'sha"));
politica.set('script-src', [...scriptSrc, ...hashesMeta]);
lineas[indice] = `${sangria}Content-Security-Policy: ${escribirPolitica(politica)}`;
writeFileSync(rutaCabeceras, lineas.join('\n'));

console.log(
	`sellar-cabeceras: ${hashesMeta.length} hash(es) de script en la CSP de ${rutaCabeceras} (${enLinea.length} script(s) en línea).`
);

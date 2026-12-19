// Lanza la regresión visual dentro de la imagen oficial de Playwright con Docker (spike S11).
//
//   npm run visual:docker
//   npm run visual:docker -- --repeat-each=10
//   npm run visual:docker -- --exacto --repeat-each=10
//   npm run visual:docker -- --update-snapshots
//
// `--exacto` pone la tolerancia a 0 píxeles (el criterio de S11; es lo que corre la CI). El resto
// de lo que va detrás de `--` llega tal cual a `playwright test`.
//
// Monta el repositorio en /trabajo y tapa `app/node_modules` con un volumen del contenedor: las
// dependencias de Linux (Vite trae binarios nativos) no pisan las del equipo. Lo demás se escribe
// en el equipo: las referencias nuevas (`--update-snapshots`) en `app/test/visual/referencias/`,
// los resultados en `app/test-results/visual/` y la compilación de las pruebas en `app/build/`
// (como la de `npm run e2e`, que la vuelve a hacer antes de cada pasada).
//
// Antes hace falta el WASM del núcleo: `cargo xtask wasm --desarrollo` (o `cargo xtask wasm`).

import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const app = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const raiz = resolve(app, '..');

// La imagen tiene que ser la de la versión exacta de @playwright/test (package.json).
const paquete = JSON.parse(readFileSync(resolve(app, 'package.json'), 'utf8'));
const version = paquete.devDependencies['@playwright/test'];
const imagen = `mcr.microsoft.com/playwright:v${version}-noble`;

if (!existsSync(resolve(app, 'src/lib/nucleo/generado/nucleo.js'))) {
	console.error('Falta el WASM del núcleo: ejecuta antes «cargo xtask wasm --desarrollo».');
	process.exit(1);
}

const exacto = process.argv.includes('--exacto');
const argumentos = process.argv
	.slice(2)
	.filter((a) => a !== '--exacto')
	.map((a) => `'${a.replaceAll("'", "'\\''")}'`);
const orden = [
	'npm ci --ignore-scripts --no-audit --no-fund',
	`npx playwright test -c playwright.visual.config.ts ${argumentos.join(' ')}`
].join(' && ');

const docker = [
	'run',
	'--rm',
	'--init',
	// Chromium usa /dev/shm para dibujar; el de serie de Docker (64 MB) se queda corto.
	'--ipc=host',
	'-e',
	'REVIENTACAJAS_CONTENEDOR=1',
	...(exacto ? ['-e', 'REVIENTACAJAS_VISUAL_EXACTO=1'] : []),
	'-v',
	`${raiz}:/trabajo`,
	'-v',
	'/trabajo/app/node_modules',
	// La caché de npm sí se guarda entre ejecuciones: así `npm ci` no descarga todo cada vez.
	'-v',
	'revientacajas-npm-cache:/root/.npm',
	'-w',
	'/trabajo/app',
	imagen,
	'bash',
	'-c',
	orden
];

console.log(`Imagen: ${imagen}`);
const resultado = spawnSync('docker', docker, { stdio: 'inherit' });
if (resultado.error) {
	console.error(`No se pudo lanzar Docker: ${resultado.error.message}`);
	process.exit(1);
}
process.exit(resultado.status ?? 1);

// servicios/datos/pruebas/lanzar.mjs
//
// Lanza las pruebas del Worker de datos en local, sin cuenta de Cloudflare (spike S12):
//
// 1. Genera los lotes de ejemplo con `cargo run -p datos-uso --example lotes_de_ejemplo`.
// 2. Compila el Worker (`node compilar.mjs`: worker-build con las herramientas fijadas).
// 3. Crea una D1 local nueva en target/s12/estado y le aplica las migraciones
//    (`wrangler d1 migrations apply --local`: nunca `--remote`).
// 4. Arranca `wrangler dev` con pruebas/wrangler.pruebas.jsonc (el Worker envuelto en espia.mjs).
// 5. Ejecuta pruebas/codigo.test.mjs y pruebas/worker.test.mjs con `node --test`.
// 6. Con --interfaz, juega en un navegador con la interfaz de verdad, que envía a este Worker (A17:
//    app/playwright.datos-uso.config.ts). Necesita `npm ci` en app/ y el WASM (`cargo xtask wasm`).
// 7. Para wrangler y sale con el resultado de las pruebas.
//
// Uso (desde la raíz del repositorio): node servicios/datos/pruebas/lanzar.mjs [--sin-compilar] [--interfaz]
// Necesita: `npm ci --ignore-scripts` en deploy/cloudflare, worker-build 0.9.0 y wasm-bindgen
// 0.2.130 en el PATH (ver compilar.mjs). Las mediciones quedan en target/s12/medidas.json.

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '../../..');
const salida = resolve(raiz, process.env.DATOS_SALIDA ?? 'target/s12');
const estado = join(salida, 'estado');
const config = join(aqui, 'wrangler.pruebas.jsonc');
const wrangler = join(raiz, 'deploy/cloudflare/node_modules/wrangler/bin/wrangler.js');
const puerto = process.env.DATOS_PUERTO ?? '8799';
const url = `http://127.0.0.1:${puerto}`;
const entorno = { ...process.env, WRANGLER_SEND_METRICS: 'false', CI: process.env.CI ?? '1' };

function paso(titulo, orden, args, opciones = {}) {
  console.log(`\n== ${titulo}`);
  const r = spawnSync(orden, args, { stdio: 'inherit', env: entorno, ...opciones });
  if (r.status !== 0) {
    console.error(`Falló: ${titulo}`);
    process.exit(r.status ?? 1);
  }
}

mkdirSync(salida, { recursive: true });

console.log('\n== Lotes de ejemplo');
const lotes = spawnSync('cargo', ['run', '-q', '--locked', '-p', 'datos-uso', '--example', 'lotes_de_ejemplo'], { cwd: raiz, encoding: 'utf8', maxBuffer: 64 << 20 });
if (lotes.status !== 0) {
  console.error(lotes.stderr);
  process.exit(1);
}
writeFileSync(join(salida, 'lotes.json'), lotes.stdout);
// El lote de 100 hechos suelto, para probar a mano.
writeFileSync(join(salida, 'l100.json'), JSON.stringify(JSON.parse(lotes.stdout).lote_100));

if (!process.argv.includes('--sin-compilar')) {
  paso('Compilar el Worker', process.execPath, ['compilar.mjs'], { cwd: join(aqui, '..') });
}

rmSync(estado, { recursive: true, force: true });
paso('Migraciones en la D1 local', process.execPath, [wrangler, 'd1', 'migrations', 'apply', 'DATOS', '--local', '--config', config, '--persist-to', estado], { cwd: aqui });

console.log(`\n== wrangler dev en ${url}`);
const dev = spawn(process.execPath, [wrangler, 'dev', '--config', config, '--local', '--ip', '127.0.0.1', '--port', puerto,
  '--persist-to', estado, '--test-scheduled', '--show-interactive-dev-session=false'], {
  cwd: aqui,
  env: entorno,
  stdio: ['ignore', 'pipe', 'pipe'],
  detached: process.platform !== 'win32',
});
let registro = '';
dev.stdout.on('data', (d) => { registro += d; });
dev.stderr.on('data', (d) => { registro += d; });

function parar() {
  if (dev.exitCode !== null) return;
  if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(dev.pid), '/T', '/F'], { stdio: 'ignore' });
  else process.kill(-dev.pid, 'SIGTERM');
}
process.on('exit', parar);

let listo = false;
for (let i = 0; i < 120 && !listo && dev.exitCode === null; i++) {
  try {
    listo = (await fetch(`${url}/datos/v1/lotes`)).status === 405;
  } catch {
    await new Promise((r) => setTimeout(r, 500));
  }
}
if (!listo) {
  console.error(`wrangler dev no arrancó:\n${registro}`);
  process.exit(1);
}

console.log('\n== Pruebas');
const pruebas = spawnSync(process.execPath, ['--test', '--test-concurrency=1', join(aqui, 'codigo.test.mjs'), join(aqui, 'worker.test.mjs')], {
  stdio: 'inherit',
  env: { ...entorno, DATOS_URL: url, DATOS_LOTES: join(salida, 'lotes.json'), DATOS_MEDIDAS: join(salida, 'medidas.json') },
});
let estadoFinal = pruebas.status ?? 1;
if (estadoFinal === 0 && process.argv.includes('--interfaz')) {
  console.log('\n== La interfaz contra este Worker');
  const playwright = join(raiz, 'app/node_modules/@playwright/test/cli.js');
  const interfaz = spawnSync(process.execPath, [playwright, 'test', '-c', 'playwright.datos-uso.config.ts'], {
    cwd: join(raiz, 'app'),
    stdio: 'inherit',
    env: { ...entorno, DATOS_WORKER: url },
  });
  estadoFinal = interfaz.status ?? 1;
}
parar();
if (estadoFinal !== 0) console.error(`\nRegistro de wrangler dev:\n${registro.slice(-4000)}`);
else console.log(`\nMediciones en ${join(salida, 'medidas.json')}`);
process.exit(estadoFinal);

// servicios/datos/compilar.mjs
//
// La orden de compilación del Worker de datos (`build.command` de deploy/cloudflare/datos/wrangler.jsonc
// y de las pruebas). Llama a worker-build con las herramientas FIJADAS y sin descargar nada:
//
// - worker-build 0.9.0, instalado antes (`cargo install worker-build@0.9.0 --locked`).
// - wasm-bindgen 0.2.130, el mismo que nucleo-web (`cargo install wasm-bindgen-cli@0.2.130 --locked`
//   o taiki-e/install-action en la CI). Se le pasa en WASM_BINDGEN_BIN.
// - esbuild 0.28.2, el que trae el wrangler fijado de deploy/cloudflare (npm ci). En ESBUILD_BIN.
// - Sin wasm-opt (`--no-opt`): worker-build lo descargaría de GitHub al compilar.
//
// Sin esas variables, worker-build descargaría wasm-bindgen y esbuild por su cuenta: por eso este
// script falla si no encuentra las versiones fijadas, en lugar de dejarle hacerlo.
//
// Perfil `wasm` del workspace (LTO, opt-level "z", panic = "abort"): el mismo que el WASM del núcleo.
//
// Uso: node compilar.mjs   (desde servicios/datos; wrangler lo llama con build.cwd)

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const WASM_BINDGEN = '0.2.130';
const ESBUILD = '0.28.2';
const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '../..');
const exe = process.platform === 'win32' ? '.exe' : '';

function falla(mensaje) {
  console.error(`compilar.mjs: ${mensaje}`);
  process.exit(1);
}

function version(binario) {
  try {
    return execFileSync(binario, ['--version'], { encoding: 'utf8' }).trim();
  } catch {
    return null;
  }
}

// wasm-bindgen: el de WASM_BINDGEN_BIN o el del PATH, en la versión exacta.
const wasmBindgen = process.env.WASM_BINDGEN_BIN || `wasm-bindgen${exe}`;
const vWasmBindgen = version(wasmBindgen);
if (!vWasmBindgen?.endsWith(` ${WASM_BINDGEN}`)) {
  falla(`hace falta wasm-bindgen ${WASM_BINDGEN} (encontrado: ${vWasmBindgen ?? 'ninguno'}). ` +
    `Instálalo con: cargo install wasm-bindgen-cli@${WASM_BINDGEN} --locked`);
}

// esbuild: el binario de la plataforma que instala `npm ci` en deploy/cloudflare.
const paquete = `${process.platform}-${process.arch}`;
const carpeta = join(raiz, 'deploy/cloudflare/node_modules/@esbuild', paquete);
const esbuild = [join(carpeta, `esbuild${exe}`), join(carpeta, 'bin', 'esbuild')].find(existsSync);
if (!esbuild) falla(`falta esbuild en ${carpeta}. Ejecuta: npm ci --ignore-scripts (en deploy/cloudflare)`);
if (version(esbuild) !== ESBUILD) falla(`esbuild ${version(esbuild)} en lugar de ${ESBUILD}`);

// worker-build: el del PATH (o WORKER_BUILD_BIN).
const workerBuild = process.env.WORKER_BUILD_BIN || `worker-build${exe}`;
const resultado = spawnSync(workerBuild, ['--profile', 'wasm', '--no-opt'], {
  cwd: aqui,
  stdio: 'inherit',
  env: { ...process.env, WASM_BINDGEN_BIN: wasmBindgen, ESBUILD_BIN: esbuild },
});
if (resultado.error) {
  falla(`no se pudo ejecutar worker-build (${resultado.error.code}). ` +
    'Instálalo con: cargo install worker-build@0.9.0 --locked');
}
process.exit(resultado.status ?? 1);

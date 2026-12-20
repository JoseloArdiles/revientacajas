// servicios/datos/pruebas/medir-wasm.mjs
//
// Ejecuta en Node (V8, el mismo motor que los Workers) la medición de `datos-uso` compilada a
// wasm32-wasip1: `crates/datos-uso/examples/medir_validacion.rs`. No es la CPU de un Worker (eso solo
// se ve en Cloudflare), pero sí el coste de validar un lote de 100 hechos en WebAssembly.
//
// cargo build --profile wasm -p datos-uso --example medir_validacion --target wasm32-wasip1
// node servicios/datos/pruebas/medir-wasm.mjs target/wasm32-wasip1/wasm/examples/medir_validacion.wasm

import { readFileSync } from 'node:fs';
import { WASI } from 'node:wasi';

const wasi = new WASI({ version: 'preview1', args: ['medir_validacion'], env: {}, returnOnExit: true });
const modulo = await WebAssembly.compile(readFileSync(process.argv[2]));
const instancia = await WebAssembly.instantiate(modulo, wasi.getImportObject());
process.exitCode = wasi.start(instancia);

// servicios/datos/pruebas/codigo.test.mjs
//
// Pruebas sobre el código y la configuración, sin el Worker en marcha (regla 1 y 2 del Worker,
// 6.11.6): solo `cabeceras.rs` lee cabeceras, nadie toca el objeto `cf` ni escribe registros, y la
// configuración de despliegue pasa su comprobación con la base real y no con el marcador.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '../../..');
const src = join(aqui, '../src');
const fuentes = readdirSync(src).filter((f) => f.endsWith('.rs')).map((f) => ({ archivo: f, texto: readFileSync(join(src, f), 'utf8') }));

// En Windows, el bash de Git (el de System32 sería el de WSL).
const gitBash = 'C:\\Program Files\\Git\\bin\\bash.exe';
const bash = process.platform === 'win32' && existsSync(gitBash) ? gitBash : 'bash';

/** El código sin comentarios de línea (`//`, `//!`, `///`), para no contar lo que solo se explica. */
const sinComentarios = (texto) => texto.split(/\r?\n/).map((l) => l.replace(/\/\/.*$/, '')).join('\n');

test('solo cabeceras.rs lee cabeceras de la petición', () => {
  for (const { archivo, texto } of fuentes) {
    const codigo = sinComentarios(texto);
    if (archivo === 'cabeceras.rs') {
      assert.match(codigo, /"content-type"/);
      assert.equal((codigo.match(/\.headers\(\)/g) ?? []).length, 1, 'una sola lectura, la de `leer`');
      const nombres = [...codigo.matchAll(/=> "([a-z-]+)"/g)].map((m) => m[1]).sort();
      assert.deepEqual(nombres, ['content-length', 'content-type', 'origin']);
    } else {
      assert.doesNotMatch(codigo, /\.headers\(\)|headers_mut|\.inner\(\)/, `${archivo} no debe tocar las cabeceras ni la petición de JavaScript`);
    }
  }
});

test('nadie toca el objeto cf ni escribe registros', () => {
  for (const { archivo, texto } of fuentes) {
    const codigo = sinComentarios(texto);
    assert.doesNotMatch(codigo, /\.cf\(|\bCf\b/, `${archivo} toca el objeto cf`);
    assert.doesNotMatch(codigo, /console_(log|debug|warn|error)!|web_sys::console|println!|eprintln!|dbg!/, `${archivo} escribe registros`);
  }
});

test('la configuración de despliegue pasa con la base real y no pasa con el marcador', () => {
  const real = spawnSync(bash, [join(raiz, 'deploy/cloudflare/datos/comprobar-datos.sh')], { encoding: 'utf8' });
  assert.equal(real.status, 0, real.stdout + real.stderr);

  const copia = join(raiz, 'target/s12/wrangler-marcador.jsonc');
  mkdirSync(dirname(copia), { recursive: true });
  const config = readFileSync(join(raiz, 'deploy/cloudflare/datos/wrangler.jsonc'), 'utf8');
  const conMarcador = config.replace(/"database_id": "[0-9a-f-]{36}"/, '"database_id": "00000000-0000-0000-0000-000000000000"');
  assert.notEqual(conMarcador, config);
  writeFileSync(copia, conMarcador);
  const r = spawnSync(bash, [join(raiz, 'deploy/cloudflare/datos/comprobar-datos.sh'), copia.replaceAll('\\', '/')], { encoding: 'utf8' });
  assert.equal(r.status, 1, r.stdout + r.stderr);
  const fallos = r.stdout.split('\n').filter((l) => l.startsWith('FALLA'));
  assert.equal(fallos.length, 1, `solo debe fallar el marcador:\n${r.stdout}`);
  assert.match(fallos[0], /marcador/);
});

test('la comprobación caza otro nombre de joseardiles.online, registros encendidos y el espía', () => {
  const config = readFileSync(join(raiz, 'deploy/cloudflare/datos/wrangler.jsonc'), 'utf8');
  const copia = join(raiz, 'target/s12/wrangler-comprobar.jsonc');
  mkdirSync(dirname(copia), { recursive: true });
  const comprobar = (texto) => {
    writeFileSync(copia, texto);
    return spawnSync(bash, [join(raiz, 'deploy/cloudflare/datos/comprobar-datos.sh'), copia.replaceAll('\\', '/')], { encoding: 'utf8' });
  };
  assert.equal(comprobar(config).status, 0, 'con un id de verdad, pasa');
  const casos = [
    config.replace('"pattern": "revientacajas-ensayo.joseardiles.online/datos/*"', '"pattern": "revientacajas.joseardiles.online/datos/*"'),
    config.replace('"ORIGENES": "https://revientacajas-ensayo', '"ORIGENES": "https://revientacajas'),
    config.replace('"observability": { "enabled": false', '"observability": { "enabled": true'),
    config.replace('"invocation_logs": false', '"invocation_logs": true'),
    config.replace('"workers_dev": false', '"workers_dev": true'),
    config.replace('build/index.js', 'pruebas/espia.mjs'),
  ];
  for (const caso of casos) {
    assert.notEqual(caso, config);
    assert.equal(comprobar(caso).status, 1, caso);
  }
});

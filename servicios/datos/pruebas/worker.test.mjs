// servicios/datos/pruebas/worker.test.mjs
//
// Pruebas del Worker de datos contra `wrangler dev` con D1 local (spike S12; plan 6.11.6 y 7.6.2):
// lote válido, lote inválido, límites, interruptor, borrado en dos pasos, retención y cabeceras.
// Las lanza `node pruebas/lanzar.mjs`, que compila, prepara la base y arranca el Worker.
//
// Además anota las mediciones de S12 (consultas por lote, filas leídas y escritas, `size_after`,
// bytes por fila) en `target/s12/medidas.json`.

import assert from 'node:assert/strict';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { test } from 'node:test';

const BASE = process.env.DATOS_URL ?? 'http://127.0.0.1:8799';
const LOTES = JSON.parse(readFileSync(process.env.DATOS_LOTES, 'utf8'));
const MEDIDAS = process.env.DATOS_MEDIDAS;
const ORIGEN_JUEGO = 'https://revientacajas-ensayo.joseardiles.online';
const PERMITIDAS = new Set(['get:content-type', 'get:content-length', 'get:origin']);
const medidas = {};

async function enviar(ruta, cuerpo, { metodo = 'POST', cabeceras = {} } = {}) {
  const r = await fetch(BASE + ruta, {
    method: metodo,
    headers: { 'content-type': 'application/json', ...cabeceras },
    body: cuerpo === undefined ? undefined : typeof cuerpo === 'string' ? cuerpo : JSON.stringify(cuerpo),
  });
  const texto = await r.text();
  // Las tres cabeceras de toda respuesta (regla 8 del Worker).
  assert.equal(r.headers.get('content-type'), 'application/json', ruta);
  assert.equal(r.headers.get('cache-control'), 'no-store', ruta);
  assert.equal(r.headers.get('x-content-type-options'), 'nosniff', ruta);
  assert.equal(r.headers.get('access-control-allow-origin'), null, 'sin CORS');
  const espia = JSON.parse(r.headers.get('x-espia') ?? 'null');
  // En TODAS las peticiones: solo las cabeceras permitidas y nada del objeto cf.
  for (const leida of espia?.cabeceras ?? []) assert.ok(PERMITIDAS.has(leida), `leyó ${leida}`);
  assert.deepEqual(espia?.cf ?? [], [], 'leyó el objeto cf');
  return { estado: r.status, cuerpo: texto ? JSON.parse(texto) : null, cabeceras: r.headers, espia };
}

async function sql(consulta, parametros = []) {
  const r = await fetch(`${BASE}/__pruebas/sql`, { method: 'POST', body: JSON.stringify({ sql: consulta, parametros }) });
  assert.equal(r.status, 200, await r.clone().text());
  return (await r.json()).filas;
}

const contar = async (tabla, sesion) =>
  (await sql(`SELECT count(*) AS n FROM ${tabla} WHERE ${tabla === 'sesion' ? 'id' : 'sesion'} = ?1`, [sesion]))[0].n;
const sentenciasDe = (espia) => espia.d1.reduce((s, l) => s + l.sentencias.length, 0);
const diaHace = (dias) => new Date(Date.now() - dias * 86_400_000).toISOString().slice(0, 10);
const lote = (base, cambios = {}) => ({ ...structuredClone(base), ...cambios });

test('un lote de 100 hechos: 202, 2 llamadas a D1 y 6 sentencias', async () => {
  const l = LOTES.lote_100;
  const r = await enviar('/datos/v1/lotes', l);
  assert.equal(r.estado, 202);
  assert.deepEqual(r.cuerpo, { recibidos: 100 });
  assert.equal(r.espia.d1.length, 2, 'una lectura y un batch');
  assert.deepEqual(r.espia.d1.map((l) => l.metodo), ['all', 'batch']);
  assert.ok(sentenciasDe(r.espia) <= 8, `${sentenciasDe(r.espia)} sentencias`);
  for (const llamada of r.espia.d1) for (const s of llamada.sentencias) assert.ok(s.parametros <= 100);
  assert.equal(await contar('hecho', l.sesion), 99, 'el inicio va en la fila de la sesión');
  const [sesion] = await sql('SELECT dia, lotes, plataforma, inicio IS NOT NULL AS con_inicio FROM sesion WHERE id = ?1', [l.sesion]);
  assert.deepEqual(sesion, { dia: diaHace(0), lotes: 1, plataforma: l.plataforma, con_inicio: 1 });

  const metas = r.espia.d1.flatMap((l) => l.metas);
  medidas.lote_100 = {
    bytes_cuerpo: JSON.stringify(l).length,
    llamadas_d1: r.espia.d1.length,
    sentencias: sentenciasDe(r.espia),
    sentencias_por_llamada: r.espia.d1.map((l) => l.sentencias.length),
    parametros_por_sentencia: r.espia.d1.flatMap((l) => l.sentencias.map((s) => s.parametros)),
    filas_leidas: metas.reduce((s, m) => s + (m?.rows_read ?? 0), 0),
    filas_escritas: metas.reduce((s, m) => s + (m?.rows_written ?? 0), 0),
    filas_escritas_por_sentencia: metas.map((m) => m?.rows_written),
    size_after_antes: metas[0]?.size_after,
    size_after_despues: metas.at(-1)?.size_after,
    ms_reloj_en_el_worker: r.espia.ms_reloj,
    cabeceras_leidas: r.espia.cabeceras,
    propiedades_de_la_peticion: r.espia.peticion,
  };
});

test('el mismo lote otra vez (reintento): 202 sin duplicar hechos', async () => {
  const l = LOTES.lote_100;
  const r = await enviar('/datos/v1/lotes', l);
  assert.equal(r.estado, 202);
  assert.equal(await contar('hecho', l.sesion), 99);
  const metas = r.espia.d1.flatMap((l) => l.metas);
  medidas.reintento = { filas_escritas: metas.reduce((s, m) => s + (m?.rows_written ?? 0), 0) };
});

test('el segundo lote de la sesión: guarda sus hechos con el día de la sesión', async () => {
  const l = LOTES.segundo;
  const r = await enviar('/datos/v1/lotes', l);
  assert.equal(r.estado, 202);
  assert.deepEqual(r.cuerpo, { recibidos: 40 });
  assert.equal(await contar('hecho', l.sesion), 139);
  assert.equal((await sql('SELECT lotes FROM sesion WHERE id = ?1', [l.sesion]))[0].lotes, 3);
});

test('lotes inválidos: 400 {"error": "esquema"} y nada escrito', async () => {
  const base = LOTES.sesiones[29];
  const malos = [
    (() => { const x = lote(base); x.hechos[3].alias = 'Paca'; return x; })(),
    lote(base, { usuario: 'zz' }),
    (() => { const x = lote(base); x.hechos[0].t = 7; return x; })(),
    (() => { const x = lote(base); x.hechos.find((h) => h.tipo === 'rueda').reto = 'ZZ marca única'; return x; })(),
    lote(base, { sesion: 'no-es-un-numero' }),
    lote(base, { esquema: 2 }),
    lote(base, { lote: 301 }),
    lote(base, { hechos: [] }),
    (() => { const x = lote(base); x.hechos[2].n = x.hechos[1].n; return x; })(),
    '{"no es": json',
  ];
  for (const malo of malos) {
    const r = await enviar('/datos/v1/lotes', malo);
    assert.equal(r.estado, 400, JSON.stringify(malo).slice(0, 80));
    assert.deepEqual(r.cuerpo, { error: 'esquema' });
    assert.equal(r.espia.d1.length, 0, 'no toca la base');
  }
  assert.equal(await contar('sesion', base.sesion), 0);
});

test('tipo, tamaño, método, ruta y origen', async () => {
  const l = LOTES.sesiones[28];
  let r = await enviar('/datos/v1/lotes', l, { cabeceras: { 'content-type': 'text/plain' } });
  assert.equal(r.estado, 415);
  // Más de 48 KiB: 413 sin leer el cuerpo.
  const grande = lote(l);
  while (JSON.stringify(grande).length <= 48 * 1024) grande.hechos.push(...structuredClone(l.hechos.slice(0, 20)));
  r = await enviar('/datos/v1/lotes', grande);
  assert.equal(r.estado, 413);
  assert.ok(!r.espia.peticion.includes('arrayBuffer'), 'no lee el cuerpo');
  r = await enviar('/datos/v1/lotes', undefined, { metodo: 'GET' });
  assert.equal(r.estado, 405);
  assert.equal(r.cabeceras.get('allow'), 'POST');
  r = await enviar('/datos/v1/otra', l);
  assert.equal(r.estado, 404);
  r = await enviar('/datos/', l);
  assert.equal(r.estado, 404);
  // Sin CORS: otro origen, 403; el del juego, bien; sin Origin (el escritorio), bien.
  r = await enviar('/datos/v1/lotes', l, { cabeceras: { origin: 'https://otra-web.example' } });
  assert.equal(r.estado, 403);
  r = await enviar('/datos/v1/lotes', l, { metodo: 'OPTIONS', cabeceras: { origin: 'https://otra-web.example' } });
  assert.equal(r.estado, 405, 'no responde a la petición previa de CORS');
  r = await enviar('/datos/v1/lotes', l, { cabeceras: { origin: ORIGEN_JUEGO } });
  assert.equal(r.estado, 202);
  assert.equal(await contar('hecho', l.sesion), 99);
});

test('interruptor general: RECOGIDA cerrada da 410 a los lotes, y borrar sigue funcionando', async () => {
  const l = LOTES.sesiones[27];
  let r = await enviar('/datos/v1/lotes', l, { cabeceras: { 'x-prueba-recogida': 'cerrada' } });
  assert.equal(r.estado, 410);
  assert.deepEqual(r.cuerpo, { recogida: 'cerrada' });
  assert.equal(r.espia.d1.length, 0);
  r = await enviar('/datos/v1/borrar', { sesiones: [LOTES.sesiones[28].sesion] }, { cabeceras: { 'x-prueba-recogida': 'cerrada' } });
  assert.equal(r.estado, 200);
  assert.deepEqual(r.cuerpo, { borradas: 1 });
});

test('límite por sesión (300 lotes) y tope diario de la cuenta (503 con Retry-After)', async () => {
  const l = LOTES.sesiones[26];
  assert.equal((await enviar('/datos/v1/lotes', l)).estado, 202);
  await sql('UPDATE sesion SET lotes = 300 WHERE id = ?1', [l.sesion]);
  let r = await enviar('/datos/v1/lotes', l);
  assert.equal(r.estado, 400);
  assert.deepEqual(r.cuerpo, { error: 'limite' });

  const hoy = diaHace(0);
  const [cupo] = await sql('SELECT filas, sesiones FROM cupo WHERE dia = ?1', [hoy]);
  await sql('UPDATE cupo SET filas = 20000 WHERE dia = ?1', [hoy]);
  r = await enviar('/datos/v1/lotes', LOTES.sesiones[25]);
  assert.equal(r.estado, 503);
  assert.deepEqual(r.cuerpo, { error: 'cupo' });
  const espera = Number(r.cabeceras.get('retry-after'));
  assert.ok(espera > 0 && espera <= 86_400, `Retry-After ${espera}`);
  await sql('UPDATE cupo SET filas = ?2, sesiones = 500 WHERE dia = ?1', [hoy, cupo.filas]);
  r = await enviar('/datos/v1/lotes', LOTES.sesiones[25]);
  assert.equal(r.estado, 503, '500 sesiones nuevas: no entra otra');
  await sql('UPDATE cupo SET sesiones = ?2 WHERE dia = ?1', [hoy, cupo.sesiones]);
  assert.equal((await enviar('/datos/v1/lotes', LOTES.sesiones[25])).estado, 202);
});

test('borrado en dos pasos: deja 0 filas de esas sesiones y no toca las demás', async () => {
  const [a, b, c] = [LOTES.sesiones[20], LOTES.sesiones[21], LOTES.sesiones[22]];
  for (const l of [a, b, c]) assert.equal((await enviar('/datos/v1/lotes', l)).estado, 202);
  const desconocida = 'f'.repeat(32);
  const r = await enviar('/datos/v1/borrar', { sesiones: [a.sesion, b.sesion, desconocida, a.sesion] });
  assert.equal(r.estado, 200);
  assert.deepEqual(r.cuerpo, { borradas: 2 });
  assert.deepEqual(r.espia.d1.map((l) => l.metodo), ['all', 'batch']);
  assert.equal(r.espia.d1[1].sentencias.length, 3, 'un DELETE de hechos por sesión y el de las sesiones');
  for (const l of [a, b]) {
    assert.equal(await contar('hecho', l.sesion), 0);
    assert.equal(await contar('sesion', l.sesion), 0);
  }
  assert.equal(await contar('hecho', c.sesion), 99);
  const metas = r.espia.d1.flatMap((l) => l.metas);
  medidas.borrar_2_sesiones = {
    filas_leidas_paso_1: metas[0]?.rows_read,
    filas_leidas: metas.reduce((s, m) => s + (m?.rows_read ?? 0), 0),
    filas_escritas: metas.reduce((s, m) => s + (m?.rows_written ?? 0), 0),
  };
  // Peticiones mal formadas.
  for (const malo of [{ sesiones: [] }, { sesiones: ['ZZ marca única'] }, { sesiones: Array(101).fill(0).map((_, i) => i.toString(16).padStart(32, '0')) }, { sesiones: [c.sesion], extra: 1 }]) {
    assert.equal((await enviar('/datos/v1/borrar', malo)).estado, 400);
  }
  assert.equal(await contar('hecho', c.sesion), 99);
});

test('retención: el Cron borra lo de hace más de 180 días y deja lo demás', async () => {
  const vieja = 'a'.repeat(32);
  const reciente = 'b'.repeat(32);
  for (const [id, dias] of [[vieja, 181], [reciente, 179]]) {
    await sql("INSERT INTO sesion (id, dia, esquema, consentimiento, plataforma, juego, contenido, lotes) VALUES (?1, ?2, 1, 1, 'web', '0.1.0', '3f9a1c2b', 1)", [id, diaHace(dias)]);
    await sql("INSERT INTO hecho (dia, sesion, n, t, tipo, datos) VALUES (?2, ?1, 1, 0, 'arranque', '{}'), (?2, ?1, 2, 10, 'arranque', '{}')", [id, diaHace(dias)]);
  }
  await sql('INSERT INTO cupo (dia, filas, sesiones) VALUES (?1, 1, 1), (?2, 1, 1)', [diaHace(8), diaHace(6)]);
  const r = await fetch(`${BASE}/__scheduled?cron=${encodeURIComponent('17 3 * * *')}`);
  assert.equal(r.status, 200, await r.text());
  assert.equal(await contar('sesion', vieja), 0);
  assert.equal(await contar('hecho', vieja), 0);
  assert.equal(await contar('sesion', reciente), 1);
  assert.equal(await contar('hecho', reciente), 2);
  assert.equal((await sql('SELECT count(*) AS n FROM cupo WHERE dia = ?1', [diaHace(8)]))[0].n, 0);
  assert.equal((await sql('SELECT count(*) AS n FROM cupo WHERE dia = ?1', [diaHace(6)]))[0].n, 1);
  assert.equal(await contar('hecho', LOTES.lote_100.sesion), 139, 'lo de hoy sigue');
});

test('totales: el Cron suma los meses que han terminado, una sola vez y sin números de sesión', async () => {
  const mes = (atras) => {
    const d = new Date();
    return new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth() - atras, 15)).toISOString().slice(0, 10);
  };
  const ids = ['c'.repeat(32), 'd'.repeat(32), 'e'.repeat(32)];
  const rueda = (cambios) => JSON.stringify({ revision: 1, tipo_reto: 'T01', nivel: 'N2', resultado: 'acierto', vez: 1, pista: 0, tiempo_s: 40, ...cambios });
  const filas = [
    [mes(1), ids[0], 1, rueda({ eleccion: [0] })],
    [mes(1), ids[1], 1, rueda({ resultado: 'fallo', eleccion: [2], malentendido: 'mover-borra-datos', tiempo_s: 900 })],
    [mes(1), ids[1], 2, rueda({ resultado: 'no_lo_se', vez: 2, pista: 3 })],
    // El de hace tres meses, que nadie sumó, y el de este mes, que no ha terminado.
    [mes(3), ids[2], 1, rueda({})],
    [mes(0), ids[2], 1, rueda({})],
  ];
  const guardar = (f) => sql("INSERT INTO hecho (dia, sesion, n, t, tipo, reto, datos) VALUES (?1, ?2, ?3, 0, 'rueda', 'R99.1', ?4)", f);
  for (const f of filas) await guardar(f);
  const cron = async () => assert.equal((await fetch(`${BASE}/__scheduled?cron=${encodeURIComponent('17 3 * * *')}`)).status, 200);
  const totales = async () => (await sql("SELECT * FROM total_mensual WHERE reto = 'R99.1' ORDER BY mes DESC, clase, valor")).map((t) => `${t.mes} ${t.clase} ${t.valor} ${t.cuenta}`);
  await cron();
  const esperado = [
    ...['eleccion [2] 1', 'malentendido mover-borra-datos 1', 'pista 0 2', 'pista 3 1', 'primera acierto 1', 'primera fallo 1',
      'resultado acierto 1', 'resultado fallo 1', 'resultado no_lo_se 1', 'tiempo 30 1', 'tiempo 300 1'].map((t) => `${mes(1).slice(0, 7)} ${t}`),
    ...['pista 0 1', 'primera acierto 1', 'resultado acierto 1', 'tiempo 30 1'].map((t) => `${mes(3).slice(0, 7)} ${t}`),
  ];
  assert.deepEqual(await totales(), esperado);
  // Un mes ya sumado no cambia, y lo de hace más de tres años se borra.
  await guardar([mes(1), ids[0], 2, rueda({})]);
  await sql("INSERT INTO total_mensual VALUES ('2020-01', 'R99.1', 1, 'T01', 'N2', 'primera', 'acierto', 1)");
  await cron();
  assert.deepEqual(await totales(), esperado);
  await sql("DELETE FROM hecho WHERE reto = 'R99.1'");
  await sql("DELETE FROM total_mensual WHERE reto = 'R99.1'");
});

test('consultas guardadas: valen, y de ninguna sale un número de sesión', async () => {
  const carpeta = new URL('../consultas/', import.meta.url);
  const hoy = diaHace(0);
  const leer = (nombre) => readFileSync(new URL(nombre, carpeta), 'utf8').replaceAll('{dia}', hoy).replaceAll('{juego}', '%');
  const consultas = readdirSync(carpeta).filter((n) => n !== 'purgar.sql');
  assert.ok(consultas.length >= 6);
  const sacado = {};
  for (const nombre of consultas) {
    sacado[nombre] = await sql(leer(nombre));
    assert.ok(!/[0-9a-f]{32}/.test(JSON.stringify(sacado[nombre])), `${nombre} saca un número de sesión`);
  }
  const [{ sesiones, hechos }] = sacado['purgar-contar.sql'];
  assert.ok(sesiones > 0 && hechos > 0);
  assert.equal(sacado['sesiones-del-dia.sql'].length, sesiones);
  assert.equal(sacado['hechos-del-dia.sql'].length, hechos);
  // Cada hecho va con su sesión: el puesto es el mismo en las dos.
  const puestos = new Set(sacado['sesiones-del-dia.sql'].map((s) => s.orden));
  assert.ok(sacado['hechos-del-dia.sql'].every((h) => puestos.has(h.orden)));
  const borrar = leer('purgar.sql').replace(/--.*/g, '').split(';').map((s) => s.trim()).filter(Boolean);
  assert.ok(borrar.length === 2 && borrar.every((s) => s.startsWith('DELETE FROM') && s.includes(`dia = '${hoy}'`)));
});

test('cabeceras: solo lee Content-Type, Content-Length y Origin, y no guarda nada de lo demás', async () => {
  const l = LOTES.sesiones[23];
  const marcas = {
    'cf-connecting-ip': '203.0.113.77',
    'x-forwarded-for': '203.0.113.78',
    'x-real-ip': '203.0.113.79',
    'user-agent': 'zz-navegador-marca/1.0',
    'accept-language': 'zz-ZZ',
    referer: 'https://zz-referer.example/',
    cookie: 'zz=galleta',
    'cf-ipcountry': 'ZZ',
  };
  const r = await enviar('/datos/v1/lotes', l, { cabeceras: { ...marcas, origin: ORIGEN_JUEGO } });
  assert.equal(r.estado, 202);
  assert.deepEqual([...new Set(r.espia.cabeceras)].sort(), ['get:content-length', 'get:content-type', 'get:origin']);
  assert.deepEqual(r.espia.cf, []);
  for (const propiedad of r.espia.peticion) {
    assert.ok(['method', 'url', 'headers', 'cf', 'arrayBuffer'].includes(propiedad), `toca request.${propiedad}`);
  }
  const volcado = JSON.stringify(await sql('SELECT * FROM sesion')) + JSON.stringify(await sql('SELECT * FROM hecho'));
  for (const valor of Object.values(marcas)) assert.ok(!volcado.includes(valor), `guardó ${valor}`);
  medidas.cabeceras = { leidas: r.espia.cabeceras, propiedades_de_la_peticion: r.espia.peticion, cf: r.espia.cf };
});

test('medición: 20 sesiones de 100 hechos, bytes por fila y filas escritas por sesión', async () => {
  const antes = await sql('SELECT count(*) AS n FROM hecho');
  let primera = null;
  let ultima = null;
  const escritas = [];
  const relojes = [];
  for (const l of LOTES.sesiones.slice(0, 20)) {
    const t0 = performance.now();
    const r = await enviar('/datos/v1/lotes', l);
    relojes.push(performance.now() - t0);
    assert.equal(r.estado, 202);
    const metas = r.espia.d1.flatMap((x) => x.metas);
    primera ??= metas[0].size_after;
    ultima = metas.at(-1).size_after;
    escritas.push(metas.reduce((s, m) => s + (m?.rows_written ?? 0), 0));
  }
  const despues = await sql('SELECT count(*) AS n FROM hecho');
  const filas = despues[0].n - antes[0].n;
  const [contenido] = await sql(
    'SELECT avg(length(dia) + length(sesion) + length(tipo) + ifnull(length(reto), 0) + length(datos)) AS bytes_texto, ' +
      'avg(length(datos)) AS bytes_datos, max(length(datos)) AS max_datos, sum(tipo = \'rueda\') AS ruedas, count(*) AS filas FROM hecho',
  );
  const [sesiones] = await sql('SELECT avg(length(inicio)) AS bytes_inicio, count(*) AS n FROM sesion');
  medidas.sesiones = {
    lotes: 20,
    filas_hecho_nuevas: filas,
    filas_escritas_por_lote: escritas,
    size_after_inicio: primera,
    size_after_fin: ultima,
    bytes_por_fila_en_disco: Math.round((ultima - primera) / filas),
    bytes_por_fila_de_texto: Math.round(contenido.bytes_texto),
    bytes_datos_media: Math.round(contenido.bytes_datos),
    bytes_datos_max: contenido.max_datos,
    bytes_inicio_media: Math.round(sesiones.bytes_inicio),
    ms_reloj_por_lote_mediana: relojes.sort((a, b) => a - b)[Math.floor(relojes.length / 2)],
  };
  if (MEDIDAS) writeFileSync(MEDIDAS, JSON.stringify(medidas, null, 2));
});

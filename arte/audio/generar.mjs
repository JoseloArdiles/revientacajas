// Los sonidos del juego, calculados: no hay ni una grabación ni nada de otros. Desde la raíz del repositorio:
//
//   node arte/audio/generar.mjs            todo
//   node arte/audio/generar.mjs efectos    solo los efectos (o solo los «lugares»)
//   node arte/audio/comprobar.mjs          los mide, ya hechos
//
// Escribe en `app/static/audio/` cada sonido en Opus y en AAC, y en `app/src/lib/audio/manifiesto.ts` dónde está
// cada cosa, que es lo que lee el motor. El azar tiene semilla: con el mismo `ffmpeg` salen siempre los mismos
// archivos, byte a byte. Por eso no se guardan los maestros: se vuelven a calcular en unos segundos.
//
// Cómo suena cada efecto está en `efectos.mjs`, y cada sitio, en `lugares.mjs`.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { porLosDos, publicar } from './codificar.mjs';
import { EFECTOS, grabar } from './efectos.mjs';
import { LUGARES } from './lugares.mjs';
import { picoEnDb, sonoridad } from './medidas.mjs';
import { Azar, db, muestras, RITMO } from './sintesis.mjs';

const MANIFIESTO = new URL('../../app/src/lib/audio/manifiesto.ts', import.meta.url);

/** El silencio entre dos efectos de un paquete (5.13.8): ni uno se mete en el otro ni el códec los mezcla. */
const HUECO = 0.1;
/** Lo que se repite de un bucle antes y después: así el códec no nota dónde está la costura. */
const ANTES_Y_DESPUES = 0.04;

/**
 * Los dos paquetes. El de la interfaz se descarga con el primer gesto; el de la caja, al entrar en la primera. Entre
 * los dos no pasan de 60 KB en Opus.
 */
const PAQUETES = [
	{
		nombre: 'comun_efectos-interfaz',
		cuando: 'inicio',
		opus: '20k',
		efectos: ['ui_tecla', 'ui_interruptor', 'ui_regulador', 'modo_luz', 'ficha_papel', 'tranvia', 'llave_oxidada', 'ferro_pasos']
	},
	{
		nombre: 'comun_efectos-caja',
		cuando: 'caja',
		opus: '16500',
		efectos: [
			'dial_trinquete', 'rueda_alineada', 'cerca_cae', 'pestillo', 'puerta_abre', 'luz_dentro', 'sello_conforme',
			'escribano_lee', 'escribano_rechaza', 'nota_margen', 'alarma_suave', 'alarma_general', 'linterna', 'estetoscopio',
			'monedas', 'insignia'
		]
	}
];

/** Cuántas grabaciones distintas tiene cada efecto: lo dice `contenido/sonidos.toml`. */
function variaciones() {
	const toml = readFileSync(new URL('../../contenido/sonidos.toml', import.meta.url), 'utf8');
	const fichas = toml.split('[[sonido]]').slice(1);
	return Object.fromEntries(
		fichas.map((f) => [/^id = "(.+)"/m.exec(f)[1], Number(/^variaciones = (\d+)/m.exec(f)[1])])
	);
}

/** Un número sin decimales de sobra. */
const corto = (n) => Number(n.toFixed(5));

function paquete({ nombre, cuando, opus, efectos }, cuantas) {
	const trozos = [];
	const donde = {};
	let ahora = 0;
	const poner = (sonido) => {
		trozos.push([sonido, ahora]);
		// En centésimas justas: en el manifiesto se lee mejor.
		ahora = Math.ceil((ahora + sonido.length / RITMO + HUECO) * 100 - 1e-6) / 100;
	};
	for (const id of efectos) {
		const receta = EFECTOS[id];
		// La puerta dice qué grabación toca a cada tipo de caja: varias comparten la misma.
		const reparto = receta.grabaciones ?? Array.from({ length: cuantas[id] }, (_, i) => i);
		if (reparto.length !== cuantas[id]) throw new Error(`«${id}» tiene ${reparto.length} grabaciones, y no ${cuantas[id]}`);
		const hechas = Array.from({ length: Math.max(...reparto) + 1 }, (_, cual) => {
			const sonido = grabar(new Azar(`${id} ${cual}`), receta, cual);
			const trozo = { inicio: corto(ahora), duracion: corto(sonido.length / RITMO) };
			if (receta.bucle) {
				const n = muestras(ANTES_Y_DESPUES);
				const largo = Float64Array.from({ length: sonido.length + 2 * n }, (_, i) =>
					sonido[(i - n + sonido.length) % sonido.length]);
				trozo.inicio = corto(ahora + ANTES_Y_DESPUES);
				poner(largo);
			} else poner(sonido);
			return trozo;
		});
		donde[id] = reparto.map((cual) => hechas[cual]);
	}
	const todo = new Float64Array(muestras(ahora));
	for (const [sonido, desde] of trozos) todo.set(sonido, muestras(desde));
	const { direcciones, pesos } = publicar(nombre, [todo], { opus, aac: '64k' });
	contar(nombre, pesos, ahora);
	return { archivos: direcciones, cuando, efectos: donde };
}

/** Lo fuerte que suena un ambiente de media, y el pico que no pasa (5.13.6). */
const MEDIA = -24;
const TOPE = -4;

function lugar({ nombre, hacer, subtitulo, opus, aac, corte }) {
	let canales = hacer(new Azar(nombre));
	const volumen = db(MEDIA - sonoridad(porLosDos(canales)));
	canales = canales.map((c) => c.map((m) => m * volumen));
	// Alguna gota suelta puede asomar: se redondea solo lo que pasa de la mitad del tope.
	const tope = db(TOPE);
	canales = canales.map((c) =>
		c.map((m) => {
			const a = Math.abs(m);
			return a <= tope / 2 ? m : Math.sign(m) * (tope / 2) * (1 + Math.tanh((2 * a) / tope - 1));
		})
	);
	const duracion = canales[0].length / RITMO;
	const n = muestras(HUECO);
	const conRepaso = canales.map((c) =>
		Float64Array.from({ length: c.length + 2 * n }, (_, i) => c[(i - n + c.length) % c.length])
	);
	const { direcciones, pesos } = publicar(nombre, conRepaso, { opus, aac, corte });
	contar(nombre, pesos, duracion);
	console.log(`    ${sonoridad(porLosDos(canales)).toFixed(1)} LUFS, pico ${picoEnDb(canales).toFixed(1)} dBFS`);
	return { ambiente: { archivos: direcciones, inicio: HUECO, duracion: corto(duracion), subtitulo } };
}

function contar(nombre, { webm, m4a }, segundos) {
	const kb = (bytes) => `${(bytes / 1024).toFixed(1)} KB`;
	console.log(`${nombre}: ${segundos.toFixed(2)} s, ${kb(webm)} en Opus y ${kb(m4a)} en AAC`);
}

/** El manifiesto que hay, por si solo se rehace una parte. */
async function elDeAntes() {
	try {
		return (await import(`${MANIFIESTO}?${Date.now()}`)).MANIFIESTO;
	} catch {
		return { paquetes: [], lugares: {} };
	}
}

/** Escribe un valor como TypeScript, en el estilo del proyecto. */
function escrito(valor, margen = '') {
	if (typeof valor === 'string') return `'${valor.replaceAll("'", "\\'")}'`;
	if (typeof valor !== 'object') return String(valor);
	const dentro = `${margen}\t`;
	const partes = Array.isArray(valor)
		? valor.map((v) => escrito(v, dentro))
		: Object.entries(valor)
				.filter(([, v]) => v !== undefined)
				.map(([k, v]) => `${/^\w+$/.test(k) ? k : `'${k}'`}: ${escrito(v, dentro)}`);
	const [abre, cierra] = Array.isArray(valor) ? '[]' : '{}';
	const unaLinea = Array.isArray(valor) ? `[${partes.join(', ')}]` : `{ ${partes.join(', ')} }`;
	if (partes.length === 0) return `${abre}${cierra}`;
	if (!unaLinea.includes('\n') && unaLinea.length + margen.length < 90) return unaLinea;
	return `${abre}\n${partes.map((p) => dentro + p).join(',\n')}\n${margen}${cierra}`;
}

const que = process.argv[2];
const manifiesto = await elDeAntes();
if (que !== 'lugares') {
	const cuantas = variaciones();
	const sobran = Object.keys(EFECTOS).filter((id) => !PAQUETES.some((p) => p.efectos.includes(id)));
	if (sobran.length > 0) throw new Error(`no están en ningún paquete: ${sobran.join(', ')}`);
	manifiesto.paquetes = PAQUETES.map((p) => paquete(p, cuantas));
}
if (que !== 'efectos') {
	manifiesto.lugares = Object.fromEntries(Object.entries(LUGARES).map(([clave, l]) => [clave, lugar(l)]));
}
writeFileSync(
	fileURLToPath(MANIFIESTO),
	`// GENERADO por \`node arte/audio/generar.mjs\`. No lo edites a mano: cambia la receta y vuelve a ejecutarlo.
import type { Manifiesto } from './tipos.ts';

/** Dónde está cada sonido del juego. */
export const MANIFIESTO: Manifiesto = ${escrito(manifiesto)};
`
);

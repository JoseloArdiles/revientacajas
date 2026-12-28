// Los sonidos del juego, calculados: no hay ni una grabación ni nada de otros. Desde la raíz del repositorio:
//
//   node arte/audio/generar.mjs            todo
//   node arte/audio/generar.mjs efectos    solo los efectos, los «ambientes», los «sueltos» o la «musica»
//   node arte/audio/generar.mjs musica p02 y de un solo lugar, o el «remate»
//   node arte/audio/generar.mjs pesos      ninguno: solo apunta lo que pesan los que ya están publicados
//   node arte/audio/comprobar.mjs          los mide, ya hechos
//
// Escribe en `app/static/audio/` cada sonido en Opus y en AAC; en `app/src/lib/audio/manifiesto.ts`, dónde está
// cada cosa, que es lo que lee el motor, y en `pesos.ts`, a su lado, lo que pesa cada archivo. El azar tiene semilla:
// con el mismo `ffmpeg` salen siempre los mismos archivos, byte a byte. Por eso no se guardan los maestros: se vuelven
// a calcular en unos segundos.
//
// Cómo suena cada efecto está en `efectos.mjs`; cada sitio, en `lugares.mjs`, lo que se oye en él de vez en cuando, en
// `sueltos.mjs`, y lo que se toca, en `musica.mjs`.
import { readFileSync, statSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { porLosDos, publicar, PUBLICADOS } from './codificar.mjs';
import { DIALES, EFECTOS, grabar } from './efectos.mjs';
import { LUGARES } from './lugares.mjs';
import { picoEnDb, sonoridad } from './medidas.mjs';
import { componer, cuantoDura, PIEZAS, REMATE } from './musica.mjs';
import { Azar, cerrar, db, limitar, muestras, RITMO } from './sintesis.mjs';
import { grabarSuelto, SUELTOS } from './sueltos.mjs';

const MANIFIESTO = new URL('../../app/src/lib/audio/manifiesto.ts', import.meta.url);
/** Va aparte del manifiesto porque ese lo descarga quien juega, y los pesos solo los lee «Guardar el juego en este equipo». */
const PESOS = new URL('../../app/src/lib/audio/pesos.ts', import.meta.url);

/** El silencio entre dos efectos de un paquete (5.13.8): ni uno se mete en el otro ni el códec los mezcla. */
const HUECO = 0.1;
/** Lo que se repite de un bucle antes y después: así el códec no nota dónde está la costura. */
const ANTES_Y_DESPUES = 0.04;

/**
 * Los dos paquetes. El de la interfaz se descarga con el primer gesto; el de la caja, al entrar en la primera. Ninguno pasa de
 * 60 KB en Opus.
 */
const PAQUETES = [
	{
		nombre: 'comun_efectos-interfaz',
		cuando: 'inicio',
		opus: '20k',
		efectos: ['ui_tecla', 'ui_interruptor', 'ui_regulador', 'modo_luz', 'ficha_papel', 'tranvia', 'llave_oxidada', 'lija', 'ferro_pasos']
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

/** Unos sonidos cortos en un solo archivo, uno detrás de otro y con un silencio en medio. */
class Fila {
	#trozos = [];
	#ahora = 0;

	/** Lo pone el último y dice dónde ha quedado. */
	poner(sonido) {
		const inicio = this.#ahora;
		this.#trozos.push([sonido, inicio]);
		// En centésimas justas: en el manifiesto se lee mejor.
		this.#ahora = Math.ceil((inicio + sonido.length / RITMO + HUECO) * 100 - 1e-6) / 100;
		return { inicio: corto(inicio), duracion: corto(sonido.length / RITMO) };
	}

	publicar(nombre, codigo) {
		const todo = new Float64Array(muestras(this.#ahora));
		for (const [sonido, desde] of this.#trozos) todo.set(sonido, muestras(desde));
		const { direcciones, pesos } = publicar(nombre, [todo], codigo);
		contar(nombre, pesos, this.#ahora);
		return direcciones;
	}
}

function paquete({ nombre, cuando, opus, efectos }, cuantas) {
	const fila = new Fila();
	const donde = {};
	for (const id of efectos) {
		const receta = EFECTOS[id];
		// La puerta dice qué grabación toca a cada tipo de caja: varias comparten la misma.
		const reparto = receta.grabaciones ?? Array.from({ length: cuantas[id] }, (_, i) => i);
		if (reparto.length !== cuantas[id]) throw new Error(`«${id}» tiene ${reparto.length} grabaciones, y no ${cuantas[id]}`);
		const hechas = Array.from({ length: Math.max(...reparto) + 1 }, (_, cual) => {
			const sonido = grabar(new Azar(`${id} ${cual}`), receta, cual);
			if (!receta.bucle) return fila.poner(sonido);
			const n = muestras(ANTES_Y_DESPUES);
			const largo = Float64Array.from({ length: sonido.length + 2 * n }, (_, i) =>
				sonido[(i - n + sonido.length) % sonido.length]);
			const { inicio } = fila.poner(largo);
			return { inicio: corto(inicio + ANTES_Y_DESPUES), duracion: corto(sonido.length / RITMO) };
		});
		donde[id] = reparto.map((cual) => hechas[cual]);
	}
	return { archivos: fila.publicar(nombre, { opus, aac: '64k' }), cuando, efectos: donde };
}

/**
 * Los sonidos del dial que se compran (3.11.2). Van aparte porque casi nadie los tiene todos: se descargan si hay uno puesto o
 * si se escuchan en la tienda. Duran lo mismo y suenan igual de fuerte que el de serie, y con las mismas grabaciones.
 */
function diales(cuantas) {
	const fila = new Fila();
	const { dura, pico } = EFECTOS.dial_trinquete;
	const sonidos = Object.fromEntries(
		Object.entries(DIALES).map(([id, hacer]) => [
			id,
			Array.from({ length: cuantas.dial_trinquete }, (_, cual) => fila.poner(grabar(new Azar(`${id} ${cual}`), { dura, pico, hacer }, cual)))
		])
	);
	return { archivos: fila.publicar('comun_efectos-dial', { opus: '24k', aac: '64k' }), sonidos };
}

/** Lo que se oye de vez en cuando en un sitio: todas las grabaciones en un archivo, de un solo canal. */
function sueltos({ nombre, subtitulo, sonidos, opus = '24k' }) {
	const fila = new Fila();
	const lista = Object.entries(sonidos).map(([id, receta]) => ({
		id,
		veces: receta.veces,
		afinado: receta.afinado,
		trozos: Array.from({ length: receta.cuantas }, (_, cual) => fila.poner(grabarSuelto(new Azar(`${nombre} ${id} ${cual}`), receta, cual)))
	}));
	return { archivos: fila.publicar(nombre, { opus, aac: '48k' }), subtitulo, sonidos: lista };
}

/** Un bucle con un poco de su final delante y de su principio detrás (`bucle.ts` dice para qué). */
function publicarBucle(nombre, canales, codigo) {
	const n = muestras(HUECO);
	const conRepaso = canales.map((c) =>
		Float64Array.from({ length: c.length + 2 * n }, (_, i) => c[(i - n + c.length) % c.length])
	);
	const { direcciones, pesos } = publicar(nombre, conRepaso, codigo);
	contar(nombre, pesos, canales[0].length / RITMO);
	console.log(`    ${sonoridad(porLosDos(canales)).toFixed(1)} LUFS, pico ${picoEnDb(canales).toFixed(1)} dBFS`);
	return direcciones;
}

/** Lo sube o lo baja todo hasta que suena, de media, a esos LUFS. */
function aVolumen(canales, lufs) {
	const volumen = db(lufs - sonoridad(porLosDos(canales)));
	return canales.map((c) => c.map((m) => m * volumen));
}

/** Lo fuerte que suena un ambiente de media, y el pico que no pasa (5.13.6). */
const MEDIA = -24;
const TOPE = -4;

function ambiente({ nombre, hacer, subtitulo, opus, aac, corte }) {
	// Alguna gota suelta puede asomar: se redondea solo lo que pasa de la mitad del tope.
	const tope = db(TOPE);
	const canales = aVolumen(hacer(new Azar(nombre)), MEDIA).map((c) =>
		c.map((m) => {
			const a = Math.abs(m);
			return a <= tope / 2 ? m : Math.sign(m) * (tope / 2) * (1 + Math.tanh((2 * a) / tope - 1));
		})
	);
	const archivos = publicarBucle(nombre, canales, { opus, aac, corte });
	return { archivos, inicio: HUECO, duracion: corto(canales[0].length / RITMO), subtitulo };
}

/**
 * Lo mismo para la música. El plan parte de -18, pero con los reguladores como vienen la taparía casi todo lo que pasa en
 * la caja: así, el clic de la rueda queda 4 dB por encima [medido]. El códec cambia un poco los picos: hasta el -1,5 del
 * plan queda margen.
 */
const MEDIA_MUSICA = -20;
const TOPE_MUSICA = -4;
/** Con esto, la pieza más larga pesa unos 300 KB: el plan pone 320 por lugar. */
const CODIGO_MUSICA = { opus: '36k', aac: '64k' };
/** Las capas: la armonía es la que abre el sitio, y va en los dos canales. Las tres juntas caben en lo que queda de la parada. */
const CODIGO_CAPAS = {
	base: { opus: '22k', aac: '48k', canales: 1 },
	armonia: { opus: '34k', aac: '64k', canales: 2 },
	melodia: { opus: '22k', aac: '48k', canales: 1 }
};

/** La pieza y sus capas, a su volumen. Manda la pieza: a cada capa se le hace lo mismo, y juntas suenan como ella. */
function mezclada(pieza) {
	const { pista, capas } = componer(new Azar(pieza.nombre), pieza);
	let todo = [pista, ...Object.values(capas)];
	// El limitador quita un poco de volumen: con dos pasadas vuelve a su sitio.
	for (let i = 0; i < 2; i++) {
		const volumen = db(MEDIA_MUSICA - sonoridad(porLosDos(todo[0])));
		todo = todo.map((canales) => canales.map((c) => c.map((m) => m * volumen)));
		const [manda] = todo;
		todo = todo.map((canales) => limitar(canales, db(TOPE_MUSICA), manda));
	}
	return { pista: todo[0], capas: Object.fromEntries(Object.keys(capas).map((capa, i) => [capa, todo[i + 1]])) };
}

function musica(pieza) {
	const { nombre, ritmo, subtitulo, entradas } = pieza;
	const { pista, capas } = mezclada(pieza);
	if (pista[0].length !== muestras(cuantoDura(ritmo))) throw new Error(`«${nombre}» no dura sus compases justos`);
	const archivos = {};
	for (const [capa, suya] of entradas ? Object.entries(capas) : []) {
		const { canales, ...codigo } = CODIGO_CAPAS[capa];
		const junto = canales === 1 ? [suya[0].map((m, i) => (m + suya[1][i]) / 2)] : suya;
		archivos[capa] = publicarBucle(`${nombre}-${capa}`, junto, codigo);
	}
	return {
		ritmo,
		inicio: HUECO,
		capas: entradas && archivos,
		pista: publicarBucle(nombre, pista, CODIGO_MUSICA),
		subtitulo,
		entradas
	};
}

/** Lo que se adelanta el primer músico, como mucho: sin este poco, su nota empezaría cortada. */
const ANTES_DEL_REMATE = 0.012;

/** El remate no se repite: empieza con el «clac» y se va apagando. */
function remate() {
	const { pista } = mezclada(REMATE);
	const [n, antes] = [muestras(REMATE.dura), muestras(ANTES_DEL_REMATE)];
	const canales = pista.map((c) => cerrar(Float64Array.from({ length: n }, (_, i) => c[(i - antes + c.length) % c.length]), 0.8));
	const { direcciones, pesos } = publicar(REMATE.nombre, canales, { opus: '46k', aac: '96k' });
	contar(REMATE.nombre, pesos, REMATE.dura);
	console.log(`    ${sonoridad(canales).toFixed(1)} LUFS, pico ${picoEnDb(canales).toFixed(1)} dBFS`);
	return direcciones;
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

/** Las direcciones de todos los archivos que nombra el manifiesto, sin repetir y en orden. */
function direccionesDe(valor) {
	if (typeof valor === 'string') return valor.startsWith('/audio/') ? [valor] : [];
	if (typeof valor !== 'object' || valor === null) return [];
	return [...new Set(Object.values(valor).flatMap(direccionesDe))].sort();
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

const [que, soloEn] = process.argv.slice(2);
const toca = (parte) => que === undefined || que === parte;
const manifiesto = await elDeAntes();
const remateDeAntes = manifiesto.lugares.plano?.musica?.capas?.remate;
if (toca('efectos')) {
	const cuantas = variaciones();
	const sobran = Object.keys(EFECTOS).filter((id) => !PAQUETES.some((p) => p.efectos.includes(id)));
	if (sobran.length > 0) throw new Error(`no están en ningún paquete: ${sobran.join(', ')}`);
	manifiesto.paquetes = PAQUETES.map((p) => paquete(p, cuantas));
	manifiesto.dial = diales(cuantas);
}
for (const [parte, clave, recetas, hacer] of [
	['ambientes', 'ambiente', LUGARES, ambiente],
	['sueltos', 'sueltos', SUELTOS, sueltos],
	['musica', 'musica', PIEZAS, musica]
]) {
	for (const lugar of Object.keys(recetas)) {
		if (!toca(parte) || (soloEn && soloEn !== lugar)) continue;
		manifiesto.lugares[lugar] = { ...manifiesto.lugares[lugar], [clave]: hacer(recetas[lugar]) };
	}
}
// El remate es el mismo para todos los lugares donde se abre una caja. En la cámara solo hay una escena.
const suena = (toca('musica') && (!soloEn || soloEn === 'remate') ? remate() : undefined) ?? remateDeAntes;
for (const [lugar, { musica }] of Object.entries(manifiesto.lugares)) {
	if (lugar === 'banco-camara' || !musica || !suena) continue;
	musica.capas = { ...musica.capas, remate: suena };
	musica.entradas = { ...musica.entradas, remate: REMATE.subtitulo };
}
writeFileSync(
	fileURLToPath(MANIFIESTO),
	`// GENERADO por \`node arte/audio/generar.mjs\`. No lo edites a mano: cambia la receta y vuelve a ejecutarlo.
import type { Manifiesto } from './tipos.ts';

/** Dónde está cada sonido del juego. */
export const MANIFIESTO: Manifiesto = ${escrito(manifiesto)};
`
);
const pesos = direccionesDe(manifiesto).map((a) => [a, statSync(join(PUBLICADOS, basename(a))).size]);
writeFileSync(
	fileURLToPath(PESOS),
	`// GENERADO por \`node arte/audio/generar.mjs\`, con el manifiesto. No lo edites a mano.

/** Lo que pesa cada archivo de sonido, en bytes. */
export const PESOS: Readonly<Record<string, number>> = ${escrito(Object.fromEntries(pesos))};
`
);

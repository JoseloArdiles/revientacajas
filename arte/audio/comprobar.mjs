// Mide los sonidos que hay en `app/static/audio/`, ya codificados y descodificados: tal como los oye el juego.
//
//   node arte/audio/comprobar.mjs                   la tabla, y un error si algo se sale
//   node arte/audio/comprobar.mjs --fotos carpeta   además, el espectrograma de cada archivo, para mirarlo
//
// No hace falta oírlos para saber que ninguno satura, llega tarde, se corta, chasquea al repetirse o es un pitido.
// Que gusten, eso no lo dice.
import { mkdirSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { coser } from '../../app/src/lib/audio/bucle.ts';
import { MANIFIESTO } from '../../app/src/lib/audio/manifiesto.ts';
import { SONIDOS } from '../../app/src/lib/audio/sonidos.ts';
import { descodificar, enBruto, ffmpeg, porLosDos, PUBLICADOS } from './codificar.mjs';
import {
	centroide,
	costura,
	golpeDeVoz,
	grano,
	picoEnDb,
	porEncimaDe,
	pureza,
	silencioInicial,
	sonoridad
} from './medidas.mjs';
import { muestras, RITMO } from './sintesis.mjs';

/** Los picos de cada bus (5.13.6), con medio decibelio para lo que redondea el códec. */
const TOPES = { interfaz: -11.5, efectos: -5.5, musica: -1.5, ambiente: -3 };
const KB = 1024;

const problemas = [];
const debe = (bien, mensaje) => bien || problemas.push(mensaje);
const archivoDe = (direccion) => join(PUBLICADOS, direccion.replace('/audio/', ''));
const peso = (direccion) => statSync(archivoDe(direccion)).size;
const recortar = (canal, { inicio, duracion }) => canal.slice(muestras(inicio), muestras(inicio + duracion));
/** Une el bucle como lo hace el juego al cargarlo. */
const coserlo = (canales, trozo) =>
	coser({ sampleRate: RITMO, numberOfChannels: canales.length, getChannelData: (i) => canales[i] }, trozo);
const fila = (...celdas) => console.log(celdas.map((c, i) => (i ? String(c).padStart(8) : String(c).padEnd(24))).join(''));

const fotos = process.argv[2] === '--fotos' ? process.argv[3] : undefined;
if (fotos) mkdirSync(fotos, { recursive: true });

/** El espectrograma: el tiempo a lo ancho, los hercios a lo alto y la fuerza en el color. */
function foto(nombre, canal, ancho) {
	ffmpeg(
		['-f', 'f32le', '-ar', `${RITMO}`, '-ac', '1', '-i', 'pipe:0', '-lavfi',
			`showspectrumpic=s=${ancho}x420:scale=log:stop=9000:drange=80:legend=1`,
			'-update', '1', '-y', join(fotos, `${nombre}.png`)],
		enBruto([canal])
	);
}

for (const formato of ['webm', 'm4a']) {
	console.log(`\n--- Los efectos, en ${formato} ---`);
	fila('', 'dura s', 'pico dB', 'LUFS', 'empieza', 'centro', 'pureza', 'costura');
	for (const paquete of MANIFIESTO.paquetes) {
		const [canal] = descodificar(archivoDe(paquete.archivos[formato]), 1);
		for (const [id, trozos] of Object.entries(paquete.efectos)) {
			const { bus, bucle, variaciones, afinado } = SONIDOS[id];
			debe(trozos.length === variaciones, `${id}: tiene ${trozos.length} grabaciones, y la tabla dice ${variaciones}`);
			const distintos = [...new Map(trozos.map((t) => [t.inicio, t])).values()];
			for (const [cual, trozo] of distintos.entries()) {
				if (bucle) coserlo([canal], trozo);
				const sonido = recortar(canal, trozo);
				const quien = distintos.length > 1 ? `${id} ${cual}` : id;
				const pico = picoEnDb([sonido]);
				const empieza = silencioInicial(sonido);
				const junta = bucle ? costura(canal, trozo.inicio, trozo.duracion) : undefined;
				const pura = pureza(sonido);
				fila(quien, trozo.duracion.toFixed(2), pico.toFixed(1), golpeDeVoz([sonido]).toFixed(1),
					`${(empieza * 1000).toFixed(1)} ms`, centroide(sonido).toFixed(0), `${(pura * 100).toFixed(0)} %`,
					junta === undefined ? '' : junta.toFixed(2));
				debe(pico <= TOPES[bus], `${quien} (${formato}): el pico llega a ${pico.toFixed(1)} dBFS`);
				debe(bucle || empieza < 0.012, `${quien} (${formato}): tarda ${(empieza * 1000).toFixed(0)} ms en empezar`);
				debe(junta === undefined || junta < 3, `${quien} (${formato}): el bucle chasquea (${junta?.toFixed(1)})`);
				// Lo que toca notas sí concentra la energía en ellas, y el latido casi no tiene más que graves.
				debe(afinado || id === 'estetoscopio' || pura < 0.8, `${quien} (${formato}): casi es un tono limpio`);
				if (id.startsWith('alarma')) {
					const agudo = porEncimaDe(sonido, 4000);
					debe(agudo < 0.02, `${quien} (${formato}): un ${(agudo * 100).toFixed(0)} % va por encima de 4 kHz`);
				}
				const cola = picoEnDb([sonido.slice(-muestras(0.003))]);
				debe(bucle || cola < pico - 20, `${quien} (${formato}): se corta al final`);
			}
		}
		if (fotos && formato === 'webm') {
			const nombre = paquete.archivos.webm.replace('/audio/', '').split('.')[0];
			for (let i = 0; i * 5 * RITMO < canal.length; i++) {
				foto(`${nombre}-${i}`, canal.slice(i * 5 * RITMO, (i + 1) * 5 * RITMO), 1500);
			}
		}
	}
}

console.log('\n--- Los ambientes ---');
fila('', 'dura s', 'pico dB', 'LUFS', 'centro', 'costura', 'más-menos', 'grano');
for (const [nombre, { ambiente }] of Object.entries(MANIFIESTO.lugares)) {
	if (!ambiente) continue;
	for (const formato of ['webm', 'm4a']) {
		const canales = descodificar(archivoDe(ambiente.archivos[formato]));
		const { inicio = 0, duracion } = ambiente;
		coserlo(canales, { inicio, duracion });
		const bucle = porLosDos(canales).map((c) => recortar(c, { inicio, duracion }));
		const pico = picoEnDb(bucle);
		const media = sonoridad(bucle);
		const junta = Math.max(...canales.map((c) => costura(c, inicio, duracion)));
		// Trozos de 2 segundos: si uno sonara mucho más que otro, se notaría la vuelta.
		const partes = Array.from({ length: Math.floor(duracion / 2) }, (_, i) =>
			sonoridad(bucle.map((c) => recortar(c, { inicio: i * 2, duracion: 2 }))));
		const vaiven = Math.max(...partes) - Math.min(...partes);
		fila(`${nombre} (${formato})`, duracion.toFixed(2), pico.toFixed(1), media.toFixed(1), centroide(bucle[0]).toFixed(0),
			junta.toFixed(2), `${vaiven.toFixed(1)} dB`, grano(bucle[0]).toFixed(1));
		debe(pico <= TOPES.ambiente, `${nombre} (${formato}): el pico llega a ${pico.toFixed(1)} dBFS`);
		debe(Math.abs(media + 24) < 1.5, `${nombre} (${formato}): suena a ${media.toFixed(1)} LUFS, y son -24`);
		debe(junta < 3, `${nombre} (${formato}): el bucle chasquea (${junta.toFixed(1)})`);
		debe(vaiven < 6, `${nombre} (${formato}): sube y baja ${vaiven.toFixed(1)} dB`);
		debe(grano(bucle[0]) > 5, `${nombre} (${formato}): suena a siseo, no se distinguen las gotas`);
		if (fotos && formato === 'webm') foto(`ambiente-${nombre}`, bucle[0], 1500);
	}
}

console.log('\n--- Lo que pesa cada archivo (el límite es el del Opus) ---');
const efectos = MANIFIESTO.paquetes.map((p) => p.archivos);
for (const archivos of [...efectos, ...Object.values(MANIFIESTO.lugares).map((l) => l.ambiente?.archivos)]) {
	if (!archivos) continue;
	const pesa = peso(archivos.webm);
	const tope = /\/p\d\d/.test(archivos.webm) ? 340 : 60;
	fila(archivos.webm.replace('/audio/', '').split('.')[0], `${(pesa / KB).toFixed(1)} KB`, `${(peso(archivos.m4a) / KB).toFixed(1)} KB`);
	debe(pesa <= tope * KB, `${archivos.webm} pesa ${(pesa / KB).toFixed(1)} KB, y son ${tope}`);
}
const total = efectos.reduce((suma, a) => suma + peso(a.webm), 0);
fila('Todos los efectos', `${(total / KB).toFixed(1)} KB`);
debe(total <= 60 * KB, `los efectos pesan ${(total / KB).toFixed(1)} KB entre todos, y son 60`);

const usados = new Set([...efectos, ...Object.values(MANIFIESTO.lugares).map((l) => l.ambiente?.archivos ?? {})].flatMap(Object.values));
for (const archivo of readdirSync(PUBLICADOS)) {
	const suelto = statSync(join(PUBLICADOS, archivo)).isFile() && !usados.has(`/audio/${archivo}`);
	debe(!suelto, `${archivo} no lo usa nadie: bórralo`);
}

console.log(problemas.length ? `\nHay que arreglar:\n- ${problemas.join('\n- ')}` : '\nTodo en su sitio.');
process.exitCode = problemas.length ? 1 : 0;

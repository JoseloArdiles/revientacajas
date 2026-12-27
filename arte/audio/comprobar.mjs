// Mide los sonidos que hay en `app/static/audio/`, ya codificados y descodificados: tal como los oye el juego.
//
//   node arte/audio/comprobar.mjs                   la tabla, y un error si algo se sale
//   node arte/audio/comprobar.mjs --fotos carpeta   además, el espectrograma de cada archivo, para mirarlo
//   node arte/audio/comprobar.mjs --solo p15        solo lo de un lugar: segundos, y no minutos
//
// No hace falta oírlos para saber que ninguno satura, llega tarde, se corta, chasquea al repetirse o es un pitido.
// Que gusten, eso no lo dice.
import { mkdirSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { coser } from '../../app/src/lib/audio/bucle.ts';
import { RITMOS } from '../../app/src/lib/audio/formato.ts';
import { MANIFIESTO } from '../../app/src/lib/audio/manifiesto.ts';
import { SONIDOS } from '../../app/src/lib/audio/sonidos.ts';
import { descodificar, enBruto, ffmpeg, porLosDos, PUBLICADOS } from './codificar.mjs';
import {
	centroide,
	continua,
	costura,
	golpeDeVoz,
	grano,
	picoEnDb,
	porEncimaDe,
	pureza,
	silencioInicial,
	sonoridad
} from './medidas.mjs';
import { CAPAS, choques, cuantoDura, PIEZAS, REMATE } from './musica.mjs';
import { filtrar, muestras, RITMO } from './sintesis.mjs';
import { SUELTOS } from './sueltos.mjs';

/** Los picos de cada bus (5.13.6), con medio decibelio para lo que redondea el códec. */
const TOPES = { interfaz: -11.5, efectos: -5.5, musica: -1.5, ambiente: -3 };
const KB = 1024;

const problemas = [];
const debe = (bien, mensaje) => bien || problemas.push(mensaje);
const archivoDe = (direccion) => join(PUBLICADOS, direccion.replace('/audio/', ''));
const peso = (direccion) => statSync(archivoDe(direccion)).size;
const recortar = (canal, { inicio, duracion }) => canal.slice(muestras(inicio), muestras(inicio + duracion));
/** Lo que ocupa en la memoria un sonido descodificado, en bytes. */
const ocupa = (direccion, ritmo = RITMO) =>
	descodificar(archivoDe(direccion)).reduce((suma, c) => suma + (c.length * 4 * ritmo) / RITMO, 0);
/** Une el bucle como lo hace el juego al cargarlo. */
const coserlo = (canales, trozo) =>
	coser({ sampleRate: RITMO, numberOfChannels: canales.length, getChannelData: (i) => canales[i] }, trozo);
const fila = (...celdas) => console.log(celdas.map((c, i) => (i ? String(c).padStart(8) : String(c).padEnd(24))).join(''));

/** Lo que va detrás de una opción: `--fotos carpeta`. */
const opcion = (cual) => (process.argv.includes(cual) ? process.argv[process.argv.indexOf(cual) + 1] : undefined);
const fotos = opcion('--fotos');
const solo = opcion('--solo');
const LUGARES = Object.entries(MANIFIESTO.lugares).filter(([lugar]) => !solo || lugar === solo);
debe(LUGARES.length > 0, `no hay ningún lugar que se llame ${solo}`);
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

/** Mide una grabación de un efecto y la compara con lo que le toca a su `ficha`. Devuelve lo fuerte que suena. */
function medir(quien, formato, canal, trozo, { bus, bucle, afinado }) {
	if (bucle) coserlo([canal], trozo);
	const sonido = recortar(canal, trozo);
	const pico = picoEnDb([sonido]);
	const suena = golpeDeVoz([sonido]);
	const empieza = silencioInicial(sonido);
	const junta = bucle ? costura(canal, trozo.inicio, trozo.duracion) : undefined;
	const pura = pureza(sonido);
	fila(quien, trozo.duracion.toFixed(2), pico.toFixed(1), suena.toFixed(1), `${(empieza * 1000).toFixed(1)} ms`,
		centroide(sonido).toFixed(0), `${(pura * 100).toFixed(0)} %`, junta === undefined ? '' : junta.toFixed(2));
	debe(pico <= TOPES[bus], `${quien} (${formato}): el pico llega a ${pico.toFixed(1)} dBFS`);
	debe(bucle || empieza < 0.012, `${quien} (${formato}): tarda ${(empieza * 1000).toFixed(0)} ms en empezar`);
	debe(junta === undefined || junta < 3, `${quien} (${formato}): el bucle chasquea (${junta?.toFixed(1)})`);
	// Lo que toca notas sí concentra la energía en ellas, y el latido casi no tiene más que graves.
	debe(afinado || quien === 'estetoscopio' || pura < 0.8, `${quien} (${formato}): casi es un tono limpio`);
	if (quien.startsWith('alarma')) {
		const agudo = porEncimaDe(sonido, 4000);
		debe(agudo < 0.02, `${quien} (${formato}): un ${(agudo * 100).toFixed(0)} % va por encima de 4 kHz`);
	}
	const cola = picoEnDb([sonido.slice(-muestras(0.003))]);
	debe(bucle || cola < pico - 20, `${quien} (${formato}): se corta al final`);
	return suena;
}

const media = (lista) => lista.reduce((a, b) => a + b, 0) / lista.length;

for (const formato of solo ? [] : ['webm', 'm4a']) {
	console.log(`\n--- Los efectos, en ${formato} ---`);
	fila('', 'dura s', 'pico dB', 'LUFS', 'empieza', 'centro', 'pureza', 'costura');
	const volumen = {};
	for (const paquete of MANIFIESTO.paquetes) {
		const [canal] = descodificar(archivoDe(paquete.archivos[formato]), 1);
		for (const [id, trozos] of Object.entries(paquete.efectos)) {
			const { variaciones } = SONIDOS[id];
			debe(trozos.length === variaciones, `${id}: tiene ${trozos.length} grabaciones, y la tabla dice ${variaciones}`);
			const distintos = [...new Map(trozos.map((t) => [t.inicio, t])).values()];
			volumen[id] = media(distintos.map((trozo, cual) =>
				medir(distintos.length > 1 ? `${id} ${cual}` : id, formato, canal, trozo, SONIDOS[id])));
		}
		if (fotos && formato === 'webm') {
			const nombre = paquete.archivos.webm.replace('/audio/', '').split('.')[0];
			for (let i = 0; i * 5 * RITMO < canal.length; i++) {
				foto(`${nombre}-${i}`, canal.slice(i * 5 * RITMO, (i + 1) * 5 * RITMO), 1500);
			}
		}
	}
	// Los del Mercado cambian cómo suena el dial, y nada más (3.11.2): ni duran más que el de serie ni se oyen más.
	const [canal] = descodificar(archivoDe(MANIFIESTO.dial.archivos[formato]), 1);
	const [deSerie] = MANIFIESTO.paquetes.map((p) => p.efectos.dial_trinquete).filter(Boolean);
	for (const [id, trozos] of Object.entries(MANIFIESTO.dial.sonidos)) {
		const suena = media(trozos.map((trozo, cual) => medir(`${id.replace('sonido_', '')} ${cual}`, formato, canal, trozo, SONIDOS.dial_trinquete)));
		const distinto = suena - volumen.dial_trinquete;
		debe(trozos.length === deSerie.length, `${id}: tiene ${trozos.length} grabaciones, y el de serie, ${deSerie.length}`);
		debe(trozos.every((t) => t.duracion === deSerie[0].duracion), `${id}: no dura lo mismo que el de serie`);
		debe(distinto < 1.5 && distinto > -4, `${id} (${formato}): suena ${distinto.toFixed(1)} dB más que el de serie`);
	}
}

console.log('\n--- Los ambientes ---');
fila('', 'dura s', 'pico dB', 'LUFS', 'centro', 'costura', 'más-menos', 'grano');
for (const [nombre, { ambiente }] of LUGARES) {
	if (!ambiente) continue;
	for (const formato of ['webm', 'm4a']) {
		const canales = descodificar(archivoDe(ambiente.archivos[formato]));
		const { inicio = 0, duracion } = ambiente;
		coserlo(canales, { inicio, duracion });
		const bucle = porLosDos(canales).map((c) => recortar(c, { inicio, duracion }));
		const pico = picoEnDb(bucle);
		const nivel = sonoridad(bucle);
		const junta = Math.max(...canales.map((c) => costura(c, inicio, duracion)));
		// Trozos de 2 segundos: si uno sonara mucho más que otro, se notaría la vuelta.
		const partes = Array.from({ length: Math.floor(duracion / 2) }, (_, i) =>
			sonoridad(bucle.map((c) => recortar(c, { inicio: i * 2, duracion: 2 }))));
		const vaiven = Math.max(...partes) - Math.min(...partes);
		fila(`${nombre} (${formato})`, duracion.toFixed(2), pico.toFixed(1), nivel.toFixed(1), centroide(bucle[0]).toFixed(0),
			junta.toFixed(2), `${vaiven.toFixed(1)} dB`, grano(bucle[0]).toFixed(1));
		debe(pico <= TOPES.ambiente, `${nombre} (${formato}): el pico llega a ${pico.toFixed(1)} dBFS`);
		debe(Math.abs(nivel + 24) < 1.5, `${nombre} (${formato}): suena a ${nivel.toFixed(1)} LUFS, y son -24`);
		debe(junta < 3, `${nombre} (${formato}): el bucle chasquea (${junta.toFixed(1)})`);
		debe(vaiven < 6, `${nombre} (${formato}): sube y baja ${vaiven.toFixed(1)} dB`);
		// Dentro de un edificio casi nada pasa de 700 Hz, y lo que pasa es el aire: solo se mira donde se oye.
		const alto = porEncimaDe(bucle[0], 700);
		debe(alto < 0.1 || grano(bucle[0]) > 5, `${nombre} (${formato}): suena a siseo, no se distinguen las gotas`);
		if (fotos && formato === 'webm') foto(`ambiente-${nombre}`, bucle[0], 1500);
	}
}

console.log('\n--- Lo que suena de vez en cuando ---');
fila('', 'dura s', 'pico dB', 'LUFS', 'empieza', 'centro', '> 3 kHz');
for (const [lugar, { ambiente, sueltos }] of LUGARES) {
	// En la cámara del Banco solo hay música.
	debe(sueltos || !ambiente, `${lugar}: no tiene sonidos sueltos`);
	for (const formato of sueltos ? ['webm', 'm4a'] : []) {
		const canales = descodificar(archivoDe(sueltos.archivos[formato]));
		debe(canales.length === 1, `los sueltos de ${lugar} (${formato}) van en ${canales.length} canales: dónde suenan lo decide el juego`);
		for (const { id, trozos } of sueltos.sonidos) {
			const { nivel } = SUELTOS[lugar].sonidos[id];
			for (const [cual, trozo] of trozos.entries()) {
				const sonido = recortar(canales[0], trozo);
				const quien = `${lugar} ${id} ${cual}`;
				const pico = picoEnDb([sonido]);
				const suena = sonoridad([sonido]);
				const empieza = silencioInicial(sonido);
				if (formato === 'webm') {
					fila(quien, trozo.duracion.toFixed(2), pico.toFixed(1), suena.toFixed(1), `${(empieza * 1000).toFixed(0)} ms`,
						centroide(sonido).toFixed(0), `${(porEncimaDe(sonido, 3000) * 100).toFixed(1)} %`);
				}
				// Al códec se le van un par de decibelios en los golpes secos.
				debe(pico <= -6, `${quien} (${formato}): el pico llega a ${pico.toFixed(1)} dBFS`);
				debe(Math.abs(suena - nivel) < 2, `${quien} (${formato}): suena a ${suena.toFixed(1)} LUFS, y son ${nivel}`);
				// Un tranvía o un cartucho se oyen venir; lo demás empieza y ya está.
				debe(empieza < 0.7, `${quien} (${formato}): tarda ${empieza.toFixed(2)} s en empezar`);
				debe(trozo.duracion < 13, `${quien}: dura ${trozo.duracion.toFixed(1)} s, y es algo que pasa y se va`);
				debe(picoEnDb([sonido.slice(-muestras(0.003))]) < pico - 35, `${quien} (${formato}): se corta al final`);
			}
		}
		if (fotos && formato === 'webm') foto(`sueltos-${lugar}`, canales[0], 1500);
	}
}

console.log('\n--- La música ---');
fila('', 'dura s', 'pico dB', 'LUFS', 'altavoz', 'centro', '> 3 kHz', 'costura', 'más-menos', 'continua');
for (const [lugar, { musica }] of LUGARES) {
	if (!musica) continue;
	const { ritmo, inicio = 0, pista } = musica;
	const duracion = cuantoDura(ritmo);
	for (const formato of ['webm', 'm4a']) {
		const canales = descodificar(archivoDe(pista[formato]));
		coserlo(canales, { inicio, duracion });
		const bucle = porLosDos(canales).map((c) => recortar(c, { inicio, duracion }));
		const quien = `${lugar} (${formato})`;
		const pico = picoEnDb(bucle);
		const nivel = sonoridad(bucle);
		// Lo que queda en un portátil o en un móvil, que por debajo de 200 Hz apenas dan nada.
		const pequeno = sonoridad(bucle.map((c) => filtrar(filtrar(c, 'agudos', 200), 'agudos', 200)));
		const agudo = porEncimaDe(bucle[0], 3000);
		const junta = Math.max(...canales.map((c) => costura(c, inicio, duracion)));
		const partes = Array.from({ length: Math.floor(duracion / 3) }, (_, i) =>
			sonoridad(bucle.map((c) => recortar(c, { inicio: i * 3, duracion: 3 }))));
		const vaiven = Math.max(...partes) - Math.min(...partes);
		const quieta = Math.max(...bucle.map(continua));
		fila(quien, duracion.toFixed(2), pico.toFixed(1), nivel.toFixed(1), pequeno.toFixed(1), centroide(bucle[0]).toFixed(0),
			`${(agudo * 100).toFixed(2)} %`, junta.toFixed(2), `${vaiven.toFixed(1)} dB`, `${quieta.toFixed(0)} dB`);
		debe(pico <= TOPES.musica, `${quien}: el pico llega a ${pico.toFixed(1)} dBFS`);
		debe(Math.abs(nivel + 20) < 1, `${quien}: suena a ${nivel.toFixed(1)} LUFS, y son -20`);
		debe(pequeno > -26, `${quien}: en un altavoz pequeño casi no se oye (${pequeno.toFixed(1)} LUFS)`);
		debe(agudo < 0.03, `${quien}: un ${(agudo * 100).toFixed(0)} % va por encima de 3 kHz`);
		debe(junta < 3, `${quien}: el bucle chasquea (${junta.toFixed(1)})`);
		debe(vaiven < 7, `${quien}: sube y baja ${vaiven.toFixed(1)} dB`);
		debe(quieta < -60, `${quien}: la onda está descentrada (${quieta.toFixed(0)} dB)`);
		if (fotos && formato === 'webm') foto(`musica-${lugar}`, bucle[0], 1500);
	}
	debe(JSON.stringify(ritmo) === JSON.stringify(PIEZAS[lugar].ritmo), `la música de ${lugar} ha cambiado de compás: vuelve a generarla`);
	for (const choque of choques(PIEZAS[lugar])) debe(false, `la música de ${lugar} chirría: ${choque}`);
}

console.log('\n--- La música, por capas ---');
fila('', 'pico dB', 'LUFS', 'altavoz', 'costura', 'más-menos', 'suma');
for (const [lugar, { musica }] of LUGARES) {
	if (!musica?.entradas?.base) continue;
	const { ritmo, inicio, capas, pista } = musica;
	const trozo = { inicio, duracion: cuantoDura(ritmo) };
	for (const formato of ['webm', 'm4a']) {
		const leer = (archivos) => {
			const canales = descodificar(archivoDe(archivos[formato]));
			coserlo(canales, trozo);
			const junta = Math.max(...canales.map((c) => costura(c, trozo.inicio, trozo.duracion)));
			return { junta, bucle: porLosDos(canales).map((c) => recortar(c, trozo)) };
		};
		const entera = leer(pista).bucle;
		const suma = entera.map((c) => new Float64Array(c.length));
		for (const capa of CAPAS.filter((c) => capas[c])) {
			debe(musica.entradas[capa], `${lugar}: no dice qué se oye cuando entra la capa «${capa}»`);
			const { junta, bucle } = leer(capas[capa]);
			bucle.forEach((c, lado) => c.forEach((m, i) => (suma[lado][i] += m)));
			const quien = `${lugar} ${capa} (${formato})`;
			const pico = picoEnDb(bucle);
			const nivel = sonoridad(bucle);
			const pequeno = sonoridad(bucle.map((c) => filtrar(filtrar(c, 'agudos', 200), 'agudos', 200)));
			const partes = Array.from({ length: Math.floor(trozo.duracion / 3) }, (_, i) =>
				sonoridad(bucle.map((c) => recortar(c, { inicio: i * 3, duracion: 3 }))));
			const vaiven = Math.max(...partes) - Math.min(...partes);
			// Juntas tienen que sonar tan fuerte como la pieza entera: si no, al entrar la última se notaría un salto.
			const falta = sonoridad(suma) - sonoridad(entera);
			const ultima = capa === 'melodia';
			fila(quien, pico.toFixed(1), nivel.toFixed(1), pequeno.toFixed(1), junta.toFixed(2), `${vaiven.toFixed(1)} dB`, ultima ? `${falta.toFixed(1)} dB` : '');
			debe(pico <= TOPES.musica, `${quien}: el pico llega a ${pico.toFixed(1)} dBFS`);
			debe(junta < 3, `${quien}: el bucle chasquea (${junta.toFixed(1)})`);
			debe(!ultima || Math.abs(falta) < 1, `${lugar} (${formato}): las capas juntas suenan ${falta.toFixed(1)} dB más que la pieza`);
			if (capa !== 'base') continue;
			// La base suena sola casi todo el rato: tiene que valer por sí misma, también en un móvil.
			debe(nivel > -26, `${quien}: sola casi no se oye (${nivel.toFixed(1)} LUFS)`);
			debe(pequeno > -31, `${quien}: en un altavoz pequeño casi no se oye (${pequeno.toFixed(1)} LUFS)`);
			debe(vaiven < 10, `${quien}: sube y baja ${vaiven.toFixed(1)} dB`);
		}
	}
}

console.log('\n--- El remate ---');
fila('', 'dura s', 'pico dB', 'LUFS', 'empieza', 'acaba');
for (const formato of ['webm', 'm4a']) {
	const { remate } = MANIFIESTO.lugares.plano.musica.capas;
	const canales = descodificar(archivoDe(remate[formato]));
	const dura = canales[0].length / RITMO;
	const [pico, nivel, empieza] = [picoEnDb(canales), sonoridad(canales), Math.min(...canales.map(silencioInicial))];
	const acaba = picoEnDb(canales.map((c) => c.slice(-muestras(0.05)))) - pico;
	fila(`remate (${formato})`, dura.toFixed(2), pico.toFixed(1), nivel.toFixed(1), `${(empieza * 1000).toFixed(0)} ms`, `${acaba.toFixed(0)} dB`);
	debe(dura > 6 && dura < 8.2, `el remate (${formato}) dura ${dura.toFixed(1)} s, y son de 6 a 8`);
	debe(pico <= TOPES.musica, `el remate (${formato}): el pico llega a ${pico.toFixed(1)} dBFS`);
	debe(Math.abs(nivel + 20) < 1.5, `el remate (${formato}) suena a ${nivel.toFixed(1)} LUFS, y son -20`);
	debe(empieza < 0.06, `el remate (${formato}) tarda ${(empieza * 1000).toFixed(0)} ms: llegaría después del «clac»`);
	debe(acaba < -35, `el remate (${formato}) se corta al final`);
}
for (const choque of choques(REMATE)) debe(false, `el remate chirría: ${choque}`);

console.log('\n--- Lo que pesa cada archivo (el límite es el del Opus) ---');
// Los mismos topes que mira `cargo xtask presupuesto`: 340 KB lo de un lugar y la música, y 60 KB lo demás, cada archivo.
const comunes = [...MANIFIESTO.paquetes.map((p) => p.archivos), MANIFIESTO.dial.archivos];
const delLugar = (l) => [l.ambiente?.archivos, l.sueltos?.archivos, l.musica?.pista, ...Object.values(l.musica?.capas ?? {})].filter(Boolean);
for (const archivos of new Map([...(solo ? [] : comunes), ...LUGARES.flatMap(([, l]) => delLugar(l))].map((a) => [a.webm, a])).values()) {
	const pesa = peso(archivos.webm);
	const tope = /\/(p\d\d|banco|comun_musica)/.test(archivos.webm) ? 340 : 60;
	fila(archivos.webm.replace('/audio/', '').split('.')[0], `${(pesa / KB).toFixed(1)} KB`, `${(peso(archivos.m4a) / KB).toFixed(1)} KB`);
	debe(pesa <= tope * KB, `${archivos.webm} pesa ${(pesa / KB).toFixed(1)} KB, y son ${tope}`);
}

/** Lo que hay en la memoria a la vez, con las muestras por segundo con las que lo guarda el juego (`lugar.ts`). */
function enLaMemoria({ ambiente, sueltos, musica }) {
	const { remate, ...capas } = musica.capas ?? {};
	const porCapas = Object.values(capas);
	const deLaMusica = porCapas.length > 0 ? porCapas : [musica.pista];
	const [suyo, delAmbiente] = porCapas.length > 0 ? [RITMOS.capas, RITMOS.ambienteConCapas] : [RITMOS.pista, RITMO];
	return [[ambiente?.archivos, delAmbiente], [sueltos?.archivos, RITMOS.sueltos], [remate, RITMOS.pista], ...deLaMusica.map((a) => [a, suyo])].filter(([a]) => a);
}

console.log('\n--- Todo lo de cada lugar ---');
fila('', 'Opus', 'memoria');
for (const [lugar, l] of LUGARES) {
	// Lo que es de todos, como el remate, no cuenta para ninguno.
	const pesa = delLugar(l).filter((a) => lugar === 'plano' || !a.webm.includes('/comun_')).reduce((suma, a) => suma + peso(a.webm), 0) / KB;
	// Descodificados ocupan mucho más que en el disco: 4 bytes por muestra (5.14.3).
	const megas = Math.max(...['webm', 'm4a'].map((f) => enLaMemoria(l).reduce((suma, [a, ritmo]) => suma + ocupa(a[f], ritmo), 0))) / 1e6;
	fila(lugar, `${pesa.toFixed(0)} KB`, `${megas.toFixed(1)} MB`);
	debe(pesa <= 1229, `${lugar}: pesa ${pesa.toFixed(0)} KB, y son 1229`);
	debe(megas <= 40, `${lugar}: ocupa ${megas.toFixed(1)} MB de memoria, y son 40`);
}

const usados = new Set([...comunes, ...Object.values(MANIFIESTO.lugares).flatMap(delLugar)].flatMap(Object.values));
for (const archivo of readdirSync(PUBLICADOS)) {
	const suelto = statSync(join(PUBLICADOS, archivo)).isFile() && !usados.has(`/audio/${archivo}`);
	debe(!suelto, `${archivo} no lo usa nadie: bórralo`);
}

console.log(problemas.length ? `\nHay que arreglar:\n- ${problemas.join('\n- ')}` : '\nTodo en su sitio.');
process.exitCode = problemas.length ? 1 : 0;

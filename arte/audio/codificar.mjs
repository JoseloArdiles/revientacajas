// Del sonido calculado al archivo que se publica, con `ffmpeg`: Opus en WebM y AAC en `.m4a` (plan 5.13.8).
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RITMO } from './sintesis.mjs';

/** Dónde quedan los sonidos publicados. */
export const PUBLICADOS = fileURLToPath(new URL('../../app/static/audio/', import.meta.url));

export function ffmpeg(argumentos, entrada) {
	return execFileSync('ffmpeg', ['-hide_banner', '-loglevel', 'error', ...argumentos], {
		input: entrada,
		maxBuffer: 2 ** 30
	});
}

/** Los canales, una muestra de cada uno por turno, en los 32 bits que lee `ffmpeg`. */
export function enBruto(canales) {
	const datos = new Float32Array(canales[0].length * canales.length);
	canales.forEach((canal, c) => canal.forEach((m, i) => (datos[i * canales.length + c] = m)));
	return Buffer.from(datos.buffer);
}

const comoEntrada = (canales) => ['-f', 'f32le', '-ar', `${RITMO}`, '-ac', `${canales}`, '-i', 'pipe:0'];

/** Sin fecha ni versión del programa dentro: el mismo sonido da siempre el mismo archivo. */
const SIN_FIRMA = ['-map_metadata', '-1', '-fflags', '+bitexact', '-flags:a', '+bitexact', '-threads', '1'];

/**
 * Opus, en su modo de poco retardo, que solo usa el códec de música: el normal toma la lluvia por voz y le quita 2 dB
 * [medido]. Y en trozos de 60 ms: cada uno lleva su cabecera, y con los de 20 pesa la mitad más para lo mismo.
 */
const OPUS = ['-c:a', 'libopus', '-application', 'lowdelay', '-frame_duration', '60'];

/**
 * Escribe un sonido en los dos formatos, con la huella de su contenido en el nombre: si cambia, cambia el nombre, y
 * nadie se queda con el viejo. Los de antes se borran. Devuelve las direcciones y lo que pesan.
 */
export function publicar(nombre, canales, { opus, aac, corte }) {
	const bruto = enBruto(canales);
	const carpeta = mkdtempSync(join(tmpdir(), 'rv-audio-'));
	const direcciones = {};
	const pesos = {};
	try {
		for (const viejo of readdirSync(PUBLICADOS)) {
			if (viejo.startsWith(`${nombre}.`)) rmSync(join(PUBLICADOS, viejo));
		}
		for (const [formato, codigo] of [
			['webm', [...OPUS, '-b:a', opus, ...(corte ? ['-cutoff', `${corte}`] : [])]],
			['m4a', ['-c:a', 'aac', '-b:a', aac, '-movflags', '+faststart']]
		]) {
			const borrador = join(carpeta, `sonido.${formato}`);
			ffmpeg([...comoEntrada(canales.length), ...codigo, ...SIN_FIRMA, '-y', borrador], bruto);
			const datos = readFileSync(borrador);
			const huella = createHash('sha256').update(datos).digest('hex').slice(0, 8);
			const archivo = `${nombre}.${huella}.${formato}`;
			writeFileSync(join(PUBLICADOS, archivo), datos);
			direcciones[formato] = `/audio/${archivo}`;
			pesos[formato] = datos.length;
		}
	} finally {
		rmSync(carpeta, { recursive: true, force: true });
	}
	return { direcciones, pesos };
}

/**
 * Un sonido, tal como sale por los dos altavoces. Con un solo canal, el navegador lo manda entero a los dos: suena 3 dB
 * más fuerte que el mismo canal medido solo.
 */
export const porLosDos = (canales) => (canales.length === 1 ? [canales[0], canales[0]] : canales);

/** Los canales que tiene un archivo. */
export const cuantosCanales = (archivo) =>
	Number(execFileSync('ffprobe', ['-v', 'error', '-show_entries', 'stream=channels', '-of', 'csv=p=0', archivo]));

/** Lee un archivo publicado y devuelve sus canales. */
export function descodificar(archivo, canales = cuantosCanales(archivo)) {
	const bruto = ffmpeg(['-i', archivo, '-f', 'f32le', '-ar', `${RITMO}`, '-ac', `${canales}`, 'pipe:1']);
	const datos = new Float32Array(bruto.buffer.slice(bruto.byteOffset, bruto.byteOffset + bruto.length));
	return Array.from({ length: canales }, (_, c) =>
		Float64Array.from({ length: Math.floor(datos.length / canales) }, (_, i) => datos[i * canales + c])
	);
}

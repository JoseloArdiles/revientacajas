// Qué formato entiende este navegador (plan 5.13.8). `canPlayType` no sirve: hay navegadores que contestan
// «probably» y luego no pueden. Se prueba de verdad, con 20 ms de silencio.
import type { Archivos, Formato } from './tipos.ts';

/**
 * 20 ms de silencio en Opus y WebM, 517 bytes. Se hizo con:
 *
 *     ffmpeg -f lavfi -i anullsrc=r=48000:cl=mono -t 0.02 -c:a libopus -b:a 6k -map_metadata -1 \
 *       -fflags +bitexact -flags:a +bitexact -write_crc32 0 silencio.webm
 */
const SILENCIO =
	'GkXfo59ChoEBQveBAULygQRC84EIQoKEd2VibUKHgQRChYECGFOAZwEAAAAAAAHVEU2bdLpNu4tTq4QVSalmU6yBoU27i1Or' +
	'hBZUrmtTrIHGTbuMU6uEElTDZ1OsggE8TbuMU6uEHFO7a1OsggG/7AEAAAAAAABZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA' +
	'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVSalmoCrX' +
	'sYMPQkBNgIRMYXZmV0GETGF2ZkSJiEA8AAAAAAAAFlSua/GuAQAAAAAAAGjXgQFzxYgAAAAAAAAAAZyBACK1nIN1bmSIgQCG' +
	'hkFfT1BVU1aqg2MuoFa7hATEtACDgQIj44OEATEtAOGRn4EBtYhA53AAAAAAAGJkgRBV7oEAY6KTT3B1c0hlYWQBATgBgLsA' +
	'AAAAABJUw2fRc3POY8CLY8WIAAAAAAAAAAFnyJlFo4dFTkNPREVSRIeMTGF2YyBsaWJvcHVzZ8ihRaOIRFVSQVRJT05Eh5Mw' +
	'MDowMDowMC4wMjgwMDAwMDAAH0O2dajngQCji4EAAIAIC+Y7I6tgoJahioEAFQAICKyzDsabgQd1ooQAzf5gHFO7a5G7j7OB' +
	'ALeK94EB8YIBkvCBAw==';

function bytes(base64: string): ArrayBuffer {
	return Uint8Array.from(atob(base64), (letra) => letra.charCodeAt(0)).buffer;
}

/** Opus en WebM si el navegador lo descodifica y, si no, AAC. */
export async function elegirFormato(contexto: BaseAudioContext): Promise<Formato> {
	try {
		await contexto.decodeAudioData(bytes(SILENCIO));
		return 'webm';
	} catch {
		return 'm4a';
	}
}

/**
 * Las muestras por segundo con las que se queda en la memoria lo de un lugar. En la música casi nada pasa de 3 kHz, y los
 * sonidos sueltos se oyen lejos: con las 48 000 de siempre, todos pasarían de los 40 MB que pone el plan (5.14.3) [medido].
 * Tres capas ocupan el doble que una pista, y entonces también el ambiente va con menos.
 */
export const RITMOS = { pista: 32000, capas: 24000, sueltos: 24000, ambienteConCapas: 32000 };

/**
 * Descodifica un sonido. Entero ocupa 4 bytes por muestra, así que, si no tiene agudos, con menos muestras por segundo
 * (`ritmo`) ocupa menos y suena igual.
 */
async function descodificar(
	contexto: BaseAudioContext,
	datos: ArrayBuffer,
	ritmo = contexto.sampleRate
): Promise<AudioBuffer> {
	if (ritmo < contexto.sampleRate) {
		try {
			// Se descodifica al ritmo del contexto que lo pide. Y se queda con los datos: de ahí la copia.
			return await new OfflineAudioContext(1, 1, ritmo).decodeAudioData(datos.slice(0));
		} catch {
			// Este navegador no sabe a ese ritmo: al de siempre.
		}
	}
	return contexto.decodeAudioData(datos);
}

/**
 * Descarga y descodifica un sonido. Si no se puede (no existe, no hay red, no se entiende o ya no hace
 * falta), nada: el juego sigue sin él. Con `prioridad` baja, el navegador lo deja para después de lo demás.
 */
export async function cargar(
	contexto: BaseAudioContext,
	archivos: Archivos,
	formato: Formato,
	{
		senal,
		prioridad,
		ritmo
	}: { senal?: AbortSignal; prioridad?: RequestPriority; ritmo?: number } = {}
): Promise<AudioBuffer | undefined> {
	try {
		const respuesta = await fetch(archivos[formato], { signal: senal, priority: prioridad });
		if (!respuesta.ok) return undefined;
		const sonido = await descodificar(contexto, await respuesta.arrayBuffer(), ritmo);
		return senal?.aborted ? undefined : sonido;
	} catch {
		return undefined;
	}
}

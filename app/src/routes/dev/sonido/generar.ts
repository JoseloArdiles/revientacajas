// Los sonidos del banco de pruebas, generados aquí mismo con osciladores: todavía no hay grabaciones.
//
// Se escriben como archivos WAV en la memoria del navegador, para que el motor los descargue y los
// descodifique igual que los de verdad.
import type {
	Archivos,
	IdEfecto,
	Lugar,
	Manifiesto,
	Paquete,
	Trozo
} from '#lib/audio/tipos.ts';
import { SONIDOS } from '#lib/audio/sonidos.ts';

const FRECUENCIA = 48_000;
/** El silencio entre los efectos de un paquete (plan 5.13.8). */
const HUECO = 0.1;

/** Dibuja una nota en el contexto: una onda que empieza de golpe y se apaga. */
function nota(
	contexto: OfflineAudioContext,
	hercios: number,
	cuando: number,
	duracion: number,
	volumen = 0.4,
	onda: OscillatorType = 'triangle'
) {
	const oscilador = contexto.createOscillator();
	oscilador.type = onda;
	oscilador.frequency.value = hercios;
	const ganancia = contexto.createGain();
	ganancia.gain.setValueAtTime(0, cuando);
	ganancia.gain.linearRampToValueAtTime(volumen, cuando + 0.005);
	ganancia.gain.exponentialRampToValueAtTime(0.0001, cuando + duracion);
	oscilador.connect(ganancia).connect(contexto.destination);
	oscilador.start(cuando);
	oscilador.stop(cuando + duracion);
}

/** Calcula un sonido y lo guarda como un WAV de 16 bits, que entienden todos los navegadores. */
async function archivo(
	duracion: number,
	dibujar: (contexto: OfflineAudioContext) => void
): Promise<Archivos> {
	const contexto = new OfflineAudioContext(1, Math.ceil(duracion * FRECUENCIA), FRECUENCIA);
	dibujar(contexto);
	const muestras = (await contexto.startRendering()).getChannelData(0);
	const wav = new DataView(new ArrayBuffer(44 + muestras.length * 2));
	const texto = (donde: number, letras: string) =>
		[...letras].forEach((letra, i) => wav.setUint8(donde + i, letra.charCodeAt(0)));
	texto(0, 'RIFF');
	wav.setUint32(4, 36 + muestras.length * 2, true);
	texto(8, 'WAVEfmt ');
	wav.setUint32(16, 16, true); // lo que ocupa esta parte
	wav.setUint16(20, 1, true); // sin comprimir
	wav.setUint16(22, 1, true); // un canal
	wav.setUint32(24, FRECUENCIA, true);
	wav.setUint32(28, FRECUENCIA * 2, true); // bytes por segundo
	wav.setUint16(32, 2, true); // bytes por muestra
	wav.setUint16(34, 16, true); // bits por muestra
	texto(36, 'data');
	wav.setUint32(40, muestras.length * 2, true);
	muestras.forEach((m, i) => wav.setInt16(44 + i * 2, Math.max(-1, Math.min(1, m)) * 32767, true));
	const direccion = URL.createObjectURL(new Blob([wav], { type: 'audio/wav' }));
	return { webm: direccion, m4a: direccion };
}

/** Un efecto: su tono y lo que dura. Cada una de sus variaciones es un poco más aguda. */
type Receta = [hercios: number, duracion: number];

/** Una cosa por cada grabación que dice la tabla que tiene ese efecto. */
const porVariacion = <T>(id: IdEfecto, hacer: (cual: number) => T): T[] =>
	Array.from({ length: SONIDOS[id].variaciones }, (_, cual) => hacer(cual));

async function paquete(
	cuando: Paquete['cuando'],
	recetas: Partial<Record<IdEfecto, Receta>>
): Promise<Paquete> {
	const efectos: Partial<Record<IdEfecto, Trozo[]>> = {};
	const notas: { inicio: number; receta: Receta }[] = [];
	let inicio = 0;
	for (const [id, [hercios, duracion]] of Object.entries(recetas)) {
		efectos[id as IdEfecto] = porVariacion(id as IdEfecto, (cual) => {
			const trozo = { inicio, duracion };
			notas.push({ inicio, receta: [hercios * (1 + cual / 10), duracion] });
			inicio += duracion + HUECO;
			return trozo;
		});
	}
	const archivos = await archivo(inicio, (contexto) => {
		for (const { inicio, receta } of notas) nota(contexto, receta[0], inicio, receta[1]);
	});
	return { archivos, cuando, efectos };
}

/** Compases de 4 pulsos a 120 por minuto: 2 segundos cada uno. El bucle, 8. */
const RITMO = { ppm: 120, pulsos: 4, compases: 4 };

/** Notas seguidas, en un bucle entero. Las capas usan notas del mismo acorde. */
const melodia = (notas: number[], duracion: number, onda: OscillatorType) =>
	archivo(8, (contexto) => {
		const cada = 8 / notas.length;
		notas.forEach((hercios, i) => nota(contexto, hercios, i * cada, duracion, 0.25, onda));
	});

/** Un zumbido que va y viene, en vez de la lluvia. */
const zumbido = (hercios: number) =>
	archivo(4, (contexto) => {
		for (const [i, desvio] of [1, 1.5, 2.02].entries()) {
			nota(contexto, hercios * desvio, i * 1.2, 1.6, 0.2, 'sine');
		}
	});

async function puerto(): Promise<Lugar> {
	return {
		ambiente: {
			archivos: await zumbido(110),
			duracion: 4,
			subtitulo: 'olas; sirena de niebla a lo lejos'
		},
		musica: {
			ritmo: RITMO,
			capas: {
				base: await melodia([98, 98, 131, 147, 98, 98, 131, 147], 0.9, 'sine'),
				armonia: await melodia([392, 494, 523, 587], 1.8, 'triangle'),
				melodia: await melodia([784, 880, 988, 1175, 988, 880, 784, 587], 0.6, 'square'),
				remate: await archivo(3, (contexto) => {
					for (const hercios of [196, 392, 494, 587, 784]) nota(contexto, hercios, 0, 3, 0.18);
				})
			},
			pista: await melodia([98, 392, 131, 494, 98, 587, 131, 784], 0.9, 'sine'),
			subtitulo: 'música: bandoneón lento',
			entradas: {
				base: 'música: un bandoneón solo',
				armonia: 'entra el piano',
				melodia: 'entra la trompeta',
				remate: 'música: toda la orquesta'
			}
		}
	};
}

const NO_EXISTE: Archivos = {
	webm: '/audio/prueba/no-existe.webm',
	m4a: '/audio/prueba/no-existe.m4a'
};

export async function manifiesto(): Promise<Manifiesto> {
	return {
		paquetes: [
			{
				// El único grabado, en los dos formatos de verdad: dice si la sonda ha elegido bien.
				archivos: {
					webm: '/audio/prueba/tic_dial.1cfcd121.webm',
					m4a: '/audio/prueba/tic_dial.a71bf137.m4a'
				},
				cuando: 'inicio',
				// Hay una sola grabación, que hace de todas.
				efectos: {
					dial_trinquete: porVariacion('dial_trinquete', () => ({ inicio: 0, duracion: 0.045 }))
				}
			},
			await paquete('inicio', {
				ui_tecla: [900, 0.04],
				rueda_alineada: [220, 0.25],
				escribano_lee: [660, 0.2],
				escribano_rechaza: [1320, 0.6],
				alarma_suave: [1047, 0.5],
				alarma_general: [740, 1.5]
			}),
			await paquete('caja', { cerca_cae: [82, 0.3], luz_dentro: [523, 1.5] })
		],
		lugares: {
			puerto: await puerto(),
			estacion: {
				ambiente: { archivos: await zumbido(165), duracion: 4, subtitulo: 'lluvia en la marquesina' },
				musica: {
					ritmo: RITMO,
					pista: await melodia([262, 330, 392, 523], 1.8, 'sine'),
					subtitulo: 'música: piano solo'
				}
			},
			patio: {
				ambiente: { archivos: await zumbido(131), duracion: 4, subtitulo: 'un patio' },
				sueltos: {
					archivos: await archivo(0.5, (contexto) => nota(contexto, 880, 0, 0.5)),
					subtitulo: 'una gota de vez en cuando',
					sonidos: [{ id: 'gota', trozos: [{ inicio: 0, duracion: 0.5 }] }]
				}
			},
			perdido: {
				ambiente: { archivos: NO_EXISTE, duracion: 4, subtitulo: 'esto no debe salir' },
				musica: { ritmo: RITMO, pista: NO_EXISTE, subtitulo: 'esto tampoco' }
			}
		}
	};
}

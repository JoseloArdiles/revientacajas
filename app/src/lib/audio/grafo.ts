// El camino del sonido hasta los altavoces (plan 5.13.5): cada sonido entra por su bus, los cuatro buses van
// al general y de ahí al mono opcional, al limitador y a la salida.
//
// Funciona igual con un `OfflineAudioContext`, que calcula el sonido sin tocarlo: así las pruebas miden lo
// que sale.
import type { Volumenes } from './ajustes-sonido.ts';
import { decibelios, RAMPA_AL_LEER } from './mezcla.ts';
import type { Bus, Trozo } from './tipos.ts';

/** El limitador: lo que pase de aquí se aplasta 20 a 1, para que muchos efectos juntos no saturen. */
const UMBRAL = -3;
const RELACION = 20;
/**
 * El compresor de Web Audio sube después todo el sonido, y no se puede apagar: lo define la norma, según lo
 * que aplasta un sonido a tope. Aquí son 1,7 dB, y se quitan a la salida.
 */
const LO_QUE_SUBE = -0.6 * (UMBRAL - UMBRAL / RELACION);

/** Para apagar un sonido suelto sin que chasquee. */
const RAMPA_AL_PARAR = 0.05;

/**
 * Lleva un volumen hasta `valor` desde donde esté, a partir del instante `cuando`. Con `rampa` 0, de golpe.
 *
 * Siempre con `setTargetAtTime`, que arranca del valor que haya en ese momento. Una rampa recta necesita
 * que se le diga de dónde sale, y cancelarla a medias da un salto: se oye un chasquido. Esta nunca llega
 * del todo: al cabo de `rampa` ha hecho el 95 % del camino.
 */
export function llevar(
	contexto: BaseAudioContext,
	volumen: AudioParam,
	valor: number,
	cuando: number,
	rampa: number
): void {
	volumen.cancelScheduledValues(contexto.currentTime);
	if (rampa > 0) volumen.setTargetAtTime(valor, cuando, rampa / 3);
	else volumen.setValueAtTime(valor, cuando);
}

/** Un sonido con su volumen propio, aparte del de su bus. */
export interface Pista {
	volumen: AudioParam;
	/** La apaga y la suelta. */
	parar(rampa?: number): void;
}

export class Grafo {
	readonly contexto: BaseAudioContext;
	readonly buses: Record<Bus, GainNode>;
	private general: GainNode;
	private canales: GainNode;

	/** Empieza callado: el volumen llega con `mezclar`. */
	constructor(contexto: BaseAudioContext) {
		this.contexto = contexto;
		const nodo = (volumen: number, destino: AudioNode) => {
			const ganancia = contexto.createGain();
			ganancia.gain.value = volumen;
			ganancia.connect(destino);
			return ganancia;
		};
		const limitador = contexto.createDynamicsCompressor();
		limitador.threshold.value = UMBRAL;
		limitador.ratio.value = RELACION;
		limitador.knee.value = 0;
		limitador.connect(nodo(decibelios(-LO_QUE_SUBE), contexto.destination));

		this.canales = nodo(1, limitador);
		this.canales.channelCountMode = 'explicit';
		this.general = nodo(0, this.canales);
		this.buses = {
			musica: nodo(0, this.general),
			ambiente: nodo(0, this.general),
			efectos: nodo(0, this.general),
			interfaz: nodo(0, this.general)
		};

		// Por cada bus pasa siempre algo, aunque sea silencio. Si no, Chromium deja de calcularlo cuando se
		// acaba su último sonido, y un cambio de volumen se quedaba esperando al siguiente efecto.
		const muda = contexto.createConstantSource();
		muda.offset.value = 0;
		for (const bus of Object.values(this.buses)) muda.connect(bus);
		muda.start();
	}

	/** Pone los volúmenes que da `mezclar`, con una rampa. */
	mezclar({ general, ...buses }: Volumenes, rampa = RAMPA_AL_LEER): void {
		const ahora = this.contexto.currentTime;
		llevar(this.contexto, this.general.gain, general, ahora, rampa);
		for (const bus of Object.keys(this.buses) as Bus[]) {
			llevar(this.contexto, this.buses[bus].gain, buses[bus], ahora, rampa);
		}
	}

	/** Con un solo canal, el navegador mezcla la izquierda y la derecha y las manda a los dos lados. */
	mono(si: boolean): void {
		this.canales.channelCount = si ? 1 : 2;
	}

	/** Toca un trozo de un sonido, una vez. `tono` es la velocidad: con 1, tal como se grabó. */
	tocar(sonido: AudioBuffer, bus: Bus, trozo: Trozo, tono = 1): void {
		const fuente = this.fuente(sonido, this.buses[bus]);
		fuente.playbackRate.value = tono;
		fuente.start(0, trozo.inicio, trozo.duracion);
	}

	/** Toca un trozo una vez, con su volumen y desde un lado: de -1, la izquierda, a 1, la derecha. */
	desdeUnLado(
		sonido: AudioBuffer,
		bus: Bus,
		{ trozo, tono, volumen, lado }: { trozo: Trozo; tono: number; volumen: number; lado: number }
	): Pista {
		const { contexto } = this;
		const propio = contexto.createGain();
		propio.gain.value = volumen;
		if (contexto.createStereoPanner) {
			const reparto = contexto.createStereoPanner();
			reparto.pan.value = lado;
			propio.connect(reparto).connect(this.buses[bus]);
		} else propio.connect(this.buses[bus]);
		const fuente = this.fuente(sonido, propio);
		fuente.playbackRate.value = tono;
		fuente.start(0, trozo.inicio, trozo.duracion);
		return this.enPista(fuente, propio);
	}

	/**
	 * Hace sonar una pista desde el instante `cuando` (0 es ya): entera y una vez o, con `bucle`, repitiendo
	 * ese trozo hasta que se pare.
	 */
	pista(
		sonido: AudioBuffer,
		bus: Bus,
		{ bucle, volumen = 1, cuando = 0 }: { bucle?: Trozo; volumen?: number; cuando?: number } = {}
	): Pista {
		const { contexto } = this;
		const propio = contexto.createGain();
		propio.gain.value = volumen;
		propio.connect(this.buses[bus]);
		const fuente = this.fuente(sonido, propio);
		if (bucle) {
			fuente.loop = true;
			fuente.loopStart = bucle.inicio;
			fuente.loopEnd = bucle.inicio + bucle.duracion;
		}
		fuente.start(cuando, bucle?.inicio ?? 0);
		return this.enPista(fuente, propio);
	}

	private enPista(fuente: AudioBufferSourceNode, propio: GainNode): Pista {
		const { contexto } = this;
		return {
			volumen: propio.gain,
			parar(rampa = RAMPA_AL_PARAR) {
				llevar(contexto, propio.gain, 0, contexto.currentTime, rampa);
				// A la rampa le queda un 5 % de camino: con el doble de tiempo ya no se oye el corte.
				fuente.stop(contexto.currentTime + rampa * 2);
			}
		};
	}

	/** Una fuente que, al acabar, suelta el sonido: todo lo de un lugar ocupa más de 30 MB. */
	private fuente(sonido: AudioBuffer, destino: AudioNode): AudioBufferSourceNode {
		const fuente = this.contexto.createBufferSource();
		fuente.buffer = sonido;
		fuente.connect(destino);
		fuente.onended = () => {
			fuente.disconnect();
			fuente.buffer = null;
		};
		return fuente;
	}
}

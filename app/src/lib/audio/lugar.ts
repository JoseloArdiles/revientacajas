// Lo que suena de fondo en un lugar: su ambiente, lo que se oye en él de vez en cuando y su música por capas (plan
// 5.13.2, 5.13.4 y 5.13.5).
//
// Qué capas tocan lo decide `musica.ts`; aquí se descargan, arrancan a la vez y se les mueve el volumen.
// Al salir del lugar se apaga despacio y se suelta todo, mientras entra lo del siguiente.
import { coser } from './bucle.ts';
import { cargar, RITMOS } from './formato.ts';
import { type Grafo, llevar, type Pista } from './grafo.ts';
import {
	type Capa,
	type Destino,
	duracionDelBucle,
	type Ritmo,
	siguienteCompas
} from './musica.ts';
import { deVezEnCuando, type ToqueSuelto } from './sueltos.ts';
import type { Archivos, Bus, Formato, Lugar } from './tipos.ts';
import type { Azar } from './variaciones.ts';

/** Lo que tarda en aparecer el ambiente. */
const ENTRA_EL_AMBIENTE = 1;
/** La música empieza bajita y llega a su sitio en un par de compases. */
const ENTRA_LA_MUSICA = 4;
/** Lo que se oye de vez en cuando se dice al llegar, pero después de que se hayan leído el ambiente y la música. */
const TRAS_LO_PRIMERO = 3;
/** Lo que tarda en apagarse todo al salir: lo del siguiente lugar ya está entrando. */
const SALIDA = 1.5;
/** Las capas se programan un poco más tarde, para que arranquen todas en el mismo instante. */
const ANTES_DE_ARRANCAR = 0.1;
const CON_BUCLE = ['base', 'armonia', 'melodia'] as const;

/** Lo que se descarga por separado. */
type Parte = 'ambiente' | 'musica' | 'remate' | 'sueltos';

/** Una capa que empieza a oírse, y en qué instante. */
export interface Entrada {
	capa: Capa;
	cuando: number;
}

/** Las capas de una música. Las que se repiten suenan siempre, aunque sea calladas: así van juntas. */
export class Musica {
	private grafo: Grafo;
	private ritmo: Ritmo;
	private inicio: number;
	private pistas = new Map<Capa, Pista>();
	/** El volumen al que va cada capa, y desde cuándo. */
	private puestos = new Map<Capa, { volumen: number; desde: number }>();
	/** El de la apertura. Puede llegar después: se descarga con la primera caja. */
	remate?: AudioBuffer;

	/**
	 * `transmitida` es la base cuando no está descodificada entera, e `inicio`, dónde empieza el bucle en los
	 * sonidos.
	 */
	constructor(
		grafo: Grafo,
		ritmo: Ritmo,
		sonidos: Partial<Record<Capa, AudioBuffer>>,
		transmitida?: Pista,
		inicio = 0
	) {
		this.grafo = grafo;
		this.ritmo = ritmo;
		this.remate = sonidos.remate;
		this.inicio = grafo.contexto.currentTime + ANTES_DE_ARRANCAR;
		const bucle = { inicio, duracion: duracionDelBucle(ritmo) };
		for (const capa of CON_BUCLE) {
			const sonido = sonidos[capa];
			if (!sonido) continue;
			const opciones = { bucle, volumen: 0, cuando: this.inicio };
			this.pistas.set(capa, grafo.pista(sonido, 'musica', opciones));
		}
		if (transmitida) this.pistas.set('base', transmitida);
	}

	/** Si esa capa suena o va a sonar. */
	suena(capa: Capa): boolean {
		return (this.puestos.get(capa)?.volumen ?? 0) > 0;
	}

	/** Lleva cada capa a su sitio, en `minimo` segundos por lo menos. Devuelve las que estaban calladas y entran. */
	poner(destinos: Record<Capa, Destino>, minimo = 0): Entrada[] {
		const { contexto } = this.grafo;
		const ahora = contexto.currentTime;
		const compas = siguienteCompas(ahora, this.inicio, this.ritmo);
		const entradas: Entrada[] = [];
		for (const [capa, pista] of this.pistas) {
			const { volumen, cuando, rampa } = destinos[capa];
			const antes = this.puestos.get(capa) ?? { volumen: 0, desde: 0 };
			// Lo que va con el «clac» no se programa: lo hace sonar `rematar`.
			if (volumen === antes.volumen || cuando === 'clac') continue;
			// Si la capa estaba esperando a su compás, este cambio también espera: así no entra antes.
			const desde = Math.max(cuando === 'compas' ? compas : ahora, antes.desde);
			llevar(contexto, pista.volumen, volumen, desde, Math.max(rampa, minimo));
			this.puestos.set(capa, { volumen, desde });
			if (antes.volumen === 0) entradas.push({ capa, cuando: desde });
		}
		return entradas;
	}

	/** El remate de la apertura, desde el principio y una vez. `false` si este lugar no tiene. */
	rematar(): boolean {
		if (!this.remate) return false;
		this.pistas.set('remate', this.grafo.pista(this.remate, 'musica'));
		this.puestos.set('remate', { volumen: 1, desde: this.grafo.contexto.currentTime });
		return true;
	}

	parar(rampa: number): void {
		for (const pista of this.pistas.values()) pista.parar(rampa);
		this.pistas.clear();
		this.remate = undefined;
	}
}

/**
 * Una pista que se descodifica según suena, para equipos con poca memoria. El bucle es el del archivo, así
 * que puede notarse el salto. Si no se puede, nada.
 */
async function transmitir(
	grafo: Grafo,
	direccion: string,
	senal: AbortSignal
): Promise<Pista | undefined> {
	const contexto = grafo.contexto as AudioContext;
	const audio = new Audio();
	const soltar = () => {
		audio.pause();
		audio.removeAttribute('src');
		audio.load();
	};
	const lista = await new Promise<boolean>((resolver) => {
		audio.oncanplay = () => resolver(true);
		audio.onerror = () => resolver(false);
		senal.addEventListener('abort', () => resolver(false));
		audio.loop = true;
		audio.src = direccion;
	});
	if (!lista || senal.aborted) {
		soltar();
		return undefined;
	}
	const propio = contexto.createGain();
	propio.gain.value = 0;
	propio.connect(grafo.buses.musica);
	contexto.createMediaElementSource(audio).connect(propio);
	// Al suspender el contexto, este elemento seguiría adelante sin que se oyera.
	const seguir = () => {
		if (contexto.state === 'running') audio.play().catch(() => {});
		else audio.pause();
	};
	contexto.addEventListener('statechange', seguir);
	seguir();
	return {
		volumen: propio.gain,
		parar(rampa = SALIDA) {
			llevar(contexto, propio.gain, 0, contexto.currentTime, rampa);
			contexto.removeEventListener('statechange', seguir);
			setTimeout(soltar, rampa * 2000);
		}
	};
}

export interface OpcionesDelLugar {
	formato: Formato;
	/** Por capas o con una sola pista. */
	capas: boolean;
	/** La pista única se transmite en vez de descodificarla entera. */
	simple: boolean;
	/** Si lo de ese bus se oiría ahora: ni silenciado ni con el regulador a cero. */
	seOye: (bus: Bus) => boolean;
	/** Si hay una caja delante: solo entonces hace falta el remate. */
	enUnaCaja: () => boolean;
	/** El Modo calma: el ambiente se queda en su bucle, sin nada que aparezca de repente. */
	calma: () => boolean;
	azar?: Azar;
	/** Dónde tiene que estar cada capa ahora mismo. */
	destinos: () => Record<Capa, Destino>;
	/** Escribe en la banda de subtítulos. */
	escribir: (texto: string | undefined) => void;
}

/** Un lugar que está sonando, desde que se entra hasta que se sale. */
export class LugarSonando {
	private grafo: Grafo;
	private lugar: Lugar;
	private opciones: OpcionesDelLugar;
	private salida = new AbortController();
	private ambiente?: Pista;
	private dejarSueltos?: () => void;
	private avisoDeSueltos?: ReturnType<typeof setTimeout>;
	/** El último sonido suelto: al salir puede estar a medias. */
	private suelto?: Pista;
	private musica?: Musica;
	private presentada = false;
	/** Lo que ya se ha pedido, y la cola en la que se descarga. */
	private pedido = new Set<Parte>();
	private cola = Promise.resolve();
	/** Los subtítulos de las capas que entran en el siguiente compás. */
	private avisos = new Map<Capa, ReturnType<typeof setTimeout>>();

	/** Cada cosa suena en cuanto está lista; mientras, silencio. */
	constructor(grafo: Grafo, lugar: Lugar, opciones: OpcionesDelLugar) {
		this.grafo = grafo;
		this.lugar = lugar;
		this.opciones = opciones;
		this.pedir();
	}

	/**
	 * Descarga lo que falta, de una en una: primero el ambiente, que pesa menos, luego la música y al final los sonidos
	 * sueltos, que tardan en salir. Lo que no se va a oír no se descarga; por eso hay que volver a llamarla cuando cambia
	 * un volumen o se llega a una caja.
	 */
	pedir(): void {
		const { seOye } = this.opciones;
		const pedir = (que: Parte, hace: boolean, empezar: () => Promise<void>) => {
			if (this.pedido.has(que) || !hace) return;
			this.pedido.add(que);
			this.cola = this.cola.then(empezar);
		};
		pedir('ambiente', seOye('ambiente'), () => this.empezarAmbiente());
		pedir('musica', seOye('musica'), () => this.empezarMusica());
		pedir('remate', seOye('musica') && this.opciones.enUnaCaja(), () => this.traerElRemate());
		pedir('sueltos', this.caben(), () => this.empezarSueltos());
	}

	/** Si ahora puede sonar algo suelto. */
	private caben(): boolean {
		return this.opciones.seOye('ambiente') && !this.opciones.calma();
	}

	private async empezarAmbiente() {
		const { ambiente } = this.lugar;
		const ritmo = this.opciones.capas ? RITMOS.ambienteConCapas : undefined;
		const sonido = await this.cargar(ambiente?.archivos, ritmo);
		if (!ambiente || !sonido) return;
		const bucle = { inicio: ambiente.inicio ?? 0, duracion: ambiente.duracion };
		coser(sonido, bucle);
		this.ambiente = this.grafo.pista(sonido, 'ambiente', { bucle, volumen: 0 });
		const { contexto } = this.grafo;
		llevar(contexto, this.ambiente.volumen, 1, contexto.currentTime, ENTRA_EL_AMBIENTE);
		this.opciones.escribir(ambiente.subtitulo);
	}

	private async empezarSueltos() {
		const { sueltos } = this.lugar;
		const sonido = await this.cargar(sueltos?.archivos, RITMOS.sueltos);
		if (!sueltos || !sonido) return;
		const decirlo = () => {
			if (this.caben()) this.opciones.escribir(sueltos.subtitulo);
		};
		this.avisoDeSueltos = setTimeout(decirlo, TRAS_LO_PRIMERO * 1000);
		const tocar = (toque: ToqueSuelto) => {
			// Con el contexto parado se quedaría en la cola.
			if (!this.caben() || this.grafo.contexto.state !== 'running') return;
			this.suelto = this.grafo.desdeUnLado(sonido, 'ambiente', toque);
		};
		this.dejarSueltos = deVezEnCuando(sueltos.sonidos, tocar, this.opciones.azar);
	}

	private async empezarMusica() {
		const { musica } = this.lugar;
		const { signal } = this.salida;
		if (!musica || signal.aborted) return;
		const { capas, simple, formato } = this.opciones;
		const ritmoDeMemoria = capas ? RITMOS.capas : RITMOS.pista;
		const unica = musica.pista ?? musica.capas?.base;
		const transmitida = !capas && simple && unica;
		const [base, armonia, melodia, pista] = await Promise.all([
			this.cargar(capas ? musica.capas?.base : transmitida ? undefined : unica, ritmoDeMemoria),
			this.cargar(capas ? musica.capas?.armonia : undefined, ritmoDeMemoria),
			this.cargar(capas ? musica.capas?.melodia : undefined, ritmoDeMemoria),
			transmitida ? transmitir(this.grafo, transmitida[formato], signal) : undefined
		]);
		if (signal.aborted) {
			pista?.parar(0);
			return;
		}
		const { ritmo, inicio = 0 } = musica;
		for (const sonido of [base, armonia, melodia]) {
			if (sonido) coser(sonido, { inicio, duracion: duracionDelBucle(ritmo) });
		}
		this.musica = new Musica(this.grafo, ritmo, { base, armonia, melodia }, pista, inicio);
		this.poner();
	}

	private async traerElRemate() {
		const sonido = await this.cargar(this.lugar.musica?.capas?.remate, RITMOS.pista);
		if (this.musica) this.musica.remate = sonido;
	}

	private async cargar(archivos?: Archivos, ritmo?: number): Promise<AudioBuffer | undefined> {
		if (!archivos) return undefined;
		const { formato } = this.opciones;
		const { signal: senal } = this.salida;
		return cargar(this.grafo.contexto, archivos, formato, { senal, prioridad: 'low', ritmo });
	}

	/** Lleva las capas adonde tocan ahora y escribe las que entran. */
	poner(): void {
		this.pedir();
		if (!this.musica) return;
		const entradas = this.musica.poner(this.opciones.destinos(), this.presentada ? 0 : ENTRA_LA_MUSICA);
		if (entradas.length === 0) return;
		const { subtitulo, entradas: textos } = this.lugar.musica!;
		// La primera vez se presenta la música entera, no capa por capa.
		if (!this.presentada) {
			this.presentada = true;
			// Con las capas, lo primero que se oye no es la pieza entera: quien falta se dice cuando entra.
			const entera = !this.opciones.capas || entradas.some((e) => e.capa === 'melodia');
			this.opciones.escribir(entera ? subtitulo : (textos?.base ?? subtitulo));
			return;
		}
		const ahora = this.grafo.contexto.currentTime;
		for (const { capa, cuando } of entradas) {
			clearTimeout(this.avisos.get(capa));
			const aviso = () => {
				if (this.musica?.suena(capa)) this.opciones.escribir(textos?.[capa]);
			};
			this.avisos.set(capa, setTimeout(aviso, (cuando - ahora) * 1000));
		}
	}

	/** El «clac» de la cerca: suena el remate. */
	rematar(): void {
		if (this.musica?.rematar()) this.opciones.escribir(this.lugar.musica?.entradas?.remate);
	}

	/** Se apaga todo y se suelta: lo que se estaba descargando, también. */
	salir(): void {
		this.salida.abort();
		for (const aviso of this.avisos.values()) clearTimeout(aviso);
		clearTimeout(this.avisoDeSueltos);
		this.dejarSueltos?.();
		this.suelto?.parar(SALIDA);
		this.ambiente?.parar(SALIDA);
		this.musica?.parar(SALIDA);
		this.ambiente = this.suelto = this.musica = undefined;
	}
}

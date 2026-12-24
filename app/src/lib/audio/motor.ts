// El motor de sonido del juego (plan 5.13): junta las decisiones de esta carpeta con Web Audio.
//
// Se carga aparte, con `import()`: no hace falta para pintar la primera pantalla. No abre el `AudioContext`
// hasta el primer gesto, que es cuando lo permiten los navegadores.
//
// Que falte un archivo, que no haya altavoces o que el navegador no deje es normal: ese sonido no suena, no
// sale ningún error y los subtítulos de los efectos se escriben igual (5.13.7).
import type { AjustesDeSonido } from './ajustes-sonido.ts';
import { coser } from './bucle.ts';
import { cargar, elegirFormato } from './formato.ts';
import { Grafo } from './grafo.ts';
import { LugarSonando } from './lugar.ts';
import { enPausa, type Escucha, mezclar, RAMPA_AL_LEER } from './mezcla.ts';
import {
	type Capa,
	capasDe,
	type Destino,
	DURA_EL_FALLO,
	type MomentoDelJuego,
	pocaMemoria,
	porCapas
} from './musica.ts';
import { escribir, escribirEfecto, type Linea, proximaQueSeQuita, vigentes } from './subtitulos.ts';
import type {
	Formato,
	IdEfecto,
	Lugar,
	Manifiesto,
	Paquete,
	TablaDeSonidos,
	Trozo
} from './tipos.ts';
import { type Azar, Variador } from './variaciones.ts';

export interface OpcionesDelMotor {
	tabla: TablaDeSonidos;
	manifiesto: Manifiesto;
	ajustes: AjustesDeSonido;
	/** Recibe la banda de subtítulos cada vez que cambia. */
	alEscribir?: (lineas: readonly Linea[]) => void;
	azar?: Azar;
	/** Los GB de memoria del equipo. Si falta, los que diga el navegador. */
	memoria?: number;
}

type Temporizador = ReturnType<typeof setTimeout>;

const callar = () => {};

function memoriaDelEquipo(): number | undefined {
	return (globalThis.navigator as { deviceMemory?: number } | undefined)?.deviceMemory;
}

export class MotorDeSonido {
	private tabla: TablaDeSonidos;
	private manifiesto: Manifiesto;
	private ajustes: AjustesDeSonido;
	private alEscribir: (lineas: readonly Linea[]) => void;
	private variador: Variador;
	private memoria: number | undefined;

	/** Existe desde el primer gesto. */
	private grafo?: Grafo;
	private contexto?: AudioContext;
	private formato?: Formato;
	private alSuspender?: Temporizador;
	private escucha: Escucha = { silenciado: false, delante: true, leyendo: false };

	/** Los paquetes pedidos, con su sonido cuando ya ha llegado. */
	private paquetes = new Map<Paquete, AudioBuffer | undefined>();

	private nombreDelLugar: string | null = null;
	private aqui?: LugarSonando;
	private ahora: MomentoDelJuego = { tipo: 'plano' };
	private ultimoFallo?: { cuando: number; alineadas: number };
	private trasElFallo?: Temporizador;

	private lineas: Linea[] = [];
	private alQuitar?: Temporizador;

	constructor(opciones: OpcionesDelMotor) {
		this.tabla = opciones.tabla;
		this.manifiesto = opciones.manifiesto;
		this.ajustes = opciones.ajustes;
		this.alEscribir = opciones.alEscribir ?? callar;
		this.variador = new Variador(opciones.tabla, opciones.azar);
		this.memoria = opciones.memoria ?? memoriaDelEquipo();
	}

	// --- Arrancar y parar ---------------------------------------------------------------------------

	/**
	 * Abre el sonido. Hay que llamarla desde un gesto (un clic, una tecla): antes, el navegador no deja.
	 * Se puede llamar en todos: si el sistema lo ha parado, como hace iOS con una llamada, lo despierta.
	 */
	arrancar(): void {
		if (this.contexto) {
			if (this.contexto.state !== 'running') this.mezclar();
			return;
		}
		if (globalThis.navigator?.userActivation?.hasBeenActive === false) return;
		try {
			this.contexto = new AudioContext();
			this.grafo = new Grafo(this.contexto);
		} catch {
			return; // el navegador no tiene Web Audio o no puede abrir otro contexto: en silencio
		}
		this.grafo.mono(this.ajustes.mono);
		this.mezclar(0); // todavía no suena nada: sin rampa, el primer efecto sale entero
		void this.preparar(this.contexto);
	}

	private async preparar(contexto: AudioContext) {
		this.formato = await elegirFormato(contexto);
		if (!this.grafo) return; // se ha cerrado mientras tanto
		this.cargarPaquetes('inicio');
		if (this.ahora.tipo !== 'plano') this.cargarPaquetes('caja');
		this.entrar();
	}

	/**
	 * Arranca con el primer gesto y sigue a la ventana: si se cambia a otra o a otra pestaña, y al volver.
	 * Devuelve la función que lo deja.
	 */
	escuchar(ventana: Window = window): () => void {
		const fin = new AbortController();
		const opciones = { signal: fin.signal, capture: true, passive: true };
		for (const gesto of ['pointerdown', 'pointerup', 'keydown']) {
			ventana.addEventListener(gesto, () => this.arrancar(), opciones);
		}
		const mirar = (e: Event) => {
			const aLaVista = ventana.document.visibilityState === 'visible' && e.type !== 'blur';
			this.escucha.delante = aLaVista;
			this.mezclar();
		};
		ventana.document.addEventListener('visibilitychange', mirar, { signal: fin.signal });
		ventana.addEventListener('blur', mirar, { signal: fin.signal });
		ventana.addEventListener('focus', mirar, { signal: fin.signal });
		return () => fin.abort();
	}

	/** Lo suelta todo. Después ya no vuelve a sonar nada. */
	cerrar(): void {
		this.aqui?.salir();
		for (const t of [this.alSuspender, this.trasElFallo]) clearTimeout(t);
		this.poner([]);
		this.paquetes.clear();
		this.contexto?.close().catch(callar);
		this.aqui = this.grafo = undefined;
	}

	// --- El volumen ---------------------------------------------------------------------------------

	/** Los ajustes de Sonido han cambiado. */
	ajustar(ajustes: AjustesDeSonido): void {
		const antes = this.ajustes;
		this.ajustes = ajustes;
		this.grafo?.mono(ajustes.mono);
		this.mezclar();
		// Pasar de las capas a una sola pista, o al revés, son otros archivos. Si el lugar no tiene capas, sigue igual.
		if (antes.musicaCapas !== ajustes.musicaCapas && this.hayCapas()) this.entrar();
		else this.aqui?.poner();
		if (!ajustes.subtitulos) this.poner([]);
	}

	/** La tecla `M`. No se recuerda: la próxima vez, el juego empieza con sonido. */
	silenciar(si: boolean): void {
		this.escucha.silenciado = si;
		this.mezclar();
	}

	/** Se abre o se cierra un plan, una ficha, una lámina o una explicación: la música se aparta. */
	leyendo(si: boolean): void {
		this.escucha.leyendo = si;
		this.mezclar();
	}

	private mezclar(rampa?: number) {
		const { contexto } = this;
		if (!contexto || !this.grafo) return;
		this.grafo.mezclar(mezclar(this.ajustes, this.escucha), rampa);
		this.aqui?.pedir();
		clearTimeout(this.alSuspender);
		if (enPausa(this.ajustes, this.escucha)) {
			// Primero se apaga y luego se suspende, para que no chasquee.
			const suspender = () => contexto.suspend().catch(callar);
			this.alSuspender = setTimeout(suspender, RAMPA_AL_LEER * 2000);
		} else if (contexto.state !== 'running') {
			// Sin altavoces hay navegadores que no contestan nunca: no se espera.
			contexto.resume().catch(callar);
		}
	}

	// --- Los efectos --------------------------------------------------------------------------------

	/** Toca un efecto. `cual` es la variación que toca cuando no la decide el azar. */
	tocar(id: IdEfecto, cual?: number): void {
		this.subtitularEfecto(id);
		const { variacion, tono } = this.variador.siguiente(id, cual);
		// Con el contexto parado se quedarían en cola y sonarían todos juntos al volver.
		if (this.contexto?.state !== 'running') return;
		const efecto = this.buscar(id, variacion);
		if (efecto) this.grafo?.tocar(efecto.sonido, this.tabla[id].bus, efecto.trozo, tono);
		if (id === 'cerca_cae' && this.ahora.tipo === 'apertura') this.aqui?.rematar();
	}

	/** Repite un efecto hasta que se llame a la función que devuelve. */
	bucle(id: IdEfecto): () => void {
		this.subtitularEfecto(id);
		const efecto = this.buscar(id, 0);
		const pista =
			efecto &&
			this.grafo?.pista(efecto.sonido, this.tabla[id].bus, { bucle: efecto.trozo });
		return () => pista?.parar();
	}

	private buscar(id: IdEfecto, variacion: number): { sonido: AudioBuffer; trozo: Trozo } | undefined {
		for (const [{ efectos }, sonido] of this.paquetes) {
			const trozo = efectos[id]?.[variacion];
			if (sonido && trozo) return { sonido, trozo };
		}
		return undefined;
	}

	private cargarPaquetes(cuando: Paquete['cuando']) {
		const { contexto, formato, paquetes } = this;
		if (!contexto || !formato) return;
		for (const paquete of this.manifiesto.paquetes) {
			if (paquete.cuando !== cuando || paquetes.has(paquete)) continue;
			paquetes.set(paquete, undefined);
			void cargar(contexto, paquete.archivos, formato).then((sonido) => {
				if (sonido) this.coserBucles(paquete, sonido);
				paquetes.set(paquete, sonido);
			});
		}
	}

	private coserBucles({ efectos }: Paquete, sonido: AudioBuffer) {
		for (const id of Object.keys(efectos) as IdEfecto[]) {
			if (this.tabla[id].bucle) for (const trozo of efectos[id] ?? []) coser(sonido, trozo);
		}
	}

	// --- La música y el ambiente --------------------------------------------------------------------

	/** Entra en un lugar de la ciudad; con `null`, en ninguno. Lo del anterior se apaga y se suelta. */
	lugar(nombre: string | null): void {
		if (nombre === this.nombreDelLugar) return;
		this.nombreDelLugar = nombre;
		this.entrar();
	}

	private get dondeEstoy(): Lugar | undefined {
		return this.nombreDelLugar ? this.manifiesto.lugares[this.nombreDelLugar] : undefined;
	}

	private hayCapas(): boolean {
		const { armonia, melodia } = this.dondeEstoy?.musica?.capas ?? {};
		return !!(armonia ?? melodia);
	}

	private entrar() {
		this.aqui?.salir();
		this.aqui = undefined;
		const lugar = this.dondeEstoy;
		if (!lugar || !this.grafo || !this.formato) return;
		const capas = porCapas(this.ajustes, this.hayCapas(), this.memoria);
		this.aqui = new LugarSonando(this.grafo, lugar, {
			formato: this.formato,
			capas,
			simple: pocaMemoria(this.memoria),
			seOye: (bus) => {
				const volumenes = mezclar(this.ajustes, this.escucha);
				return volumenes.general * volumenes[bus] > 0;
			},
			destinos: () => this.destinos(capas),
			escribir: (texto) => this.subtitular(texto)
		});
	}

	/** Por dónde va el juego. */
	momento(momento: MomentoDelJuego): void {
		this.ahora = momento;
		if (momento.tipo !== 'plano') this.cargarPaquetes('caja');
		this.aqui?.poner();
	}

	/** Una respuesta incorrecta: la melodía baja y vuelve sola a los 4 segundos. */
	fallo(): void {
		if (this.ahora.tipo !== 'caja') return;
		this.ultimoFallo = { cuando: performance.now(), alineadas: this.ahora.alineadas };
		clearTimeout(this.trasElFallo);
		this.trasElFallo = setTimeout(() => {
			this.ultimoFallo = undefined;
			this.aqui?.poner();
		}, DURA_EL_FALLO * 1000);
		this.aqui?.poner();
	}

	private destinos(capas: boolean): Record<Capa, Destino> {
		const { ahora, ultimoFallo } = this;
		const opciones = { capas, calma: this.ajustes.calma };
		if (ahora.tipo !== 'caja' || !ultimoFallo) return capasDe(ahora, opciones);
		const { cuando, alineadas } = ultimoFallo;
		const fallo = { hace: (performance.now() - cuando) / 1000, alineadas };
		return capasDe({ ...ahora, fallo }, opciones);
	}

	// --- Los subtítulos -----------------------------------------------------------------------------

	private subtitularEfecto(id: IdEfecto) {
		if (!this.ajustes.subtitulos) return;
		this.poner(escribirEfecto(this.lineas, id, this.tabla, performance.now()));
	}

	private subtitular(texto: string | undefined) {
		if (!texto || !this.ajustes.subtitulos) return;
		this.poner(escribir(this.lineas, texto, performance.now()));
	}

	/** Cambia la banda y prepara cuándo se quita la siguiente línea. */
	private poner(lineas: Linea[]) {
		clearTimeout(this.alQuitar);
		const ahora = performance.now();
		const proxima = proximaQueSeQuita(lineas);
		if (proxima !== undefined) {
			const quitar = () => this.poner(vigentes(this.lineas, performance.now()));
			this.alQuitar = setTimeout(quitar, proxima - ahora);
		}
		if (lineas.length === 0 && this.lineas.length === 0) return;
		this.lineas = lineas;
		this.alEscribir(lineas);
	}
}

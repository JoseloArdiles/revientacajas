// El sonido del juego, en un solo sitio (plan 5.13). El marco lo pone en marcha una vez (`sonido.iniciar()`), y desde
// cualquier pantalla:
//
//   sonido.tocar('monedas');
//   const deLaCaja = sonido.deUnaCaja(); // para el director; al irse, `deLaCaja.soltar()`
//
// El motor pesa y no hace falta para jugar: se descarga con el primer clic o la primera tecla, que es también cuando
// los navegadores dejan que suene algo. Hasta entonces, y si no se puede, todo esto no hace nada: el juego va igual.
import { untrack } from 'svelte';
import { page } from '$app/state';
import type { MotorDeSonido } from '#lib/audio/motor.ts';
import type { MomentoDelJuego } from '#lib/audio/musica.ts';
import type { Linea } from '#lib/audio/subtitulos.ts';
import type { IdEfecto } from '#lib/audio/tipos.ts';
import { atajoDe } from '#lib/cerradura/teclas.ts';
import type { Sonido } from '#lib/director/director.ts';
import { ajustes } from './ajustes.svelte.ts';
import {
	elegidas,
	esUnViaje,
	hayAlgoQueLeer,
	lugarDe,
	queSuena,
	seLee,
	seMueveElDial
} from './sonido-interfaz.ts';

/** El banco de pruebas trae su propio motor y sus sonidos: dos a la vez se estorbarían. */
const BANCO = '/dev/sonido';
/** Al arrastrar un regulador, como mucho una muesca cada tantos milisegundos. */
const ENTRE_MUESCAS = 45;

/** El sonido de una pantalla con caja, tal como lo quiere el director. */
export interface SonidoDeCaja extends Sonido {
	/** La pantalla se va: la música vuelve a ser la de fuera. */
	soltar(): void;
}

class SonidoDelJuego {
	/** La banda de subtítulos: lo que está sonando. */
	lineas = $state.raw<readonly Linea[]>([]);
	/** La tecla `M` y el botón del altavoz. No se guarda: al volver a abrir el juego, suena. */
	silenciado = $state(false);

	#motor = $state.raw<MotorDeSonido>();
	#cargando?: Promise<void>;
	/** Cierra lo que abre `iniciar`. */
	#fin?: AbortController;

	#momento: MomentoDelJuego = { tipo: 'plano' };
	/** La pantalla con caja que manda ahora. Al pasar de una a otra, la vieja puede soltarse después de entrar la nueva. */
	#caja?: SonidoDeCaja;
	/** La caja tiene una explicación delante. */
	#leyendoEnLaCaja = $state(false);
	#leyendoDelante = $state(false);

	#ruta: string | null = null;
	#lugar: string | null = null;
	/** Dónde pasa la escena que se está viendo, si suena distinto que la parada. */
	#sala?: string;
	#tema?: string;

	/** Cuándo ha sonado lo último, y la última muesca de un regulador. */
	#ultimo = -1;
	#ultimaMuesca = 0;
	/** Lo elegido antes del gesto que se está atendiendo. */
	#antes?: ReturnType<typeof elegidas>;

	// --- Para las pantallas ---------------------------------------------------------------------------

	tocar(id: IdEfecto, cual?: number): void {
		this.#ultimo = performance.now();
		this.#motor?.tocar(id, cual);
	}

	/** Unos tics del dial con el sonido de ese cosmético, para probarlo. Lo llama `escucharDial`, de `dial-sonidos.ts`. */
	async escucharDial(id: string): Promise<void> {
		this.#ultimo = performance.now();
		await this.#cargar();
		await this.#motor?.escucharDial(id);
	}

	/** Repite un efecto hasta que se llame a la función que devuelve. */
	bucle(id: IdEfecto): () => void {
		return this.#motor?.bucle(id) ?? (() => {});
	}

	/** Una escena que pasa en otro sitio, con su música. Al llamar a la función que devuelve se vuelve a la parada. */
	enLaSala(nombre: string): () => void {
		this.#sala = nombre;
		untrack(() => this.#motor?.lugar(nombre));
		return () => {
			if (this.#sala !== nombre) return;
			this.#sala = undefined;
			untrack(() => this.#motor?.lugar(this.#lugar));
		};
	}

	alternarSilencio(): void {
		this.silenciado = !this.silenciado;
	}

	/** Para el director de una caja o de una ronda. */
	deUnaCaja(): SonidoDeCaja {
		const siManda = (hacer: () => void) => {
			if (this.#caja === esta) hacer();
		};
		const esta: SonidoDeCaja = {
			tocar: (id, cual) => this.tocar(id, cual),
			momento: (momento) => siManda(() => this.#ponerMomento(momento)),
			fallo: () => siManda(() => this.#motor?.fallo()),
			leyendo: (si) => siManda(() => (this.#leyendoEnLaCaja = si)),
			soltar: () =>
				siManda(() => {
					this.#caja = undefined;
					this.#leyendoEnLaCaja = false;
					this.#ponerMomento({ tipo: 'plano' });
				})
		};
		this.#caja = esta;
		this.#leyendoEnLaCaja = false;
		return esta;
	}

	#ponerMomento(momento: MomentoDelJuego) {
		this.#momento = momento;
		this.#motor?.momento(momento);
	}

	// --- En marcha ------------------------------------------------------------------------------------

	/** Se llama una vez, desde la banda de subtítulos, que va en el marco. Devuelve la función que lo para. */
	iniciar(): () => void {
		const fin = new AbortController();
		this.#fin = fin;
		const escuchar = (tipo: string, hacer: (e: Event) => void) =>
			addEventListener(tipo, hacer, { signal: fin.signal, capture: true, passive: true });
		for (const gesto of ['pointerdown', 'keydown']) escuchar(gesto, () => void this.#cargar());
		for (const tipo of ['click', 'change', 'input']) escuchar(tipo, (e) => this.#interfaz(e));
		// Un diálogo que se descarga la primera vez se abre después del gesto: lo dice el foco, que se va a él.
		for (const tipo of ['click', 'keydown', 'pointerdown', 'pointermove', 'focusin'])
			escuchar(tipo, (e) => this.#mirar(e));
		addEventListener('keydown', this.#tecla, { signal: fin.signal });

		const dejar = $effect.root(() => {
			$effect(() => this.#motor?.ajustar($state.snapshot(ajustes.sonido)));
			$effect(() => this.#motor?.silenciar(this.silenciado));
			$effect(() => {
				const delante = this.#leyendoEnLaCaja || this.#leyendoDelante || seLee(page.route.id);
				this.#motor?.leyendo(delante);
			});
			$effect(() => this.#alCambiarDePantalla(page.route.id, page.params));
			$effect(() => this.#alCambiarLaLuz(ajustes.resuelto?.tema));
		});
		return () => {
			fin.abort();
			dejar();
			this.#motor?.cerrar();
			this.#motor = undefined;
		};
	}

	/** Descarga el motor y la lista de sonidos con el primer gesto. Si falla, se vuelve a intentar con el siguiente. */
	#cargar(): Promise<void> {
		const fin = this.#fin;
		if (this.#motor || !fin || page.route.id === BANCO) return Promise.resolve();
		this.#cargando ??= this.#traerElMotor(fin).finally(() => (this.#cargando = undefined));
		return this.#cargando;
	}

	async #traerElMotor(fin: AbortController): Promise<void> {
		try {
			const [{ MotorDeSonido }, { MANIFIESTO }, { SONIDOS }, { seguirLaPartida }] = await Promise.all([
				import('#lib/audio/motor.ts'),
				import('#lib/audio/manifiesto.ts'),
				import('#lib/audio/sonidos.ts'),
				import('./sonido-partida.svelte.ts')
			]);
			if (fin.signal.aborted) return;
			const motor = new MotorDeSonido({
				tabla: SONIDOS,
				manifiesto: MANIFIESTO,
				ajustes: $state.snapshot(ajustes.sonido),
				alEscribir: (lineas) => (this.lineas = lineas)
			});
			motor.momento(this.#momento);
			fin.signal.addEventListener('abort', motor.escuchar());
			// El gesto ya ha pasado, pero cuenta: el navegador se acuerda de que se ha tocado la página.
			motor.arrancar();
			this.#motor = motor;
			this.#leyendoDelante = hayAlgoQueLeer();
			fin.signal.addEventListener('abort', seguirLaPartida(motor, (id) => this.tocar(id)));
		} catch {
			// Sin red, por ejemplo: en silencio, que no es un error del juego.
		}
	}

	#tecla = (e: KeyboardEvent) => {
		if (e.repeat || atajoDe(e) !== 'sonido') return;
		e.preventDefault();
		this.alternarSilencio();
	};

	// --- La interfaz ----------------------------------------------------------------------------------

	/** Un botón, un interruptor o un regulador. */
	#interfaz(e: Event) {
		const toque = queSuena(e);
		if (!toque) return;
		const ahora = performance.now();
		if (toque.id === 'ui_regulador') {
			if (ahora - this.#ultimaMuesca < ENTRE_MUESCAS) return;
			this.#ultimaMuesca = ahora;
		}
		// Primero, lo que haga la pantalla. Si al pulsar ya ha sonado otra cosa (el dial, la luz), la tecla se calla.
		setTimeout(() => {
			if (this.#ultimo < ahora) this.tocar(toque.id, toque.cual);
		});
	}

	/** Después de cada gesto: si se ha movido el dial, y si hay algo delante que leer. */
	#mirar(e: Event) {
		// Mover el ratón solo cuenta si se está girando el dial con él.
		if (e.type === 'pointermove' && !(e as PointerEvent).buttons) return;
		if (!this.#motor || this.#antes) return;
		this.#antes = elegidas();
		setTimeout(() => {
			const antes = this.#antes;
			this.#antes = undefined;
			if (antes && seMueveElDial(antes, elegidas())) this.tocar('dial_trinquete');
			this.#leyendoDelante = hayAlgoQueLeer();
		});
	}

	#alCambiarDePantalla(ruta: string | null, parametros: { id?: string }) {
		const antes = this.#ruta;
		this.#ruta = ruta;
		this.#lugar = lugarDe(ruta, parametros) ?? this.#lugar;
		this.#motor?.lugar(this.#sala ?? this.#lugar);
		untrack(() => {
			if (esUnViaje(antes, ruta)) this.tocar('tranvia');
			this.#leyendoDelante = hayAlgoQueLeer();
		});
	}

	#alCambiarLaLuz(tema: string | undefined) {
		const antes = this.#tema;
		this.#tema = tema;
		// Al abrir el juego la luz ya estaba así: no se ha tocado ningún interruptor.
		if (antes && tema && tema !== antes) untrack(() => this.tocar('modo_luz', tema === 'dia' ? 0 : 1));
	}
}

export const sonido = new SonidoDelJuego();

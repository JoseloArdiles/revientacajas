// Lo que pasa en la mesa de un minijuego (plan 4.6 y 6.9.10): qué pieza se tiene en la mano y dónde está cada una.
// Con el teclado se coge con Espacio, se mueve con las flechas, se suelta con Intro y se devuelve con Escape. Con el
// puntero, se toca la pieza y después el sitio, o se arrastra. Cada movimiento se dice en voz alta.
import { tick } from 'svelte';
import { anunciador } from '#lib/director/anunciador.ts';
import { sonido } from '#lib/estado/sonido.svelte.ts';
import type { FichaMinijuego, Jugada, PiezaDeJuego, VistaMinijuego } from '#lib/nucleo/laminas.ts';
import { sinMarcas } from '#lib/textos.ts';
import { alLado, colocar, sitiosDe, type TipoDeJuego } from './jugada.ts';

export class Mesa {
	readonly ficha: FichaMinijuego;
	readonly tipo: TipoDeJuego;
	vista = $state.raw() as VistaMinijuego;
	/** La pieza que se tiene en la mano, por su puesto en `vista.piezas`. */
	cogida = $state<number>();
	/** Adónde puede ir la que se tiene en la mano. */
	readonly sitios = $derived.by(() =>
		this.cogida === undefined ? [] : sitiosDe(this.tipo, this.vista.piezas, this.cogida)
	);
	/** Dentro de esto están las piezas: aquí se busca la que tiene que recibir el foco. */
	raiz: HTMLElement | undefined;

	private jugada: Jugada;
	/** Cómo estaba todo al coger la pieza, por si se devuelve. */
	private antes: Jugada;
	private readonly jugar: (jugada: Jugada) => VistaMinijuego;

	constructor(ficha: FichaMinijuego, jugar: (jugada: Jugada) => VistaMinijuego) {
		this.ficha = ficha;
		this.tipo = ficha.tablero.tipo;
		this.vista = ficha.vista;
		this.jugada = this.antes = ficha.inicio;
		this.jugar = jugar;
	}

	readonly sePuedeMover = (pieza: PiezaDeJuego): boolean => pieza.sitios.length > 0;

	/** Coge la pieza o, si ya es la que se tiene en la mano, la suelta donde está. */
	coger(cual: number) {
		if (this.cogida === cual) return this.soltar();
		if (!this.sePuedeMover(this.pieza(cual))) return;
		this.cogida = cual;
		this.antes = this.jugada;
		decir(
			`En la mano: ${this.pieza(cual).nombre}, ${this.pieza(cual).donde}. Flechas para mover, Intro para soltar, Escape para devolver.`
		);
	}

	soltar() {
		const cual = this.cogida;
		if (cual === undefined) return;
		this.cogida = undefined;
		sonido.tocar(this.vista.resuelto ? 'rueda_alineada' : 'ficha_papel');
		this.contar(cual);
	}

	/** Deja la pieza como estaba antes de cogerla. */
	devolver() {
		const cual = this.cogida;
		if (cual === undefined) return;
		this.cogida = undefined;
		this.cambiar(this.antes, cual);
	}

	/** Un paso con las flechas. */
	mover(paso: 1 | -1) {
		if (this.cogida === undefined) return;
		const sitio = alLado(this.tipo, this.sitios, this.jugada[this.cogida] ?? null, paso);
		if (sitio === undefined) decir('No hay más sitio por ahí.');
		else this.llevar(this.cogida, sitio);
	}

	/** Lleva la pieza a ese sitio sin soltarla. */
	llevar(cual: number, sitio: number | null) {
		if (this.jugada[cual] === sitio) return;
		this.cambiar(colocar(this.tipo, this.jugada, cual, sitio), cual);
	}

	/** Pone la que se tiene en la mano en ese sitio, y la suelta. */
	poner(sitio: number) {
		const cual = this.cogida;
		if (cual === undefined || !this.sitios.includes(sitio)) return;
		this.llevar(cual, sitio);
		this.soltar();
	}

	/** Vuelve a la mano, si no es de las que empiezan puestas. */
	quitar(cual: number) {
		if (this.ficha.inicio[cual] !== null) return;
		this.cogida = undefined;
		this.llevar(cual, null);
	}

	reiniciar() {
		this.cogida = undefined;
		this.jugada = this.ficha.inicio;
		this.vista = this.ficha.vista;
		decir('Todo vuelve a su sitio.');
	}

	/** Las teclas de la pieza que se tiene en la mano. Espacio e Intro ya la cogen y la sueltan: es un botón. */
	tecla(e: KeyboardEvent) {
		if (this.cogida === undefined || e.ctrlKey || e.altKey || e.metaKey) return;
		const cual = this.cogida;
		const acciones: Record<string, () => void> = {
			ArrowLeft: () => this.mover(-1),
			ArrowUp: () => this.mover(-1),
			ArrowRight: () => this.mover(1),
			ArrowDown: () => this.mover(1),
			Escape: () => this.devolver(),
			Delete: () => this.quitar(cual),
			Backspace: () => this.quitar(cual)
		};
		const accion = acciones[e.key];
		if (!accion) return;
		e.preventDefault();
		// Escape también abre la pausa: aquí solo devuelve la pieza.
		e.stopPropagation();
		accion();
	}

	private pieza(cual: number): PiezaDeJuego {
		return this.vista.piezas[cual]!;
	}

	private cambiar(jugada: Jugada, cual: number) {
		this.jugada = jugada;
		this.vista = this.jugar(jugada);
		this.contar(cual);
		// Al cambiar de sitio, el navegador le quita el foco a la pieza que se acaba de mover.
		void tick().then(() => this.raiz?.querySelector<HTMLElement>(`[data-pieza="${cual}"]`)?.focus());
	}

	private contar(cual: number) {
		const { nombre, donde } = this.pieza(cual);
		decir(`${nombre}, ${donde}. ${this.vista.anuncio}`);
	}
}

const decir = (texto: string) => anunciador().decir(sinMarcas(texto));

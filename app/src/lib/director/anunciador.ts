// El único anunciador de la interfaz (plan 4.15.4): lo que se le lee a quien usa lector de pantalla.
//
// Son dos regiones invisibles, creadas una vez y usadas siempre: la educada espera a que el lector acabe lo
// que está diciendo; la urgente lo interrumpe, y es solo para los errores que no dejan seguir.
//
// Cada anuncio es un párrafo nuevo, en vez de cambiar el texto del anterior. Así dos iguales seguidos se leen
// los dos, y ninguno pisa al de antes. Pasado un rato se quitan, para que no se queden al final de la página.

/**
 * Lo que se espera antes de cada anuncio. Un lector no lee lo que ya estaba en una región cuando la descubre,
 * y si llegan varios en el mismo instante puede quedarse solo con uno.
 */
const PAUSA = 100;
/** Con esto da tiempo de sobra: lo que ya ha empezado a leer no se corta al quitar el párrafo. */
const SE_QUITA_A_LOS = 10_000;

export class Anunciador {
	private documento: Document;
	private educada: HTMLElement;
	private urgente: HTMLElement;
	private cola: { region: HTMLElement; texto: string }[] = [];
	private siguiente?: ReturnType<typeof setTimeout>;

	constructor(documento: Document = document) {
		this.documento = documento;
		this.educada = this.crearRegion('polite');
		this.urgente = this.crearRegion('assertive');
		this.urgente.setAttribute('role', 'alert');
		// Con la pestaña oculta los lectores no leen nada: lo pendiente se dice al volver.
		documento.addEventListener('visibilitychange', () => this.preparar());
	}

	/** Se lee cuando el lector acabe lo que esté diciendo. */
	decir(texto: string): void {
		this.cola.push({ region: this.educada, texto });
		this.preparar();
	}

	/** Se lee ya, aunque corte a otro. Solo para un error que no deja seguir. */
	alertar(texto: string): void {
		this.cola.push({ region: this.urgente, texto });
		this.preparar();
	}

	private crearRegion(modo: 'polite' | 'assertive'): HTMLElement {
		const region = this.documento.createElement('div');
		region.className = 'solo-lector';
		region.setAttribute('aria-live', modo);
		// Se lee solo lo que se añade, no la región entera ni lo que se quita.
		region.setAttribute('aria-atomic', 'false');
		region.setAttribute('aria-relevant', 'additions');
		this.documento.body.append(region);
		return region;
	}

	private get oculta(): boolean {
		return this.documento.visibilityState === 'hidden';
	}

	private preparar() {
		if (this.siguiente !== undefined || this.cola.length === 0 || this.oculta) return;
		this.siguiente = setTimeout(() => {
			this.siguiente = undefined;
			if (!this.oculta) this.escribir();
			this.preparar();
		}, PAUSA);
	}

	/** Escribe uno: primero los urgentes y, si no hay, el que lleve más tiempo. */
	private escribir() {
		const urgente = this.cola.findIndex((a) => a.region === this.urgente);
		const [anuncio] = this.cola.splice(Math.max(0, urgente), 1);
		if (!anuncio) return;
		const parrafo = this.documento.createElement('p');
		parrafo.textContent = anuncio.texto;
		anuncio.region.append(parrafo);
		setTimeout(() => parrafo.remove(), SE_QUITA_A_LOS);
	}
}

let unico: Anunciador | undefined;

/** El anunciador de la página. Se crea la primera vez que se pide; conviene que sea al abrir el juego. */
export function anunciador(): Anunciador {
	return (unico ??= new Anunciador());
}

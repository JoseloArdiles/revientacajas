// «Leer en voz alta» (Lectura fácil, plan 4.15.6): lo dicen las voces en español del sistema. Si no hay ninguna, los
// botones no salen. Se prefiere una que esté en el equipo: con las demás, el navegador manda el texto a otro sitio.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { sinMarcas } from '#lib/textos.ts';

class Voz {
	#voz = $state.raw<SpeechSynthesisVoice | undefined>();
	/** Quién ha pedido lo que se está leyendo. */
	leyendo = $state.raw<string | undefined>();

	constructor() {
		if (!('speechSynthesis' in globalThis)) return;
		// Casi siempre llegan un momento después de cargar la página.
		const elegir = () => {
			const suyas = speechSynthesis.getVoices().filter((v) => v.lang.toLowerCase().startsWith('es'));
			const delEquipo = suyas.filter((v) => v.localService);
			const deAqui = (v: SpeechSynthesisVoice) => v.lang.replace('_', '-') === navigator.language;
			this.#voz = delEquipo.find(deAqui) ?? delEquipo[0] ?? suyas.find(deAqui) ?? suyas[0];
		};
		elegir();
		speechSynthesis.addEventListener('voiceschanged', elegir);
	}

	get hay(): boolean {
		return ajustes.valores.lecturaFacil && this.#voz !== undefined;
	}

	/** Lee un texto del contenido, sin sus marcas. Si se estaba leyendo otro, lo deja. */
	leer(quien: string, texto: string): void {
		if (!this.#voz) return;
		this.callar();
		const frase = new SpeechSynthesisUtterance(sinMarcas(texto));
		frase.voice = this.#voz;
		frase.lang = this.#voz.lang;
		frase.onend = frase.onerror = () => {
			if (this.leyendo === quien) this.leyendo = undefined;
		};
		this.leyendo = quien;
		speechSynthesis.speak(frase);
	}

	callar(): void {
		if (this.leyendo === undefined) return;
		this.leyendo = undefined;
		speechSynthesis.cancel();
	}
}

export const voz = new Voz();

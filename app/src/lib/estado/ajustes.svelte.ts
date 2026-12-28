// Los ajustes de presentación: cómo se ve, cómo se lee y cómo suena el juego (plan 3.12 y 6.5.8; canon d.14).
//
// No cambian las reglas, así que no viven en la partida (en Rust) sino en `localStorage`, con la
// clave `rc.ajustes.v1`. Allí hay un bloque por partida y un bloque `equipo` para cuando todavía no
// hay ninguna (3.12.13). Este módulo:
//
// 1. lee el bloque que manda y lo guarda en variables reactivas (runas `$state`), para que la
//    pantalla de Ajustes se pinte sola al cambiar algo;
// 2. al cambiar un ajuste, lo guarda al momento (no hay botón «Guardar», b.9) y lo aplica al
//    documento con la misma función que usa `static/tema-inicial.js` antes de pintar;
// 3. sigue al sistema en vivo («Como el sistema»), mira la hora cada minuto («Según la hora») y se
//    entera si otra pestaña cambia los ajustes.

import {
	SONIDO_POR_DEFECTO,
	sonidoDesdeBloque,
	sonidoEnBloque,
	type AjustesDeSonido
} from '#lib/audio/ajustes-sonido.ts';
import {
	desdeBloque,
	enBloque,
	POR_DEFECTO,
	type Daltonismo,
	type Esmalte,
	type NombreAjuste,
	type Valores
} from './catalogo.ts';
import {
	CLAVE,
	escribirDocumento,
	laDeEstaPestana,
	leerDocumento,
	recordarEnEstaPestana,
	type Bloque,
	type Documento
} from './documento.ts';

/** Lo que resuelve `tema-inicial.js` y pone en `<html>`. */
export interface Resuelto {
	tema: 'noche' | 'dia';
	esmalte: Esmalte;
	movimiento: 'completo' | 'reducido' | 'ninguno';
	contraste: 'normal' | 'alto';
	daltonismo: Daltonismo;
	escala: number;
	/** Los fondos se mueven con el puntero: lo pide el ajuste y las animaciones están completas. */
	paralaje: 'si' | 'no';
	/** Lo mismo, con los pilotos. */
	pilotos: 'laten' | 'fijos';
}

/** Las funciones que deja `static/tema-inicial.js` en `window.rcTema`. */
interface RcTema {
	aplicar(bloque?: Bloque): Resuelto;
}

function rcTema(): RcTema | undefined {
	return (globalThis as { rcTema?: RcTema }).rcTema;
}

/**
 * El bloque que manda: el de la partida activa o, si no hay, el del equipo. Es la misma regla que
 * `leer()` de `tema-inicial.js`; si cambia allí, tiene que cambiar aquí.
 */
function bloqueDe(activa: string | null, documento: Documento): Bloque {
	const partida = activa ? documento.partidas?.[activa] : undefined;
	return partida ?? documento.equipo ?? {};
}

// ---------------------------------------------------------------------------------------------
// El estado reactivo
// ---------------------------------------------------------------------------------------------

class Ajustes {
	/** Lo que se ha elegido. Es reactivo: al cambiar uno, se repinta lo que lo lee. */
	valores = $state<Valores>({ ...POR_DEFECTO });
	sonido = $state<AjustesDeSonido>({ ...SONIDO_POR_DEFECTO });

	/** Lo que se ve ahora: «Como el sistema» ya resuelto en noche o día, por ejemplo. */
	resuelto = $state<Resuelto | undefined>();
	/** `true` si el navegador no deja guardar (modo privado estricto): se avisa en Ajustes. */
	sinGuardar = $state(false);

	/** Con dos pestañas, cada una puede tener su partida: lo que cambie en una no es de la otra. */
	private deLaPestana = laDeEstaPestana();

	/** La partida abierta, o la última que se abrió: con la que se entra al volver. */
	get activa(): string | null {
		return this.deLaPestana ?? leerDocumento().activa ?? null;
	}

	/**
	 * Pasa a los ajustes de otra partida; con `null`, a los del equipo. La primera vez, la partida
	 * empieza con los del equipo: es lo que se estaba viendo.
	 */
	activar(id: string | null) {
		this.deLaPestana = id;
		recordarEnEstaPestana(id);
		const documento = leerDocumento();
		documento.version = 1;
		documento.activa = id;
		if (id) {
			documento.partidas = { ...documento.partidas };
			documento.partidas[id] ??= structuredClone(documento.equipo ?? {});
		}
		this.escribir(documento);
		this.cargar();
		this.aplicar();
	}

	/** Lee lo guardado y lo pone en las variables. No toca el documento. */
	cargar() {
		const bloque = bloqueDe(this.activa, leerDocumento());
		this.valores = desdeBloque(bloque);
		this.sonido = sonidoDesdeBloque(bloque);
		this.resuelto = this.leerResuelto();
	}

	/** Cambia uno o varios ajustes, los guarda y los aplica. Devuelve lo que había, para poder deshacerlo. */
	cambiar(nuevos: Partial<Valores>): Partial<Valores> {
		const antes = Object.fromEntries(
			(Object.keys(nuevos) as NombreAjuste[]).map((nombre) => [nombre, this.valores[nombre]])
		);
		Object.assign(this.valores, nuevos);
		this.guardar((bloque) => enBloque(bloque, nuevos));
		this.aplicar();
		return antes;
	}

	cambiarSonido(nuevos: Partial<AjustesDeSonido>): Partial<AjustesDeSonido> {
		const antes = $state.snapshot(this.sonido);
		Object.assign(this.sonido, nuevos);
		this.guardar((bloque) => sonidoEnBloque(bloque, this.sonido));
		return antes;
	}

	private guardar(cambio: (bloque: Bloque) => Bloque) {
		const documento = leerDocumento();
		documento.version = 1;
		const { activa } = this;
		const partida = activa ? documento.partidas?.[activa] : undefined;
		if (activa && documento.partidas && partida) {
			documento.partidas[activa] = cambio(partida);
		} else {
			documento.equipo = cambio(documento.equipo ?? {});
		}
		this.escribir(documento);
	}

	private escribir(documento: Documento) {
		// Sin almacenamiento, los ajustes se aplican igual hasta que se cierre la pestaña.
		this.sinGuardar = !escribirDocumento(documento);
	}

	/**
	 * Pone los atributos en `<html>` con los valores de ahora. Si el modo de color cambia, lo hace
	 * con el fundido de una lámpara (la clase `cambiando-tema` de base.css).
	 */
	aplicar() {
		const tema = rcTema();
		if (!tema) return; // sin tema-inicial.js (no debería pasar): se queda como esté
		const antes = document.documentElement.dataset.tema;
		const bloque = enBloque({}, this.valores);
		const resuelto = tema.aplicar(bloque);
		// La clase del fundido puede llegar justo después del cambio de atributo: el navegador
		// calcula los estilos una sola vez para los dos cambios y ya ve la transición.
		if (antes && antes !== resuelto.tema) fundido();
		this.resuelto = resuelto;
	}

	private leerResuelto(): Resuelto | undefined {
		const d = document.documentElement.dataset;
		if (!d.tema) return undefined;
		return {
			tema: d.tema === 'dia' ? 'dia' : 'noche',
			esmalte: (d.esmalte as Esmalte) ?? 'serie',
			movimiento: (d.movimiento as Resuelto['movimiento']) ?? 'completo',
			contraste: d.contraste === 'alto' ? 'alto' : 'normal',
			daltonismo: (d.daltonismo as Daltonismo) ?? 'no',
			escala: Number(document.documentElement.style.getPropertyValue('--escala-texto')) || 1,
			paralaje: d.paralaje === 'si' ? 'si' : 'no',
			pilotos: d.pilotos === 'fijos' ? 'fijos' : 'laten'
		};
	}

	/**
	 * Empieza a seguir al sistema, a la hora y a las otras pestañas. Se llama una vez, desde el
	 * `+layout.svelte` raíz. Devuelve la función que lo para.
	 */
	iniciar(): () => void {
		this.cargar();
		const reaplicar = () => this.aplicar();
		const consultas = [
			'(prefers-color-scheme: dark)',
			'(prefers-reduced-motion: reduce)',
			'(prefers-contrast: more)'
		].map((q) => matchMedia(q));
		for (const c of consultas) c.addEventListener('change', reaplicar);

		// «Según la hora»: mirar el reloj cada minuto (plan 6.5.8). Si no, no hace nada.
		const reloj = setInterval(() => {
			if (this.valores.modoColor === 'hora') this.aplicar();
		}, 60_000);

		// Otra pestaña ha cambiado los ajustes: los mismos aquí.
		const otraPestana = (e: StorageEvent) => {
			if (e.key !== CLAVE) return;
			this.cargar();
			this.aplicar();
		};
		addEventListener('storage', otraPestana);

		return () => {
			for (const c of consultas) c.removeEventListener('change', reaplicar);
			clearInterval(reloj);
			removeEventListener('storage', otraPestana);
		};
	}
}

/** Pone la clase del fundido el tiempo que dura (`--dur-tema`) y la quita. */
function fundido() {
	const raiz = document.documentElement;
	const duracion = milisegundos(getComputedStyle(raiz).getPropertyValue('--dur-tema'));
	if (duracion <= 0) return;
	raiz.classList.add('cambiando-tema');
	setTimeout(() => raiz.classList.remove('cambiando-tema'), duracion + 50);
}

/**
 * `400ms` -> 400 y `0.4s` -> 400. Algunos navegadores devuelven la duración en segundos aunque
 * el token la declare en milisegundos.
 */
export function milisegundos(valor: string): number {
	const numero = parseFloat(valor) || 0;
	return valor.trim().endsWith('ms') ? numero : numero * 1000;
}

/** Los ajustes de presentación, compartidos por toda la interfaz. */
export const ajustes = new Ajustes();

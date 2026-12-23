// Los ajustes de aspecto del juego: modo de color, esmalte, tamaño del texto, animaciones y
// contraste alto (plan 3.12.3 a 3.12.5, 3.12.13 y 6.5.8; canon d.14).
//
// Son ajustes «de presentación»: no cambian las reglas del juego, así que no viven en la partida
// (en Rust) sino en `localStorage`, con la clave `rc.ajustes.v1`. Allí hay un bloque por partida y
// un bloque `equipo` para cuando todavía no hay ninguna (3.12.13). Este módulo:
//
// 1. lee el bloque que manda y lo guarda en variables reactivas (runas `$state`), para que la
//    pantalla de Ajustes se pinte sola al cambiar algo;
// 2. al cambiar un ajuste, lo guarda al momento (no hay botón «Guardar», b.9) y lo aplica al
//    documento con la misma función que usa `static/tema-inicial.js` antes de pintar;
// 3. sigue al sistema en vivo («Como el sistema»), mira la hora cada minuto («Según la hora») y se
//    entera si otra pestaña cambia los ajustes.

/** Modo de color (K54). `sistema` es «Como el sistema» y `hora`, «Según la hora». */
export type ModoColor = 'sistema' | 'hora' | 'noche' | 'dia';
/** Esmalte de la interfaz (K51): los alternativos se compran en el mercado del Tuerto. */
export type Esmalte = 'serie' | 'azul-telegrafo' | 'gris-acero';
/** Animaciones (K52): en pantalla, Como el sistema, Completas, Reducidas y Mínimas. */
export type Animaciones = 'sistema' | 'completo' | 'reducido' | 'ninguno';
/** Contraste alto (d.14): Como el sistema, Sí y No. */
export type Contraste = 'sistema' | 'si' | 'no';

/** Los 7 pasos del tamaño del texto (K53), como fracción: 0,9 es el 90 %. */
export const PASOS_TEXTO = [0.9, 1, 1.1, 1.25, 1.5, 1.75, 2] as const;
/** Horas que se pueden elegir con «Según la hora» (d.14). */
export const HORAS_DIA = ['05:00', '06:00', '07:00', '08:00', '09:00', '10:00', '11:00', '12:00'];
export const HORAS_NOCHE = ['16:00', '17:00', '18:00', '19:00', '20:00', '21:00', '22:00', '23:00'];

/** Las secciones de Ajustes que tienen ya algo de este módulo (K65). */
export type Seccion = 'aspecto' | 'lectura' | 'movimiento';

/** Lo que este módulo guarda: los valores tal como se escriben en `rc.ajustes.v1`. */
export interface Aspecto {
	modoColor: ModoColor;
	diaDesde: string;
	nocheDesde: string;
	esmalte: Esmalte;
	tamano: number;
	animaciones: Animaciones;
	contraste: Contraste;
}

export const POR_DEFECTO: Aspecto = {
	modoColor: 'sistema',
	diaDesde: '08:00',
	nocheDesde: '20:00',
	esmalte: 'serie',
	tamano: 1,
	animaciones: 'sistema',
	contraste: 'sistema'
};

/** Qué ajustes pertenecen a cada sección, para «Restablecer esta sección». */
const CAMPOS_DE: Record<Seccion, (keyof Aspecto)[]> = {
	aspecto: ['modoColor', 'diaDesde', 'nocheDesde', 'esmalte', 'contraste'],
	lectura: ['tamano'],
	movimiento: ['animaciones']
};

// ---------------------------------------------------------------------------------------------
// El formato guardado (3.12.13)
// ---------------------------------------------------------------------------------------------

const CLAVE = 'rc.ajustes.v1';

/** Un bloque de ajustes: secciones con claves sueltas. Lo que no conocemos se conserva tal cual. */
type Bloque = Record<string, Record<string, unknown> | undefined>;

interface Documento {
	version?: number;
	activa?: string | null;
	equipo?: Bloque;
	partidas?: Record<string, Bloque>;
	[otra: string]: unknown;
}

/** Lo que resuelve `tema-inicial.js` y pone en `<html>`. */
export interface Resuelto {
	tema: 'noche' | 'dia';
	esmalte: Esmalte;
	movimiento: 'completo' | 'reducido' | 'ninguno';
	contraste: 'normal' | 'alto';
	daltonismo: 'no' | 'rojo-verde';
	escala: number;
}

/** Las funciones que deja `static/tema-inicial.js` en `window.rcTema`. */
interface RcTema {
	aplicar(bloque?: Bloque): Resuelto;
}

function rcTema(): RcTema | undefined {
	return (globalThis as { rcTema?: RcTema }).rcTema;
}

function leerDocumento(): Documento {
	try {
		const crudo: unknown = JSON.parse(localStorage.getItem(CLAVE) ?? 'null');
		return crudo && typeof crudo === 'object' ? (crudo as Documento) : {};
	} catch {
		return {};
	}
}

/**
 * El bloque que manda: el de la partida activa o, si no hay, el del equipo. Es la misma regla que
 * `leer()` de `tema-inicial.js`; si cambia allí, tiene que cambiar aquí.
 */
function bloqueActivo(documento: Documento): Bloque {
	const partida = documento.activa ? documento.partidas?.[documento.activa] : undefined;
	return partida ?? documento.equipo ?? {};
}

/** Lee un valor solo si es uno de los permitidos; si no, el de por defecto. */
function uno<T extends string>(valor: unknown, permitidos: readonly T[], defecto: T): T {
	return permitidos.includes(valor as T) ? (valor as T) : defecto;
}

/** Convierte el bloque guardado en valores con tipo. Un valor desconocido se ignora (3.12.13). */
export function desdeBloque(bloque: Bloque): Aspecto {
	const aspecto = bloque.aspecto ?? {};
	const lectura = bloque.lectura ?? {};
	const tamano = Number(lectura.tamano);
	return {
		modoColor: uno(aspecto.modo_color, ['sistema', 'hora', 'noche', 'dia'], 'sistema'),
		diaDesde: uno(aspecto.dia_desde, HORAS_DIA, POR_DEFECTO.diaDesde),
		nocheDesde: uno(aspecto.noche_desde, HORAS_NOCHE, POR_DEFECTO.nocheDesde),
		esmalte: uno(aspecto.esmalte, ['serie', 'azul-telegrafo', 'gris-acero'], 'serie'),
		tamano: PASOS_TEXTO.includes(tamano as (typeof PASOS_TEXTO)[number]) ? tamano : 1,
		animaciones: uno(
			bloque.movimiento?.animaciones,
			['sistema', 'completo', 'reducido', 'ninguno'],
			'sistema'
		),
		contraste: uno(bloque.acceso?.contraste, ['sistema', 'si', 'no'], 'sistema')
	};
}

/** Escribe los valores en el bloque, sin tocar las demás claves que ya tuviera. */
export function enBloque(bloque: Bloque, a: Aspecto): Bloque {
	return {
		...bloque,
		aspecto: {
			...bloque.aspecto,
			modo_color: a.modoColor,
			dia_desde: a.diaDesde,
			noche_desde: a.nocheDesde,
			esmalte: a.esmalte
		},
		lectura: { ...bloque.lectura, tamano: a.tamano },
		movimiento: { ...bloque.movimiento, animaciones: a.animaciones },
		acceso: { ...bloque.acceso, contraste: a.contraste }
	};
}

// ---------------------------------------------------------------------------------------------
// El estado reactivo
// ---------------------------------------------------------------------------------------------

class Ajustes {
	// Lo que la persona ha elegido. Cada campo es reactivo: al cambiarlo, lo que lo lee se repinta.
	modoColor = $state<ModoColor>(POR_DEFECTO.modoColor);
	diaDesde = $state(POR_DEFECTO.diaDesde);
	nocheDesde = $state(POR_DEFECTO.nocheDesde);
	esmalte = $state<Esmalte>(POR_DEFECTO.esmalte);
	tamano = $state(POR_DEFECTO.tamano);
	animaciones = $state<Animaciones>(POR_DEFECTO.animaciones);
	contraste = $state<Contraste>(POR_DEFECTO.contraste);

	/** Lo que se ve ahora: «Como el sistema» ya resuelto en noche o día, por ejemplo. */
	resuelto = $state<Resuelto | undefined>();
	/** `true` si el navegador no deja guardar (modo privado estricto): se avisa en Ajustes. */
	sinGuardar = $state(false);

	/** La partida abierta, o la última que se abrió: con la que se entra al volver. */
	get activa(): string | null {
		return leerDocumento().activa ?? null;
	}

	/**
	 * Pasa a los ajustes de otra partida; con `null`, a los del equipo. La primera vez, la partida
	 * empieza con los del equipo: es lo que se estaba viendo.
	 */
	activar(id: string | null) {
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

	/** Los valores actuales como un objeto normal (sin reactividad), para guardarlos. */
	valores(): Aspecto {
		return {
			modoColor: this.modoColor,
			diaDesde: this.diaDesde,
			nocheDesde: this.nocheDesde,
			esmalte: this.esmalte,
			tamano: this.tamano,
			animaciones: this.animaciones,
			contraste: this.contraste
		};
	}

	/** Lee lo guardado y lo pone en las variables. No toca el documento. */
	cargar() {
		const a = desdeBloque(bloqueActivo(leerDocumento()));
		this.modoColor = a.modoColor;
		this.diaDesde = a.diaDesde;
		this.nocheDesde = a.nocheDesde;
		this.esmalte = a.esmalte;
		this.tamano = a.tamano;
		this.animaciones = a.animaciones;
		this.contraste = a.contraste;
		this.resuelto = this.leerResuelto();
	}

	/** Cambia un ajuste, lo guarda y lo aplica. */
	cambiar<K extends keyof Aspecto>(clave: K, valor: Aspecto[K]) {
		const nuevos = { ...this.valores(), [clave]: valor };
		this.poner(nuevos);
	}

	/** «Restablecer esta sección» (b.9). Devuelve lo que había, para poder deshacerlo. */
	restablecer(seccion: Seccion): Aspecto {
		const antes = this.valores();
		const nuevos = { ...antes };
		for (const campo of CAMPOS_DE[seccion]) {
			(nuevos as Record<string, unknown>)[campo] = POR_DEFECTO[campo];
		}
		this.poner(nuevos);
		return antes;
	}

	/** Vuelve a unos valores anteriores (el «Deshacer» del aviso). */
	deshacer(antes: Aspecto) {
		this.poner(antes);
	}

	private poner(a: Aspecto) {
		this.modoColor = a.modoColor;
		this.diaDesde = a.diaDesde;
		this.nocheDesde = a.nocheDesde;
		this.esmalte = a.esmalte;
		this.tamano = a.tamano;
		this.animaciones = a.animaciones;
		this.contraste = a.contraste;
		this.guardar(a);
		this.aplicar();
	}

	private guardar(a: Aspecto) {
		const documento = leerDocumento();
		documento.version = 1;
		const partida = documento.activa ? documento.partidas?.[documento.activa] : undefined;
		if (documento.activa && documento.partidas && partida) {
			documento.partidas[documento.activa] = enBloque(partida, a);
		} else {
			documento.equipo = enBloque(documento.equipo ?? {}, a);
		}
		this.escribir(documento);
	}

	private escribir(documento: Documento) {
		try {
			localStorage.setItem(CLAVE, JSON.stringify(documento));
			this.sinGuardar = false;
		} catch {
			// Sin almacenamiento: los ajustes se aplican igual hasta que se cierre la pestaña.
			this.sinGuardar = true;
		}
	}

	/**
	 * Pone los atributos en `<html>` con los valores de ahora. Si el modo de color cambia, lo hace
	 * con el fundido de una lámpara (la clase `cambiando-tema` de base.css).
	 */
	aplicar() {
		const tema = rcTema();
		if (!tema) return; // sin tema-inicial.js (no debería pasar): se queda como esté
		const antes = document.documentElement.dataset.tema;
		const bloque = enBloque({}, this.valores());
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
			daltonismo: d.daltonismo === 'rojo-verde' ? 'rojo-verde' : 'no',
			escala: Number(document.documentElement.style.getPropertyValue('--escala-texto')) || 1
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
			if (this.modoColor === 'hora') this.aplicar();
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

/** Los ajustes de aspecto, compartidos por toda la interfaz. */
export const ajustes = new Ajustes();

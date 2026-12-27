// Los atajos de una tecla que se pueden cambiar (plan 4.2.6 y 3.12.9): el único sitio en el que está escrito con qué
// tecla se hace cada cosa.
//
// Una pantalla no pregunta «¿es la N?», sino «¿qué atajo es esta tecla?», con `atajoDe` (`cerradura/teclas.ts`). Así, si
// alguien pone otra tecla en Ajustes, cambia en todas partes. La hoja de atajos y Ajustes leen de aquí lo que enseñan,
// y lo que hace cada uno, en palabras, está en `interfaz/atajos.ts`.
//
// Una tecla se guarda escrita: `n`, `Alt+n` o `Ctrl+Alt+n`, siempre en ese orden.

/** Cada atajo, con su tecla de serie. */
export const DE_SERIE = {
	opcion1: '1',
	opcion2: '2',
	opcion3: '3',
	opcion4: '4',
	opcion5: '5',
	opcion6: '6',
	noLoSe: 'n',
	pista: 'p',
	seguridad: 's',
	/** Ver la lámina paso a paso, o cerrarla. */
	lamina: 'l',
	/** El mensaje original de `rustc`. */
	mensaje: 'o',
	cuaderno: 'c',
	/** Plano o Ciudad. */
	vista: 'v',
	/** La lámina o el llavero, como tabla. */
	tabla: 't',
	/** Ir a la búsqueda del Cuaderno. */
	buscar: '/',
	sonido: 'm'
} as const;

export type Atajo = keyof typeof DE_SERIE;
export const ATAJOS = Object.keys(DE_SERIE) as Atajo[];

/** Solo los que se han cambiado. */
export type Teclas = Readonly<Partial<Record<Atajo, string>>>;

export const teclaEn = (teclas: Teclas, atajo: Atajo): string => teclas[atajo] ?? DE_SERIE[atajo];

/** El atajo que ya usa esa tecla. */
export const quienUsa = (teclas: Teclas, tecla: string): Atajo | undefined =>
	ATAJOS.find((atajo) => teclaEn(teclas, atajo) === tecla);

/** Pone esa tecla. Si es la de serie, no hay nada que guardar. */
export function conTecla(teclas: Teclas, atajo: Atajo, tecla: string): Teclas {
	const { [atajo]: _, ...demas } = teclas;
	return tecla === DE_SERIE[atajo] ? demas : { ...demas, [atajo]: tecla };
}

/** Lo que se ha pulsado, escrito como se guarda. `undefined`: una tecla sin letra, como las flechas, o solo Ctrl. */
export function teclaPulsada(e: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'metaKey'>): string | undefined {
	if (e.metaKey || [...e.key].length !== 1) return undefined;
	if (!e.ctrlKey && !e.altKey) return e.key.toLowerCase();
	// Con Alt, en un Mac la N escribe otra cosa, y con Ctrl y Alt a la vez, Windows entiende AltGr: cuenta la tecla.
	const cual = /^(?:Key|Digit)(.)$/.exec(e.code)?.[1] ?? e.key;
	return `${e.ctrlKey ? 'Ctrl+' : ''}${e.altKey ? 'Alt+' : ''}${cual.toLowerCase()}`;
}

/** `Ctrl+Alt+n`, en partes: la última es la tecla. El `+` también puede serlo. */
export const partesDe = (tecla: string): string[] =>
	(/^(Ctrl\+)?(Alt\+)?(.+)$/u.exec(tecla) ?? []).slice(1).flatMap((p) => (p ? [p.length > 1 ? p.slice(0, -1) : p] : []));

/** Sin Ctrl ni Alt, choca con los programas de voz y con algunos lectores de pantalla: son las que se apagan. */
export const esSuelta = (tecla: string): boolean => [...tecla].length === 1;

/**
 * Las que no pueden ser un atajo, aunque lleven una letra: Espacio pulsa botones, `?` abre la hoja de atajos y las
 * demás son del navegador. Con Ctrl, entre todos los navegadores usan todas las letras y todos los números. El porqué
 * de cada una, para quien la elija, está en `interfaz/atajos.ts`.
 */
export const estaReservada = (tecla: string): boolean => /^( |\?|Ctrl\+[a-z0-9+=-]|Alt\+[def])$/.test(tecla);

/**
 * Lo guardado, sin fiarse: puede ser de otra versión o estar tocado a mano. Con la misma tecla en dos atajos, uno no
 * serviría: el que la ha tomado vuelve a la suya.
 */
export function leerTeclas(guardado: unknown): Teclas {
	let teclas: Teclas = {};
	for (const atajo of ATAJOS) {
		const tecla = (guardado as Teclas | null | undefined)?.[atajo];
		if (typeof tecla === 'string' && /^(Ctrl\+)?(Alt\+)?\S$/u.test(tecla) && !estaReservada(tecla)) {
			teclas = conTecla(teclas, atajo, tecla);
		}
	}
	const repetida = (atajo: Atajo) => ATAJOS.some((otro) => otro !== atajo && teclaEn(teclas, otro) === teclas[atajo]);
	for (const atajo of ATAJOS) if (repetida(atajo)) teclas = conTecla(teclas, atajo, DE_SERIE[atajo]);
	return ATAJOS.some(repetida) ? {} : teclas;
}

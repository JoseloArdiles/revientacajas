// El documento de los ajustes, `rc.ajustes.v1` en `localStorage` (plan 3.12.13): un bloque por partida y
// uno del `equipo` para cuando todavía no hay ninguna.
//
// Los de aspecto los lleva `ajustes.svelte.ts`. Aquí está lo que comparten todos: leerlo, escribirlo y
// cambiar una sección sin tocar las demás.

export const CLAVE = 'rc.ajustes.v1';

/** Un bloque de ajustes: secciones con claves sueltas. Lo que no conocemos se conserva tal cual. */
export type Bloque = Record<string, Record<string, unknown> | undefined>;

export interface Documento {
	version?: number;
	activa?: string | null;
	equipo?: Bloque;
	partidas?: Record<string, Bloque>;
	[otra: string]: unknown;
}

export function leerDocumento(): Documento {
	try {
		const crudo: unknown = JSON.parse(localStorage.getItem(CLAVE) ?? 'null');
		return crudo && typeof crudo === 'object' ? (crudo as Documento) : {};
	} catch {
		return {};
	}
}

/** `false` si el navegador no deja guardar (modo privado estricto). */
export function escribirDocumento(documento: Documento): boolean {
	try {
		localStorage.setItem(CLAVE, JSON.stringify(documento));
		return true;
	} catch {
		return false;
	}
}

/** Dónde recuerda cada pestaña su partida. También lo lee `static/tema-inicial.js`. */
const DE_LA_PESTANA = 'rc.partida';

/** La partida de esta pestaña, también al recargarla. En una recién abierta no hay ninguna. */
export function laDeEstaPestana(): string | null {
	try {
		return sessionStorage.getItem(DE_LA_PESTANA);
	} catch {
		return null;
	}
}

export function recordarEnEstaPestana(partida: string | null): void {
	try {
		if (partida) sessionStorage.setItem(DE_LA_PESTANA, partida);
		else sessionStorage.removeItem(DE_LA_PESTANA);
	} catch {
		// Sin almacenamiento, al recargar se abre la última de cualquier pestaña.
	}
}

/** Una sección de los ajustes de una partida, tal como está guardada. */
export function seccion(partida: string, nombre: string): Record<string, unknown> {
	return leerDocumento().partidas?.[partida]?.[nombre] ?? {};
}

/** Cambia algunas claves de esa sección. `false` si no se ha podido guardar. */
export function cambiarSeccion(
	partida: string,
	nombre: string,
	claves: Record<string, unknown>
): boolean {
	const documento = leerDocumento();
	const bloque = documento.partidas?.[partida] ?? {};
	return escribirDocumento({
		version: 1,
		...documento,
		partidas: {
			...documento.partidas,
			[partida]: { ...bloque, [nombre]: { ...bloque[nombre], ...claves } }
		}
	});
}

/** Quita los ajustes de las partidas que ya no existen. */
export function olvidarAjustesSin(partidas: ReadonlySet<string>): void {
	const documento = leerDocumento();
	const todas = Object.entries(documento.partidas ?? {});
	const quedan = todas.filter(([id]) => partidas.has(id));
	if (quedan.length === todas.length) return;
	escribirDocumento({ ...documento, partidas: Object.fromEntries(quedan) });
}

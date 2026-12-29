// La cola de los avisos breves (CMP-10, plan 4.12.4): cuáles se ven, cuáles esperan y cuándo se va cada uno.
//
// Es una lista que no se modifica: cada función devuelve otra. No mira ningún reloj ni pone temporizadores: la
// hora llega de fuera, en milisegundos, como la da `performance.now()`. Quien la usa es `avisos.svelte.ts`.

import type { VistaInsignia } from '#lib/nucleo/motor.ts';

/** Los errores no van aquí: van en el sitio donde han pasado (`Problema.svelte`). */
export type TipoAviso = 'informacion' | 'exito' | 'aviso' | 'insignia';

export interface NuevoAviso {
	tipo: TipoAviso;
	/** Lo primero que se lee: «Insignia conseguida: Esta vez sí». */
	titulo: string;
	/** Una línea más, si hace falta. */
	texto?: string;
	/** Las que se han ganado, para dibujarlas: el título ya dice sus nombres. */
	insignias?: readonly VistaInsignia[];
	/** Con un botón, el aviso no se va solo: se queda hasta que se pulse o se cierre. */
	accion?: { texto: string; hacer: () => void };
}

export interface Aviso extends NuevoAviso {
	id: number;
	/** Lo que se ve, en milisegundos. Sin límite, `null`. */
	dura: number | null;
}

/** El ajuste «Duración de los avisos». */
export type DuracionDeAvisos = 'normal' | 'larga' | 'hasta-cerrar';

export interface Cola {
	/** De arriba abajo: el más antiguo, arriba. `queda` es lo que le queda a la hora `desde`. */
	visibles: readonly { aviso: Aviso; queda: number | null }[];
	/** Los que no han cabido todavía, por orden de llegada. */
	esperan: readonly Aviso[];
	/** Los últimos que ha habido, del más nuevo al más antiguo: el panel «Avisos recientes». */
	recientes: readonly Aviso[];
	/** La hora a la que se hicieron las cuentas de `queda`. */
	desde: number;
	/** Con el puntero encima o el foco dentro, el tiempo no corre. */
	parada: boolean;
	/** El número del próximo aviso. */
	proximoId: number;
}

/** Los que se ven a la vez. */
export const MAXIMO = 3;
/** Los que se recuerdan. */
const RECIENTES = 30;

export const VACIA: Cola = {
	visibles: [],
	esperan: [],
	recientes: [],
	desde: 0,
	parada: false,
	proximoId: 1
};

/** Seis segundos, y uno más por cada diez palabras. */
export function duracion(aviso: NuevoAviso, ajuste: DuracionDeAvisos = 'normal'): number | null {
	if (aviso.accion || ajuste === 'hasta-cerrar') return null;
	const palabras = `${aviso.titulo} ${aviso.texto ?? ''}`.trim().split(/\s+/).length;
	return (6000 + 100 * palabras) * (ajuste === 'larga' ? 2 : 1);
}

/** Deja pasar el tiempo: quita los que ya se han visto bastante y saca los que esperaban. */
export function avanzar(cola: Cola, ahora: number): Cola {
	const pasado = cola.parada ? 0 : ahora - cola.desde;
	const siguen = cola.visibles
		.map(({ aviso, queda }) => ({ aviso, queda: queda === null ? null : queda - pasado }))
		.filter(({ queda }) => queda === null || queda > 0);
	return acomodar({ ...cola, visibles: siguen, desde: ahora });
}

/**
 * Pone un aviso. Si no cabe, espera a que se vaya otro; y si ninguno se va a ir solo, le deja el sitio el más
 * antiguo, que se queda en los recientes. El mismo aviso dos veces no se repite: vuelve a empezar su tiempo.
 */
export function poner(
	cola: Cola,
	nuevo: NuevoAviso,
	ahora: number,
	ajuste?: DuracionDeAvisos
): Cola {
	const alDia = avanzar(cola, ahora);
	const igual = (a: NuevoAviso) =>
		a.tipo === nuevo.tipo && a.titulo === nuevo.titulo && a.texto === nuevo.texto;
	if (alDia.esperan.some(igual)) return alDia;
	if (alDia.visibles.some(({ aviso }) => igual(aviso))) {
		return {
			...alDia,
			visibles: alDia.visibles.map((v) => (igual(v.aviso) ? { ...v, queda: v.aviso.dura } : v))
		};
	}
	const aviso: Aviso = { ...nuevo, id: alDia.proximoId, dura: duracion(nuevo, ajuste) };
	return acomodar({
		...alDia,
		proximoId: alDia.proximoId + 1,
		esperan: [...alDia.esperan, aviso],
		recientes: [aviso, ...alDia.recientes].slice(0, RECIENTES)
	});
}

/** Lo cierra quien juega. */
export function quitar(cola: Cola, id: number, ahora: number): Cola {
	const alDia = avanzar(cola, ahora);
	return acomodar({ ...alDia, visibles: alDia.visibles.filter(({ aviso }) => aviso.id !== id) });
}

/** El puntero ha entrado en los avisos, o el foco. */
export function parar(cola: Cola, ahora: number): Cola {
	return { ...avanzar(cola, ahora), parada: true };
}

/** Ya no están: el tiempo sigue por donde iba. */
export function seguir(cola: Cola, ahora: number): Cola {
	return { ...avanzar(cola, ahora), parada: false };
}

/** Lo que falta desde `cola.desde` para que se vaya el primero, para poner el temporizador. */
export function proximo(cola: Cola): number | undefined {
	if (cola.parada) return undefined;
	const quedan = cola.visibles.flatMap(({ queda }) => (queda === null ? [] : [queda]));
	return quedan.length ? Math.min(...quedan) : undefined;
}

/** Llena los huecos con los que esperan. */
function acomodar(cola: Cola): Cola {
	const visibles = [...cola.visibles];
	const esperan = [...cola.esperan];
	for (let aviso = esperan[0]; aviso; aviso = esperan[0]) {
		if (visibles.length >= MAXIMO) {
			if (visibles.some(({ queda }) => queda !== null)) break;
			visibles.shift();
		}
		visibles.push({ aviso, queda: aviso.dura });
		esperan.shift();
	}
	// Sin avisos no hay nada que tenga el puntero encima: el siguiente empieza con el tiempo en marcha.
	return { ...cola, visibles, esperan, parada: cola.parada && visibles.length > 0 };
}

// Por qué no era cada una de las opciones que no se eligieron. El núcleo solo explica lo que se contesta, así
// que se le pregunta por las demás, de una en una. No toca la partida.
import type { Motor, Respuesta, VistaCuerpo, VistaReto } from '#lib/nucleo/motor.ts';
import { arreglosEnPalabras } from './huecos.ts';
import type { Opcion } from './Opciones.svelte';

export interface OtraOpcion {
	opcion: Opcion;
	/** Por qué tienta y por qué no es. En Markdown en línea. */
	porque: string;
}

type Preguntable = Pick<Motor, 'pregunta' | 'corregir_pregunta'>;

/** Cualquiera vale: las opciones se buscan por lo que dicen, y no por su puesto. */
const BARAJA = 0n;

/** Las opciones equivocadas que nadie ha elegido, con su porqué. Vacía si no se elegía entre varias. */
export function otrasOpciones(
	motor: Preguntable,
	reto: VistaReto,
	respuesta: Respuesta | null
): OtraOpcion[] {
	const elegidas = new Set(
		opcionesDe(reto)
			.filter((o) => respuesta && estaEn(o.respuesta, respuesta))
			.map((o) => JSON.stringify(o.opcion))
	);
	const barajado = motor.pregunta(reto.id, BARAJA);
	if (!barajado) return [];
	return opcionesDe(barajado).flatMap(({ opcion, respuesta: sola }) => {
		if (elegidas.has(JSON.stringify(opcion))) return [];
		const { partes } = motor.corregir_pregunta(reto.id, BARAJA, sola);
		// En «¿Compila?», la primera parte es el lado y la segunda, lo que se elige. Al encontrar un fallo, la línea va
		// antes que el arreglo.
		const parte = ['Compila', 'EncontrarBug'].includes(reto.cuerpo.tipo) ? partes[1] : partes[0];
		return parte?.estado === 'Mal' && parte.comentario ? [{ opcion, porque: parte.comentario }] : [];
	});
}

/** Lo que se ofrece en un reto de elegir, y cómo se contesta solo con cada cosa. */
function opcionesDe({ cuerpo, fichas }: VistaReto): { opcion: Opcion; respuesta: Respuesta }[] {
	const una = (indice: number): Respuesta => ({ tipo: 'Opcion', indice });
	if (cuerpo.tipo === 'OpcionMultiple') {
		return cuerpo.opciones.map((texto, i) => ({
			opcion: { texto },
			respuesta: cuerpo.varias ? { tipo: 'Opciones', indices: [i] } : una(i)
		}));
	}
	if (cuerpo.tipo === 'PredecirSalida' && cuerpo.modo === 'Elegir') {
		return cuerpo.salidas.map((salida, i) => ({ opcion: { salida }, respuesta: una(i) }));
	}
	if (cuerpo.tipo === 'Arreglar' && cuerpo.modo === 'Elegir') {
		return arreglosEnPalabras(cuerpo, fichas).map((texto, i) => ({ opcion: { texto }, respuesta: una(i) }));
	}
	if (cuerpo.tipo === 'EncontrarBug') {
		// Da igual en qué línea: solo se mira lo que se dice del arreglo.
		return cuerpo.arreglos.map((arreglo) => ({
			opcion: { texto: `\`${arreglo.trim()}\`` },
			respuesta: { tipo: 'Bug', linea: 1, arreglo }
		}));
	}
	if (cuerpo.tipo !== 'Compila') return [];
	return [
		...cuerpo.salidas.map((salida, i) => ({
			opcion: { salida },
			respuesta: { tipo: 'Compila', salida: i } as const
		})),
		...cuerpo.motivos.map((texto, i) => ({
			opcion: { texto },
			respuesta: { tipo: 'NoCompila', motivo: i, linea: lineaQueSea(cuerpo) } as const
		}))
	];
}

/** Si el reto pide además la línea del error, hay que decir una. Da igual cuál: aquí no se mira. */
const lineaQueSea = (cuerpo: Extract<VistaCuerpo, { tipo: 'Compila' }>) => (cuerpo.pide_linea ? 1 : null);

/** ¿Es `sola` lo que se contestó, o parte de ello? */
function estaEn(sola: Respuesta, respuesta: Respuesta): boolean {
	if (sola.tipo === 'Opciones' && respuesta.tipo === 'Opciones') {
		return sola.indices.every((i) => respuesta.indices.includes(i));
	}
	if (sola.tipo === 'Opcion' && respuesta.tipo === 'Opcion') return sola.indice === respuesta.indice;
	if (sola.tipo === 'Bug' && respuesta.tipo === 'Bug') return sola.arreglo === respuesta.arreglo;
	if (sola.tipo === 'Compila' && respuesta.tipo === 'Compila') return sola.salida === respuesta.salida;
	return sola.tipo === 'NoCompila' && respuesta.tipo === 'NoCompila' && sola.motivo === respuesta.motivo;
}

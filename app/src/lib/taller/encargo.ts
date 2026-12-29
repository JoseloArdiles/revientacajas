// Lo que hay que escribir en la caja del distrito. El núcleo da el enunciado; las pistas, aquí gratis, y la
// explicación salen del distrito ya descargado, porque el núcleo solo las reparte dentro de una cerradura.
import { distritosDescargados } from '#lib/nucleo/motor.ts';

export interface Encargo {
	id: string;
	titulo: string;
	enunciado: string;
	pistas: { texto: string; lineas?: number[] }[];
	explicacion: string;
}

export function encargoDe(reto: string): Encargo | undefined {
	for (const texto of distritosDescargados.values()) {
		const { retos } = JSON.parse(texto) as { retos: Encargo[] };
		const suyo = retos.find((r) => r.id === reto);
		if (suyo) return suyo;
	}
	return undefined;
}

// El proyecto final se escribe por fases, y cada una necesita los archivos de las de antes. El taller los da ya hechos,
// que son los del Jefe; aquí se cambian por los que ha escrito quien juega, si superó su fase.
import type { Archivo, VistaRetoTaller } from '#lib/taller.ts';

/** Una fase de antes que se escribió y se superó: lo que pedía y lo que hay escrito. */
export interface FaseEscrita {
	reto: Pick<VistaRetoTaller, 'archivos' | 'hechos'>;
	trabajo: readonly Archivo[] | null;
}

/** Las fases del Banco Central que se han escrito y superado en el taller. `partida`: la que da `motor.exportar()`. */
export function fasesEscritas(partida: string): readonly string[] {
	const { historia } = JSON.parse(partida) as {
		historia?: { paradas?: { banco?: { escritas?: string[] } } };
	};
	return historia?.paradas?.banco?.escritas ?? [];
}

/**
 * De los archivos que ya vienen hechos, los que quien juega escribió en su fase. Cada uno sale de la fase que lo pedía:
 * en las demás también está, pero ya hecho. `src/main.rs` no se cambia nunca: cada fase tiene el suyo.
 */
export function piezasPropias(
	{ archivos, hechos }: Pick<VistaRetoTaller, 'archivos' | 'hechos'>,
	antes: readonly FaseEscrita[]
): Archivo[] {
	return archivos.flatMap(({ ruta }) => {
		if (ruta === 'src/main.rs' || !hechos.includes(ruta)) return [];
		const fase = antes.find(({ reto }) => reto.archivos.some((a) => a.ruta === ruta) && !reto.hechos.includes(ruta));
		return fase?.trabajo?.find((a) => a.ruta === ruta) ?? [];
	});
}

/** Los mismos archivos, con las piezas en su sitio. */
export const conPiezas = (archivos: readonly Archivo[], piezas: readonly Archivo[]): Archivo[] =>
	archivos.map((a) => piezas.find((p) => p.ruta === a.ruta) ?? a);

/** ¿Están puestas tal cual? */
export const estanPuestas = (archivos: readonly Archivo[], piezas: readonly Archivo[]): boolean =>
	piezas.every((p) => archivos.some((a) => a.ruta === p.ruta && a.codigo === p.codigo));

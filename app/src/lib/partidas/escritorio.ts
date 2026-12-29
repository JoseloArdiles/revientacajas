// Las partidas en la app de escritorio: archivos de verdad, que escribe `escritorio/src/partidas.rs`.
import { llamar } from '#lib/plataforma.ts';
import type { Almacen } from './almacen.ts';

export const escritorio: Almacen = {
	// Aquí las examina el programa, no la página: pedir la lista ya es rápido.
	hayAlguna: async () => (await llamar<unknown[]>('lista_de_partidas')).length > 0,
	lista: () => llamar('lista_de_partidas'),
	cargar: (id) => llamar('cargar_partida', { id }),
	guardar: (id, partida) => llamar('guardar_partida', { id, partida }),
	copias: (id) => llamar('copias_de_partida', { id }),
	restaurar: (id, copia) => llamar('restaurar_copia', { id, copia }),
	borrar: (id) => llamar('borrar_partida', { id }),
	borradas: () => llamar('partidas_borradas'),
	recuperar: (id) => llamar('recuperar_partida', { id }),
	vaciarBorradas: () => llamar('vaciar_borradas'),
	exportar: (id, nombre) => llamar('exportar_partida', { id, nombre }),
	importar: () => llamar('importar_partida')
};

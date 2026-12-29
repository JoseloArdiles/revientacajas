// GENERADO por `cargo xtask sonidos` desde `contenido/sonidos.toml`. No lo edites a mano: cambia el TOML y
// vuelve a ejecutar la orden. La CI falla si este archivo no está al día.
import type { TablaDeSonidos } from './tipos.ts';

/** Qué es cada efecto del juego (plan 5.13.3). */
export const SONIDOS: TablaDeSonidos = {
	ui_tecla: { bus: 'interfaz', variaciones: 4 },
	ui_interruptor: { bus: 'interfaz', variaciones: 2, subtitulo: 'interruptor' },
	ui_regulador: { bus: 'interfaz', variaciones: 3 },
	dial_trinquete: { bus: 'efectos', variaciones: 6, subtitulo: 'tic del dial' },
	rueda_alineada: { bus: 'efectos', variaciones: 3, subtitulo: 'la rueda encaja' },
	cerca_cae: { bus: 'efectos', variaciones: 1, subtitulo: 'clac' },
	pestillo: { bus: 'efectos', variaciones: 4, subtitulo: 'pestillos' },
	puerta_abre: { bus: 'efectos', variaciones: 6, segun: 'caja', subtitulo: 'la puerta se abre' },
	luz_dentro: { bus: 'musica', variaciones: 1, afinado: true },
	sello_conforme: { bus: 'efectos', variaciones: 2, subtitulo: 'sello: conforme' },
	escribano_lee: { bus: 'efectos', variaciones: 1, bucle: true, subtitulo: 'el Escribano lee' },
	escribano_rechaza: { bus: 'efectos', variaciones: 2, subtitulo: 'ding: no compila' },
	nota_margen: { bus: 'efectos', variaciones: 2, subtitulo: 'nota al margen' },
	alarma_suave: { bus: 'efectos', variaciones: 1, subtitulo: 'alarma' },
	alarma_general: { bus: 'efectos', variaciones: 1, subtitulo: 'alarma general' },
	linterna: { bus: 'efectos', variaciones: 1, subtitulo: 'llega la inspectora' },
	estetoscopio: { bus: 'efectos', variaciones: 1, subtitulo: 'escuchas la cerradura' },
	monedas: { bus: 'efectos', variaciones: 3, subtitulo: 'monedas' },
	insignia: { bus: 'efectos', variaciones: 4, segun: 'metal', afinado: true, subtitulo: 'insignia conseguida' },
	ferro_pasos: { bus: 'efectos', variaciones: 1, bucle: true },
	ficha_papel: { bus: 'efectos', variaciones: 3 },
	tranvia: { bus: 'efectos', variaciones: 1, subtitulo: 'tranvía' },
	llave_oxidada: { bus: 'efectos', variaciones: 1, subtitulo: 'llave oxidada' },
	modo_luz: { bus: 'interfaz', variaciones: 2, subtitulo: 'interruptor de la luz' },
	lija: { bus: 'efectos', variaciones: 1, subtitulo: 'lija: la llave brilla' }
};

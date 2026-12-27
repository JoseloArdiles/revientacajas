// Los atajos en palabras: qué hace cada uno, dónde y cómo se escribe su tecla. Lo usan la hoja de atajos y Ajustes.
import { partesDe, type Atajo } from '#lib/estado/atajos.ts';

export const QUE_HACE: Record<Atajo, string> = {
	opcion1: 'Elegir la primera opción',
	opcion2: 'Elegir la segunda opción',
	opcion3: 'Elegir la tercera opción',
	opcion4: 'Elegir la cuarta opción',
	opcion5: 'Elegir la quinta opción',
	opcion6: 'Elegir la sexta opción',
	noLoSe: 'No lo sé todavía',
	pista: 'Pedir una pista',
	seguridad: 'Cambiar la seguridad',
	lamina: 'Ver la lámina paso a paso, o cerrarla',
	mensaje: 'Ver u ocultar el mensaje original de rustc',
	cuaderno: 'Abrir el Cuaderno, o cerrarlo',
	vista: 'Cambiar entre el plano y la ciudad',
	tabla: 'Ver la lámina o el llavero como tabla',
	buscar: 'Buscar en el Cuaderno',
	sonido: 'Silenciar o devolver el sonido'
};

export const OPCIONES: Atajo[] = ['opcion1', 'opcion2', 'opcion3', 'opcion4', 'opcion5', 'opcion6'];

/** Las que hacen siempre lo mismo: las teclas y lo que hacen. Varias en la lista son la misma cosa; con `+`, a la vez. */
export type Fija = [string[], string];

/** Los atajos por el sitio donde funcionan. */
export const DONDE: { donde: string; atajos: (Atajo | Fija)[] }[] = [
	{
		donde: 'En todo el juego',
		atajos: [
			[['Escape'], 'Cerrar lo que está abierto o, si no hay nada, abrir la pausa'],
			[['?', 'F1'], 'Ver estos atajos'],
			'sonido'
		]
	},
	{
		donde: 'En la cerradura',
		atajos: [
			...OPCIONES,
			[['Intro'], 'Probar la combinación'],
			'noLoSe',
			'pista',
			'seguridad',
			'lamina',
			'mensaje',
			'cuaderno'
		]
	},
	{
		donde: 'En la lámina',
		atajos: [
			[['←', '→'], 'Paso atrás y paso adelante'],
			[['Espacio'], 'Reproducir o pausar. Sobre un botón, lo pulsa'],
			'tabla',
			[['Inicio', 'Fin'], 'Ir al principio o hasta el final']
		]
	},
	{ donde: 'En el plano', atajos: ['vista'] },
	{
		donde: 'En otras pantallas',
		atajos: [
			[['←', '→'], 'Pasar las páginas del plan del Jefe'],
			'buscar',
			[['Escape'], 'Saltar la animación de la apertura: sirve cualquier tecla']
		]
	},
	{
		donde: 'Al escribir código',
		atajos: [
			[['Ctrl+Intro'], 'Compilar y probar'],
			[['Escape', 'Tab'], 'Salir del editor: primero una y después la otra']
		]
	}
];

/** Las partes de una tecla, como se ven en un teclado: `Ctrl+Alt+n` es Ctrl, Alt y N. */
export const comoSeEscribe = (tecla: string): string[] =>
	partesDe(tecla).map((parte) => (parte.length > 1 ? parte : parte.toUpperCase()));

/** Por qué no se puede elegir una tecla de las reservadas (`estaReservada`). */
export function porQueNo(tecla: string): string {
	if (tecla === ' ') return 'Espacio pulsa el botón en el que se está. Elige otra tecla.';
	if (tecla === '?') return 'Esa abre la hoja de atajos desde cualquier sitio. Elige otra tecla.';
	if (tecla.startsWith('Ctrl')) {
		return 'Con Ctrl, las letras y los números son del navegador. Prueba con Alt, o con Ctrl y Alt a la vez.';
	}
	return 'Esa es del navegador: abre su menú o va a la dirección. Elige otra tecla.';
}

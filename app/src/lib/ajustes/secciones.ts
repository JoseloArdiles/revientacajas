// Las diez secciones de Ajustes (canon K65), en el orden del índice.
export const SECCIONES = [
	{ id: 'aspecto', nombre: 'Aspecto', que: 'Noche o día, esmalte, contraste y fondos' },
	{ id: 'lectura', nombre: 'Lectura', que: 'Tamaño, espaciado, código, escenas y avisos' },
	{ id: 'movimiento', nombre: 'Movimiento', que: 'Animaciones, apertura, fondos y láminas' },
	{ id: 'sonido', nombre: 'Sonido', que: 'Volúmenes, subtítulos y modo calma' },
	{ id: 'juego', nombre: 'Juego', que: 'Dificultad, pistas, repaso y consejos' },
	{ id: 'perfil', nombre: 'Tu perfil', que: 'Alias, trato, silueta y pañuelo' },
	{ id: 'accesibilidad', nombre: 'Accesibilidad', que: 'Lo que más ayuda, reunido, y el teclado' },
	{ id: 'datos', nombre: 'Tus datos', que: 'Exportar, copias y partidas' },
	{ id: 'taller', nombre: 'Taller', que: 'Compilar Rust en este equipo' },
	{ id: 'informacion', nombre: 'Información', que: 'Versión, créditos y privacidad' }
] as const;

export type Seccion = (typeof SECCIONES)[number]['id'];

// Los paneles que se abren desde cualquier pantalla: los atajos de teclado (P31) y los avisos recientes (P32). Los
// pinta el marco de la aplicación, uno cada vez.
export const paneles = $state<{ abierto: 'atajos' | 'recientes' | undefined }>({ abierto: undefined });

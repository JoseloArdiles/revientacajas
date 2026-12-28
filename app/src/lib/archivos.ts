// Guardar y abrir archivos.
import type { Exportado } from './partidas/almacen.ts';
import { esEscritorio, llamar } from './plataforma.ts';

/** Guarda un texto con ese nombre: en la web, una descarga; en el escritorio se pregunta dónde. */
export async function descargar(nombre: string, texto: string): Promise<Exportado> {
	if (esEscritorio()) return llamar('guardar_archivo', { nombre, texto });
	const url = URL.createObjectURL(new Blob([texto], { type: 'application/json' }));
	const enlace = document.createElement('a');
	enlace.href = url;
	enlace.download = nombre;
	enlace.click();
	// Safari empieza la descarga un poco después del clic: si la dirección ya no existe, no baja nada.
	setTimeout(() => URL.revokeObjectURL(url), 60_000);
	return 'guardado';
}

/** Pide un archivo `.json`. `null` si se cierra la ventana sin elegir. */
export function elegirArchivo(): Promise<File | null> {
	return new Promise((resolver) => {
		const entrada = document.createElement('input');
		entrada.type = 'file';
		entrada.accept = '.json,application/json';
		entrada.addEventListener('change', () => resolver(entrada.files?.[0] ?? null));
		entrada.addEventListener('cancel', () => resolver(null));
		entrada.click();
	});
}

/**
 * El nombre que se propone al exportar: `revientacajas-Gato-2026-12-22.json`. El alias lo escribe quien
 * juega: fuera lo que no puede ir en el nombre de un archivo.
 */
export function nombreDeArchivo(alias: string, fecha = new Date()): string {
	const limpio = alias
		.replace(/[\u0000-\u001f<>:"/\\|?*]/g, '')
		.replace(/\s+/g, '-')
		.replace(/^[.-]+|[.-]+$/g, '');
	const dos = (n: number) => String(n).padStart(2, '0');
	const dia = `${fecha.getFullYear()}-${dos(fecha.getMonth() + 1)}-${dos(fecha.getDate())}`;
	return ['revientacajas', limpio, dia].filter(Boolean).join('-') + '.json';
}

// El taller (solo escritorio): compilar y probar Rust de verdad con el rustc del jugador.
// Estos tipos copian los de `crates/taller/src/informe.rs` y `estado.rs`.
// [S2] Más adelante se generarán desde Rust, como los del núcleo.

export type Rustc = { ruta: string; rustup: string | null; version: string };

export type EstadoTaller =
	| { tipo: 'Listo'; rustc: Rustc }
	| { tipo: 'SinRust' }
	| { tipo: 'RustAntiguo'; rustc: Rustc }
	| { tipo: 'FaltaObjetivo'; rustc: Rustc };

export type Diagnostico = {
	nivel: string;
	codigo: string | null;
	mensaje: string;
	linea: number | null;
	columna: number | null;
	/** Líneas de las marcas secundarias (`---`), sin la principal. */
	relacionadas: number[];
	texto: string;
};

export type ResultadoPrueba =
	| { tipo: 'Pasa'; ms: number }
	| { tipo: 'Falla'; obtenido: string; esperado: string }
	| { tipo: 'Panico'; mensaje: string; linea: number | null }
	| { tipo: 'SinTiempo'; ms: number }
	| { tipo: 'PilaAgotada' }
	| { tipo: 'SinMemoria' }
	| { tipo: 'SalidaDemasiadoLarga'; salida: string }
	| { tipo: 'Otro'; detalle: string };

export type InformeTaller = {
	compila: boolean;
	rechazo: string | null;
	error: string | null;
	diagnosticos: Diagnostico[];
	pruebas: [string, ResultadoPrueba][];
	ms_compilacion: number;
	ms_total: number;
};

async function llamar<T>(comando: string, argumentos?: Record<string, unknown>): Promise<T> {
	const { invoke } = await import('@tauri-apps/api/core');
	return invoke<T>(comando, argumentos);
}

export const estadoTaller = () => llamar<EstadoTaller>('estado_taller');
export const prepararTaller = () => llamar<string>('preparar_taller');
export const probarCodigo = (codigo: string) => llamar<InformeTaller>('probar_codigo', { codigo });

/** Lo que ve el jugador de cada resultado (plan 6.10.4). */
export function describir(nombre: string, r: ResultadoPrueba): string {
	switch (r.tipo) {
		case 'Pasa':
			return 'Pasa';
		case 'Falla':
			return `Se esperaba ${r.esperado} y tu función dejó ${r.obtenido}`;
		case 'Panico':
			return `Pánico${r.linea ? ` en la línea ${r.linea}` : ''}: ${r.mensaje}`;
		case 'SinTiempo':
			return `Tu programa llevaba ${(r.ms / 1000).toFixed(1)} segundos en la prueba «${nombre}» y lo hemos parado`;
		case 'PilaAgotada':
			return `Tu programa se ha quedado sin pila en la prueba «${nombre}». Suele pasar cuando una función se llama a sí misma sin parar.`;
		case 'SinMemoria':
			return 'Tu programa ha pedido más memoria de la que permite el taller (64 MB)';
		case 'SalidaDemasiadoLarga':
			return 'Tu programa escribió más de 64 KB: salida demasiado larga';
		case 'Otro':
			return r.detalle;
	}
}

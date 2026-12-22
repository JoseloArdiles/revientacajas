// El motor de las láminas y de los minijuegos (plan maestro 6.12.1). Va en su propio WASM: para jugar
// la primera rueda no hace falta, así que se descarga al abrir la primera lámina.
// Los tipos vienen de Rust, generados por `tsify` en `generado/laminas.d.ts`.
import iniciar, { MotorLaminas } from './generado/laminas.js';
import urlWasm from './generado/laminas_bg.wasm?url';
import { distritosDescargados } from './motor.ts';

export type {
	Conector,
	Disposicion,
	ErrorPrestamo,
	FichaMinijuego,
	GuionResuelto,
	Jugada,
	Nodo,
	PasoGuion,
	Pieza,
	PiezaDeJuego,
	TableroMinijuego,
	VistaMinijuego
} from './generado/laminas.js';
export { MotorLaminas };

let cargado: Promise<MotorLaminas> | undefined;
/** Las rutas de los distritos que ya ha leído. */
const leidos = new Set<string>();

/**
 * El motor de las láminas, con las de todos los distritos que ha descargado el juego. Se puede llamar
 * cada vez que se abre una: solo se descarga la primera.
 */
export async function abrirLaminas(): Promise<MotorLaminas> {
	cargado ??= iniciar({ module_or_path: urlWasm }).then(() => new MotorLaminas());
	const laminas = await cargado;
	for (const [ruta, texto] of distritosDescargados) {
		if (leidos.has(ruta)) continue;
		laminas.cargar_distrito(texto);
		leidos.add(ruta);
	}
	return laminas;
}

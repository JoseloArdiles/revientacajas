// Una partida que puede salir con el sereno. Pulir una llave cuesta varios días de repaso: aquí se apunta sin más en la
// partida de las dos primeras paradas. Es texto, y no un objeto, porque la semilla no cabe en un número de JavaScript.
import type { AjustesDeJuego } from '../../src/lib/nucleo/motor.ts';
import { archivo_de_partida, importar_partida } from '../../src/lib/nucleo/generado/nucleo.js';
import { partidaEnLaParada } from './jugador.ts';

interface Como {
	/** «Mostrar el contrarreloj». */
	encendida?: boolean;
	tiempo?: AjustesDeJuego['contrarreloj_tiempo'];
	pulidas?: boolean;
}

/** Como la guarda «Exportar progreso». */
export function partidaParaElSereno({ encendida = true, tiempo = 'vez_y_media', pulidas = true }: Como = {}): string {
	const { partida } = importar_partida(partidaEnLaParada(2, 'Rosa'), null);
	const cambiar = (texto: string, de: string, a: string) => {
		if (!texto.includes(de)) throw new Error(`En la partida no está ${de}`);
		return texto.replaceAll(de, a);
	};
	let suya = cambiar(partida, '"contrarreloj":false', `"contrarreloj":${encendida}`);
	suya = cambiar(suya, '"contrarreloj_tiempo":"vez_y_media"', `"contrarreloj_tiempo":"${tiempo}"`);
	if (pulidas) suya = cambiar(suya, '"pulida_el":null', '"pulida_el":1');
	return archivo_de_partida(suya);
}

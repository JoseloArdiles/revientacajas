// Jugar la caja de ejemplo del núcleo acertando o fallando a propósito. La vista no dice cuál es la respuesta
// buena, así que se prueban todas en copias de la partida hasta dar con una que haga lo que se quiere.
//
// Lo usan el banco `/dev/director` y las pruebas de unidad, que en Node cargan el WASM a su manera: por eso
// `Motor` llega directamente de lo generado y no de `motor.ts`.
import {
	type Accion,
	type Evento,
	Motor,
	type Respuesta,
	type Resultado,
	type VistaCerradura,
	type VistaPartida
} from '#lib/nucleo/generado/nucleo.js';

type Ruedas = Extract<VistaCerradura, { tipo: 'Ruedas' }>;

/** Responde al reto que toca, o a su «¿por qué?». Al acertar, lo que falta es solo pulsar «Siguiente». */
export function jugar(
	motor: Motor,
	vista: VistaPartida,
	como: 'bien' | 'mal',
	minuto: number
): Resultado {
	const cerradura = vista.en_juego?.cerradura;
	if (cerradura?.tipo !== 'Ruedas') throw new Error('No es una caja con ruedas');
	for (const accion of posibles(cerradura)) {
		const copia = new Motor(undefined, motor.exportar(), 0n);
		const { eventos } = copia.despachar(accion, minuto);
		copia.free();
		if (eventos.some(como === 'bien' ? acierta : falla)) return motor.despachar(accion, minuto);
	}
	throw new Error(`Ninguna respuesta sale ${como}`);
}

const acierta = ({ tipo }: Evento) => tipo === 'RuedaAlineada' || tipo === 'PreguntaPorque';
const falla = (e: Evento) =>
	e.tipo === 'ExplicacionLista' && e.explicacion.veredicto === 'Alarma';

/** Todo lo que se puede contestar. Los retos de ejemplo son de «¿Compila?». */
function posibles({ reto, turno }: Ruedas): Accion[] {
	if (!reto) return [];
	if (turno.porque) {
		return turno.porque.map((_, razon) => ({ tipo: 'ResponderPorque', reto: reto.id, razon }));
	}
	if (reto.cuerpo.tipo !== 'Compila') throw new Error('Solo sé contestar a «¿Compila?»');
	const respuestas: Respuesta[] = [
		...reto.cuerpo.salidas.map((_, salida): Respuesta => ({ tipo: 'Compila', salida })),
		...reto.cuerpo.motivos.map(
			(_, motivo): Respuesta => ({ tipo: 'NoCompila', motivo, linea: null })
		)
	];
	return respuestas.map((respuesta) => ({
		tipo: 'Responder',
		reto: reto.id,
		respuesta,
		tiempo_ms: 20_000
	}));
}

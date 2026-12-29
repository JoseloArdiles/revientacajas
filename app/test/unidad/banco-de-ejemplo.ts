// Un Banco Central de ejemplo, para probar el final del juego sin jugarlo entero y sin contar lo que pasa en él: una
// parada con su pestillo y, detrás, las seis fases, con una sola rueda cada una. Las escenas dicen solo cuáles son.
import type { Accion, Motor, VistaPartida } from '../../src/lib/nucleo/generado/nucleo.js';

export const FASES = ['La cerradura', 'Las pistas', 'La entrada', 'La caja', 'El chivato', 'El gran golpe'];
const CONCEPTO = 'C09.1';
const RUTA = 'distritos/banco-central.ejemplo.json';

interface Indice {
	distritos: { parada: number | 'banco' }[];
	cajas: object[];
}

/** Las cajas del Banco Central en el índice. */
const cajas = FASES.map((nombre, i) => {
	const reto = `PF${i + 1}`;
	const ranuras = [{ concepto: CONCEPTO, nivel: 'N2', variantes: [`${reto}.1`] }];
	const clase = i < 5 ? 'Sala' : 'Distrito';
	return { id: reto, parada: 'banco', nombre, clase, ranuras, montaje: `${reto}m`, reto };
});

/** El mismo índice, con el Banco Central ya hecho. */
export function conElBanco<T extends Indice>(indice: T): T {
	const distritos = indice.distritos.map((d) =>
		d.parada === 'banco' ? { ...d, publicado: true, archivos: [{ ruta: RUTA }] } : d
	);
	return { ...indice, distritos, cajas: [...indice.cajas, ...cajas] };
}

/** Un índice mínimo: una parada con una caja, y el Banco Central, que se abre al terminarla. */
export const INDICE = conElBanco({
	version: 1,
	distritos: [
		{
			id: '01-barrio',
			parada: 1,
			nombre: 'Barrio de los Casilleros',
			publicado: true,
			pestillo: 'Lacre y bisagra',
			archivos: [{ ruta: 'distritos/01-barrio.ejemplo.json' }]
		},
		{ id: 'banco-central', parada: 'banco' as const, nombre: 'Banco Central de Herrumbre', tras: [1] }
	],
	cajas: [
		{
			id: '01-barrio/unica',
			parada: 1,
			nombre: 'La única',
			clase: 'Distrito',
			ranuras: [{ concepto: CONCEPTO, nivel: 'N2', variantes: ['R09.1'] }]
		}
	],
	conceptos: [{ id: CONCEPTO, nombre: '`struct`', llave: 'La ficha', parada: 1, libro: '5.1' }]
});

const comun = {
	nivel: 'N2',
	conceptos: [CONCEPTO],
	plataformas: ['Web', 'Escritorio'],
	revision: 1,
	personaje: 'Jefe',
	pistas: [{ texto: '¿Qué falta?' }],
	explicacion: 'Es la que encaja.',
	libro: '5.1'
};
const rueda = (id: string, titulo: string) => ({
	...comun,
	id,
	titulo,
	enunciado: '¿Qué imprime?',
	codigo: { texto: 'mod pista;\n\nfn main() {\n    println!("{}", 1);\n}\n' },
	archivos: [
		{ ruta: 'src/pista.rs', codigo: 'pub enum Pista {\n    Exacto,\n    Ausente,\n}\n' },
		{ ruta: 'src/comparador.rs', codigo: 'pub fn evaluar() -> usize {\n    0\n}\n' },
		{ ruta: 'radio.txt', codigo: '02:10 Todo en calma\n02:30 Alarma en el muelle\n' }
	],
	dictamen: { tipo: 'Compila', salida: '1\n' },
	cuerpo: {
		OpcionMultiple: {
			varias: false,
			orden_fijo: true,
			opciones: [
				{ valor: 'Un uno', correcta: true },
				{ valor: 'Un dos', comentario: 'Sale lo que hay entre los paréntesis.' }
			]
		}
	}
});

/** El contenido del Banco Central. */
export const BANCO = {
	version: 1,
	distrito: 'banco-central',
	malentendidos: [],
	escribano: [],
	laminas: { guiones: [] },
	retos: FASES.flatMap((titulo, i) => {
		const id = `PF${i + 1}`;
		return [
			rueda(`${id}.1`, `Un paso de «${titulo}»`),
			{
				...comun,
				id: `${id}m`,
				titulo,
				nivel: 'J',
				enunciado: 'Se monta por piezas:',
				dictamen: { tipo: 'Compila', salida: '1\n' },
				cuerpo: { Montaje: { de: id, programa: 'fn main() {}\n', pasos: [`${id}.1`], invitacion: 'Prueba a cambiarlo.' } }
			},
			{
				...comun,
				id,
				titulo,
				nivel: 'J',
				plataformas: ['Escritorio'],
				enunciado: 'Escribe este archivo:',
				cuerpo: {
					Escribir: {
						programa: false,
						con_red: false,
						firmas: [],
						plantilla: 'todo!()\n',
						pruebas: [],
						aceptados: [],
						nombres: [],
						montaje: `${id}m`
					}
				}
			}
		];
	}),
	escenas: ['AlLlegar', 'Giro', 'Epilogo'].map((tipo) => ({
		id: tipo.toLowerCase(),
		titulo: `Una escena de ejemplo: ${tipo}`,
		cuando: { tipo },
		bloques: [
			{ tipo: 'Acotacion', texto: 'Aquí se cuenta algo.' },
			{ tipo: 'Dialogo', quien: 'Jefe', texto: '«Y aquí se dice algo.»' }
		]
	}))
};

/** El contenido de la parada de antes. */
export const BARRIO = {
	version: 1,
	distrito: '01-barrio',
	malentendidos: [],
	escribano: [],
	laminas: { guiones: [] },
	retos: [rueda('R09.1', 'Una rueda')],
	escenas: []
};

/** Abre una caja de una sola rueda contestando bien. Devuelve lo que ha pasado al abrirla. */
export function abrir(motor: Motor, caja: string, minuto: number) {
	const { parada } = motor.vista().cajas.find((c) => c.id === caja)!;
	const hacer = (accion: Accion) => motor.despachar(accion, minuto);
	const reto = retoDe(hacer({ tipo: 'EmpezarCaja', parada, caja }).vista);
	const respuestas = [0, 1].map((indice) => ({ tipo: 'Opcion' as const, indice }));
	for (const respuesta of respuestas) {
		const { eventos, vista } = hacer({ tipo: 'Responder', reto, respuesta, tiempo_ms: 20_000 });
		if (vista.en_juego?.abierta) return eventos;
	}
	throw new Error(`No se ha abierto ${caja}`);
}

function retoDe(vista: VistaPartida): string {
	const cerradura = vista.en_juego?.cerradura;
	if (cerradura?.tipo !== 'Ruedas' || !cerradura.reto) throw new Error('No hay ninguna rueda');
	return cerradura.reto.id;
}

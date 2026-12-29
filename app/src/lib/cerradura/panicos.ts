// Lo que dice la inspectora de cada pánico (P11, plan 4.7.3): qué ha pasado, y por qué el Escribano no podía verlo
// antes. El mensaje es el de verdad, en inglés; aquí se reconocen los que salen al aprender.

export interface LoDeMontero {
	cita: string;
	/** Por qué no lo para el compilador. */
	porque: string;
}

const CUENTAS: Record<string, string> = {
	add: 'La suma',
	subtract: 'La resta',
	multiply: 'La multiplicación',
	negate: 'El cambio de signo'
};

const AL_EJECUTAR = 'porque los valores no se conocen hasta que el programa está en marcha';

export function loQueDiceMontero(mensaje: string): LoDeMontero {
	const posicion = /the len is (\d+) but the index is (\d+)/.exec(mensaje);
	if (posicion) {
		const [, tiene, pide] = posicion;
		return {
			cita: `Posición ${pide}, y solo hay ${tiene}, contando desde la 0. Eso no lo para nadie al compilar. Lo paro yo.`,
			porque: 'porque la posición que se pide no se conoce hasta que el programa está en marcha'
		};
	}
	const cuenta = /attempt to (\w+)(?: \w+)? with overflow/.exec(mensaje)?.[1];
	if (cuenta) {
		return {
			cita: `${CUENTAS[cuenta] ?? 'La cuenta'} no cabe en su tipo. Antes de apuntar un número falso, se para todo.`,
			porque: AL_EJECUTAR
		};
	}
	if (/divide by zero|divisor of zero/.test(mensaje)) {
		return { cita: 'Se ha dividido entre cero. Eso no tiene resultado, así que no se sigue.', porque: AL_EJECUTAR };
	}
	if (/`Option::(unwrap|expect)/.test(mensaje)) {
		return {
			cita: 'Se ha abierto a lo bruto, y dentro no había nada.',
			porque: 'porque si hay algo dentro o no se sabe al ejecutar; quien escribió `unwrap` dijo que sí'
		};
	}
	if (/`Result::(unwrap|expect)/.test(mensaje)) {
		return {
			cita: 'Se ha abierto a lo bruto, y dentro había un error.',
			porque: 'porque si sale bien o mal se sabe al ejecutar; quien escribió `unwrap` dijo que bien'
		};
	}
	if (/char boundary/.test(mensaje)) {
		return { cita: 'Se ha cortado un texto por la mitad de una letra. Media eñe no es nada.', porque: AL_EJECUTAR };
	}
	// `expect` sobre un `Err`: su nota y, detrás, el error tal como lo escribe `{:?}`.
	const nota = /^(.+): \w*Error\b/s.exec(mensaje)?.[1];
	if (nota) {
		return {
			cita: `Se ha abierto a lo bruto, y dentro había un error. Quien lo programó dejó una nota: «${nota}».`,
			porque: 'porque si sale bien o mal se sabe al ejecutar; quien escribió `expect` dijo que bien'
		};
	}
	// Con `panic!`, lo ha pedido el propio programa.
	return {
		cita: 'El programa se ha parado él solo. Aquí tengo lo que dejó dicho.',
		porque: 'porque pararse también es una orden, y está bien escrita'
	};
}

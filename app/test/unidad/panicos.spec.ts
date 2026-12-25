// Lo que dice la inspectora de cada pánico (P11). Los mensajes son los de Rust 1.100.
import { expect, test } from '@playwright/test';
import { loQueDiceMontero } from '../../src/lib/cerradura/panicos.ts';

const casos = [
	['index out of bounds: the len is 3 but the index is 7', /^Posición 7, y solo hay 3/],
	['attempt to add with overflow', /^La suma no cabe/],
	['attempt to subtract with overflow', /^La resta no cabe/],
	['attempt to shift left with overflow', /^La cuenta no cabe/],
	['attempt to divide by zero', /entre cero/],
	['attempt to calculate the remainder with a divisor of zero', /entre cero/],
	['called `Option::unwrap()` on a `None` value', /no había nada/],
	['called `Result::unwrap()` on an `Err` value: ParseIntError { kind: Empty }', /había un error/],
	['El código debe tener solo dígitos: ParseIntError { kind: InvalidDigit }', /una nota: «El código debe tener solo dígitos»/],
	['la caja no se abre', /lo que dejó dicho/]
] as const;

for (const [mensaje, cita] of casos) {
	test(mensaje, () => {
		const dice = loQueDiceMontero(mensaje);
		expect(dice.cita).toMatch(cita);
		// Sigue a «El Escribano no podía verlo,».
		expect(dice.porque).toMatch(/^porque /);
	});
}

// Cuándo se escribe la partida, sin navegador ni disco: el almacén es una función de mentira.
import { expect, test } from '@playwright/test';
import { nombreDeArchivo } from '../../src/lib/archivos.ts';
import type { Resultado } from '../../src/lib/nucleo/motor.ts';
import { Guardado } from '../../src/lib/partidas/guardado.ts';

const cambia = { guardar: true } as Resultado;
const noCambia = { guardar: false } as Resultado;
const pausa = (ms: number) => new Promise((listo) => setTimeout(listo, ms));

/** Un motor que solo sabe contar, y la lista de lo que se ha guardado. */
function preparar(guardar?: (partida: string) => Promise<void>) {
	const escrito: string[] = [];
	const motor = { id: 'p-00000001', cuenta: 0, exportar: () => String(motor.cuenta) };
	const guardado = new Guardado(
		motor,
		async (id, partida) => {
			expect(id).toBe('p-00000001');
			await guardar?.(partida);
			escrito.push(partida);
		},
		20
	);
	const jugar = (resultado = cambia) => {
		motor.cuenta += 1;
		guardado.tras(resultado);
	};
	return { guardado, escrito, jugar };
}

test('varias acciones seguidas se guardan juntas', async () => {
	const { guardado, escrito, jugar } = preparar();
	const estados: string[] = [];
	guardado.alCambiar = () => estados.push(guardado.estado);
	jugar(noCambia);
	expect(guardado.estado).toBe('guardado');
	jugar();
	jugar();
	jugar();
	expect(guardado.estado).toBe('pendiente');
	expect(escrito).toEqual([]);
	await expect.poll(() => escrito).toEqual(['4']);
	expect(estados).toEqual(['pendiente', 'guardado']);
});

test('jugando sin parar también se guarda', async () => {
	const { escrito, jugar } = preparar();
	for (let i = 0; i < 30; i++) {
		jugar();
		await pausa(5);
	}
	expect(escrito.length).toBeGreaterThan(1);
});

test('nunca hay dos escrituras a la vez, y la última es la buena', async () => {
	let aLaVez = 0;
	const { guardado, escrito, jugar } = preparar(async () => {
		aLaVez += 1;
		expect(aLaVez).toBe(1);
		await pausa(15);
		aLaVez -= 1;
	});
	jugar();
	const primera = guardado.ya();
	jugar(); // Cambia mientras se está escribiendo.
	await Promise.all([primera, guardado.ya()]);
	expect(escrito).toEqual(['1', '2']);
	expect(guardado.estado).toBe('guardado');
});

test('si no se puede guardar se dice, y se vuelve a intentar', async () => {
	let lleno = true;
	const { guardado, escrito, jugar } = preparar(async () => {
		if (lleno) throw new Error('No queda sitio.');
	});
	jugar();
	await expect(guardado.ya()).rejects.toThrow('No queda sitio.');
	expect(guardado).toMatchObject({ estado: 'error', problema: 'No queda sitio.' });

	lleno = false;
	jugar();
	await guardado.ya();
	expect(guardado).toMatchObject({ estado: 'guardado', problema: undefined });
	expect(escrito).toEqual(['2']);
	await guardado.ya();
	expect(escrito).toEqual(['2']); // Sin cambios no escribe.
	await guardado.entera();
	expect(escrito).toEqual(['2', '2']);
});

test('el nombre del archivo lleva el alias y el día', () => {
	const dia = new Date(2026, 11, 2);
	expect(nombreDeArchivo('Gato', dia)).toBe('revientacajas-Gato-2026-12-02.json');
	expect(nombreDeArchivo(' Ñu ágil ', dia)).toBe('revientacajas-Ñu-ágil-2026-12-02.json');
	expect(nombreDeArchivo('../a:b?', dia)).toBe('revientacajas-ab-2026-12-02.json');
	expect(nombreDeArchivo('...', dia)).toBe('revientacajas-2026-12-02.json');
});

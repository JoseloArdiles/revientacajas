// El Cuaderno, el llavero y el expediente en palabras (plan 4.9): lo que se busca, lo que se dice y lo que se calla.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { buscar, hojas, llano, type DistritoLeido, type Fuentes } from '../../src/lib/cuaderno/cuaderno.ts';
import { cuantoFalta, dondeYCuando, enPalabras, loDeUnaSecreta } from '../../src/lib/expediente/insignias.ts';
import * as llaves from '../../src/lib/expediente/llaves.ts';
import { codigoReal, cuandoSeSabra, loDelDia, proporcion, tiempo } from '../../src/lib/expediente/medidas.ts';
import type { VistaDia, VistaInsignia, VistaLlave } from '../../src/lib/nucleo/motor.ts';
import { fechaDelDia } from '../../src/lib/nucleo/reloj.ts';

const llave = (cambios: Partial<VistaLlave> = {}): VistaLlave => ({
	concepto: 'C01.1',
	nombre: '`let` y nombres',
	llave: 'La etiqueta',
	parada: 1,
	talla: 'tallada',
	dientes: 2,
	oxido: 'ninguno',
	pulida_el: null,
	proximo_repaso: 103,
	se_practica: true,
	tipos_limpios: ['compila'],
	dias_limpios: 1,
	historial: [{ dia: 100, como: 'limpio' }],
	...cambios
});

test('el llavero cuenta la talla y el óxido por separado', () => {
	expect(llaves.talla(llave({ proximo_repaso: 116 }), 100)).toEqual([
		'Tallada: 2 de 3 dientes',
		'Repaso dentro de 16 días'
	]);
	expect(llaves.talla(llave({ dientes: 3 }), 100)[1]).toBe(
		'Para pulirla, acierta con otro tipo de reto otro día'
	);
	expect(llaves.talla(llave({ dientes: 3, dias_limpios: 2 }), 100)[1]).toBe(
		'Para pulirla, acierta con otro tipo de reto'
	);
	const oxidada = llave({ oxido: 'medio', proximo_repaso: 91 });
	expect(llaves.oxido(oxidada, 100)).toBe('Oxidada: tocaba hace 9 días');
	// Si toca volver a verla, no se dice además una fecha que ya ha pasado.
	expect(llaves.talla(oxidada, 100)).toEqual(['Tallada: 2 de 3 dientes']);
	expect(llaves.oxido(llave({ proximo_repaso: 100 }), 100)).toBe('Toca hoy');
	expect(llaves.oxido(llave(), 100)).toBeUndefined();
	expect(llaves.enPocasPalabras(oxidada, 100)).toBe('tallada, 2 de 3 dientes, oxidada');
});

test('los filtros del llavero', () => {
	const bruta = llave({ talla: 'en_bruto', dientes: 0, proximo_repaso: null, historial: [] });
	expect(llaves.pasa(bruta, 'repaso', 100)).toBe(false);
	expect(llaves.pasa(bruta, 'bruto', 100)).toBe(true);
	expect(llaves.pasa(llave({ proximo_repaso: 99 }), 'repaso', 100)).toBe(true);
	expect(llaves.pasa(llave({ talla: 'pulida' }), 'pulir', 100)).toBe(false);
});

test('los días de juego son fechas de verdad', () => {
	expect(fechaDelDia(0).toDateString()).toBe(new Date(2026, 0, 1).toDateString());
	expect(llaves.diaYMes(356)).toBe('23 de diciembre');
	expect(llaves.fecha(365)).toBe('1 de enero de 2027');
});

test('con pocos casos no se dan porcentajes', () => {
	expect(proporcion({ cuantas: 3, total: 7 })).toBe('3 de 7');
	expect(proporcion({ cuantas: 82, total: 100 })).toMatch(/^82\s%$/);
	expect([tiempo(52), tiempo(60), tiempo(860)]).toEqual(['52 min', '1 h', '14 h 20 min']);
});

test('mientras hay pocas ruedas, se dice cuántas cajas faltan para saber algo', () => {
	const conRuedas = (...totales: number[]) => totales.map((total) => ({ aciertos: { cuantas: 1, total } }));
	const falta = 'más y sabrás qué parada te cuesta y cuál tienes dominada.';
	expect(cuandoSeSabra([])).toBe(`Juega 3 cajas ${falta}`);
	expect(cuandoSeSabra(conRuedas(2, 7))).toBe(`Juega 1 caja ${falta}`);
	expect(cuandoSeSabra(conRuedas(2, 10))).toBeUndefined();
});

test('el código escrito en el taller, en palabras', () => {
	expect(codigoReal(0, 0)).toBeUndefined();
	expect(codigoReal(1, 0)).toBe('1 caja del distrito escrita y compilada');
	expect(codigoReal(0, 2)).toBe('2 encargos escritos y compilados');
	expect(codigoReal(2, 1)).toBe('2 cajas del distrito y 1 encargo, escritos y compilados');
});

test('el diario cuenta el día en frases', () => {
	const dia: VistaDia = {
		dia: 1,
		minutos: 10,
		ruedas: 6,
		cajas: ['a', 'b', 'c'],
		llaves_talladas: 3,
		llaves_pulidas: 0,
		llaves_desoxidadas: 2,
		repasos: 1,
		golpe_del_dia: true,
		insignias: [],
		botin_ganado: 10,
		botin_gastado: 0,
		oficio: 5
	};
	const donde = (caja: string) =>
		caja === 'c' ? { parada: 5, nombre: 'El Puerto' } : { parada: 4, nombre: 'Cocheras' };
	expect(loDelDia(dia, donde)).toEqual([
		'Cocheras: 2 cajas',
		'El Puerto: 1 caja',
		'Repaso: 2 llaves desoxidadas',
		'Golpe del día',
		'Llaves talladas: 3'
	]);
	const suelto = { ...dia, cajas: [], repasos: 0, golpe_del_dia: false, llaves_talladas: 0 };
	expect(loDelDia(suelto, donde)).toEqual(['6 ruedas, sin terminar ninguna caja']);
	const banco = () => ({ parada: 'banco' as const, nombre: 'Banco Central' });
	expect(loDelDia({ ...suelto, cajas: ['a', 'b'] }, banco)).toEqual(['Banco Central: 2 fases']);
});

test('una insignia secreta no dice nada de sí misma', () => {
	const base: VistaInsignia = {
		id: 'x',
		categoria: 'maestria',
		metal: 'plata',
		solo_escritorio: false,
		texto: { nombre: 'Manos limpias', descripcion: 'Abre una caja sin pistas.', ambiente: null, titulo: null },
		conseguida: 3,
		lugar: 5,
		progreso: null
	};
	expect(enPalabras(base)).toBe('Manos limpias, plata, conseguida');
	expect(enPalabras({ ...base, conseguida: null })).toBe(
		'Manos limpias, por conseguir, plata: Abre una caja sin pistas.'
	);
	expect(enPalabras({ ...base, conseguida: null, texto: null })).not.toContain('plata');
	expect(cuantoFalta({ ...base, progreso: { cuantas: 9, total: 10 } })).toBe('Llevas 9 de 10. Te falta 1.');
});

test('una secreta da su pista después del final, y nunca antes', () => {
	const logros = readFileSync(new URL('../../../contenido/logros.toml', import.meta.url), 'utf8');
	const secretas = logros
		.split('[[logro]]')
		.filter((l) => l.includes('categoria = "secretos"'))
		.map((l) => /^id = "(\w+)"$/m.exec(l)![1]!);
	expect(secretas).toHaveLength(7);
	const pistas = secretas.map((id) => loDeUnaSecreta(id, true));
	expect(new Set(pistas).size).toBe(7);
	expect(pistas.join()).not.toContain('sigue jugando');
	for (const id of [...secretas, 'otra']) expect(loDeUnaSecreta(id, false)).toBe('Insignia secreta: sigue jugando.');
});

test('una insignia dice dónde se consiguió, si se sabe', () => {
	const cuando = '14 de diciembre de 2026';
	expect(dondeYCuando('El Puerto', cuando)).toBe('Conseguida en el Puerto, el 14 de diciembre de 2026.');
	expect(dondeYCuando('Estación del Norte', cuando)).toMatch(/^Conseguida en la Estación del Norte, /);
	expect(dondeYCuando('Cocheras del Tranvía', cuando)).toMatch(/^Conseguida en las Cocheras del Tranvía, /);
	expect(dondeYCuando('Correos y Telégrafos', cuando)).toMatch(/^Conseguida en Correos y Telégrafos, /);
	expect(dondeYCuando(undefined, cuando)).toBe('Conseguida el 14 de diciembre de 2026.');
});

test('el Cuaderno solo apunta lo practicado, y no cuenta soluciones antes de tiempo', () => {
	const fuentes: Fuentes = {
		indice: { distritos: [], conceptos: [], libro: [] },
		llaves: [llave(), llave({ concepto: 'C01.2', talla: 'en_bruto' })],
		terminos: [
			{ id: 'prestamo', termino: 'préstamo', definicion: 'Usar un valor sin quedártelo.' },
			{ id: 'ambito', termino: 'ámbito', definicion: 'Dónde existe una variable.' }
		] as Fuentes['terminos'],
		ideas: [{ malentendido: 'm', veces: 2, concepto: null, texto: 'Dos `let` son dos variables.', contraste: null }],
		errores: [{ codigo: 'E0384', veces: 3 }],
		distritos: [
			{
				parada: 1,
				terminada: false,
				datos: {
					retos: [
						{ conceptos: ['C01.1'], nivel: 'N2', pistas: [{ ejemplo: { codigo: 'dificil', salida: '' } }] },
						{ conceptos: ['C01.1'], nivel: 'N1', pistas: [{}, { ejemplo: { codigo: 'facil', salida: '' } }] }
					],
					malentendidos: [{ id: 'm', concepto: 'C01.1', cuaderno: 'Dos `let` son dos variables.' }],
					plan: { pantallas: [{ bloques: [{ tipo: 'Texto' }, { tipo: 'Lamina', guion: 'G-plan' }] }] },
					escribano: [
						{ codigo: 'E0384', titulo: 'Sin `mut`', articulo: '', arreglos: [] },
						{ codigo: 'E0308', titulo: 'Otro tipo', articulo: '', arreglos: [] }
					] as unknown as DistritoLeido['escribano'],
					laminas: { guiones: [{ id: 'G-plan', titulo: 'A' }, { id: 'G-reto', titulo: 'B' }] }
				}
			}
		]
	};
	const de = (f: Fuentes, seccion: string) => hojas(f).filter((h) => h.seccion === seccion);
	const [apunte, ...mas] = de(fuentes, 'apuntes');
	expect(mas).toEqual([]);
	expect(apunte).toMatchObject({ id: 'C01.1', ejemplo: { codigo: 'facil' } });
	expect(de(fuentes, 'laminas').map((h) => h.id)).toEqual(['G-plan']);
	const terminada = fuentes.distritos.map((d) => ({ ...d, terminada: true }));
	expect(de({ ...fuentes, distritos: terminada }, 'laminas')).toHaveLength(2);
	// La lámina de una llave tallada también está, salvo que explique un reto: esa contaría su solución.
	const conSuya = (reto: { guion?: string }): Fuentes => ({
		...fuentes,
		indice: {
			...fuentes.indice,
			conceptos: [{ id: 'C01.1', nombre: '', llave: '', parada: 1, libro: '3.1', guion: 'G-reto' }]
		},
		distritos: fuentes.distritos.map((d) => ({
			...d,
			datos: { ...d.datos, retos: [...d.datos.retos, { conceptos: ['C01.2'], nivel: 'N1', ...reto }] }
		}))
	});
	expect(de(conSuya({}), 'laminas').map((h) => h.id)).toEqual(['G-plan', 'G-reto']);
	expect(de(conSuya({ guion: 'G-reto' }), 'laminas').map((h) => h.id)).toEqual(['G-plan']);
	expect(de(conSuya({}), 'apuntes')).toMatchObject([{ lamina: 'G-reto' }]);
	// Los artículos dicen cuántas veces se han visto; los demás, que todavía no.
	expect(de(fuentes, 'articulos')).toMatchObject([
		{ id: 'E0308', veces: 0 },
		{ id: 'E0384', veces: 3 }
	]);
	expect(de(fuentes, 'ideas')).toMatchObject([{ id: 'm', concepto: 'C01.1' }]);
	expect(de(fuentes, 'glosario').map((h) => h.id)).toEqual(['ambito', 'prestamo']);

	expect(buscar(hojas(fuentes), 'PRESTAMO').map((h) => h.id)).toEqual(['prestamo']);
	expect(buscar(hojas(fuentes), 'variables dos').map((h) => h.seccion)).toEqual(['apuntes', 'ideas']);
	expect(buscar(hojas(fuentes), '  ')).toEqual([]);
	expect(llano('Año, cigüeña, ámbito')).toBe('año, cigueña, ambito');
});

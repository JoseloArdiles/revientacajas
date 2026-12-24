// Lo que se lee en «Lo que se ha enviado»: cada hecho, en una frase que se entienda.
import { expect, test } from '@playwright/test';
import { enPalabras, type Nombres } from '../../src/lib/datos-uso/frases.ts';
import type { Hecho } from '../../src/lib/nucleo/generado/hechos.d.ts';

const NOMBRES: Nombres = {
	caja: (id) => ({ '01-barrio/mostrador': 'El mostrador' })[id],
	parada: (parada) => ({ '1': 'Barrio de los Casilleros', '5': 'El Puerto' })[parada as '1'],
	insignia: () => undefined
};
const decir = (hecho: Hecho) => enPalabras(hecho, NOMBRES);

const RUEDA: Hecho = {
	tipo: 'rueda',
	reto: 'R01.2',
	revision: 1,
	tipo_reto: 'T03',
	nivel: 'N2',
	caja: '01-barrio/mostrador',
	posicion: 1,
	total: 4,
	intercalada: false,
	vez: 1,
	vuelve: false,
	visto_hace: 'nunca',
	resultado: 'casi',
	pista: 0,
	estetoscopio_gratis: false,
	silenciador: false,
	lamina_antes: false,
	tiempo_s: 45,
	tanteo: false
};

test('una rueda dice qué reto era, cómo fue, con qué ayuda y cuánto se tardó', () => {
	expect(decir(RUEDA)).toBe('Rueda R01.2 (¿Compila?, N2): casi. Sin pistas. 45 segundos.');
	expect(decir({ ...RUEDA, resultado: 'fallo', pista: 2, seguridad: 'lo_se', tiempo_s: 180 })).toBe(
		'Rueda R01.2 (¿Compila?, N2): no encajó. Con los rayos X. Con «Lo sé». 3 minutos.'
	);
});

test('las cajas y las paradas salen con su nombre; lo que no se conoce, con el suyo', () => {
	const termina: Hecho = {
		tipo: 'caja_termina',
		caja: '01-barrio/mostrador',
		abierta: true,
		alineadas: 4,
		total: 4,
		alarmas: 1,
		ruedas_con_pista: 0,
		botin: '50-99',
		marcha_baja: false,
		tiempo_s: 600
	};
	expect(decir(termina)).toBe(
		'El mostrador: abierta. 4 de 4 ruedas. 1 alarma. Botín: de 50 a 99 monedas. 10 minutos.'
	);
	expect(decir({ ...termina, caja: 'J09', botin: '200_mas' })).toContain('J09: abierta.');
	expect(decir({ ...termina, botin: '200_mas' })).toContain('Botín: 200 monedas o más.');
	expect(decir({ tipo: 'caja_empieza', contexto: 'repaso', repetida: false })).toBe(
		'El trabajito de la noche: empieza.'
	);
	expect(
		decir({
			tipo: 'plan_del_jefe',
			parada: '5',
			pantallas_vistas: 2,
			pantallas_total: 8,
			micro_acertadas: 0,
			micro_total: 0,
			sin_chuleta_acertadas: 0,
			saltado: true,
			tiempo_s: 1
		})
	).toBe('Plan del Jefe del Puerto, saltado. 2 de 8 páginas. 1 segundo.');
});

test('los tramos se leen como una cantidad, no como un código', () => {
	const inicio = decir({
		tipo: 'inicio',
		pantalla: 'ancha',
		dificultad: 'aprendiz',
		ajuste_automatico: true,
		ofrecer_pista: 'tras_1',
		preguntar_seguridad: true,
		porques: 'automaticas',
		prologo_terminado: true,
		distritos_terminados: '1-2',
		antiguedad: 'hoy',
		ausencia: '0',
		noches: 'mas_30'
	});
	expect(inicio).toContain('Paradas terminadas: de 1 a 2.');
	expect(inicio).toContain('Noches jugadas: más de 30.');
});

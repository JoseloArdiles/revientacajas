// Lo que suena por cómo va la partida, y no por lo que se toca: el sonido del dial que se lleva puesto (plan 3.11.2), la
// lija que le quita el óxido a una llave (3.7.3) y la llave que pide repaso (5.13.3).
//
// Va aparte porque necesita la partida y la colección, y el marco de la página no las necesita para nada: se descarga con
// el motor, después del primer gesto.
import { page } from '$app/state';
import type { MotorDeSonido } from '#lib/audio/motor.ts';
import type { IdEfecto } from '#lib/audio/tipos.ts';
import { puesto } from '#lib/coleccion/puesto.svelte.ts';
import { juego } from './juego.svelte.ts';

/** La lija suena después del clic de la rueda, mientras la llave se limpia. En milisegundos. */
const TRAS_LA_RUEDA = 300;
/** Al llegar al plano, primero se ve; luego chirría la llave. */
const TRAS_LLEGAR = 1200;

/** Sigue a la partida hasta que se llama a la función que devuelve. */
export function seguirLaPartida(motor: MotorDeSonido, tocar: (id: IdEfecto) => void): () => void {
	/** De qué partida y de qué día son las llaves apuntadas: al cambiar, no se comparan con las de antes. */
	let cuando = '';
	let piden = 0;
	let oxidadas = new Set<string>();
	/** El último día que ha chirriado: una vez basta. */
	let avisado = '';
	const relojes = new Set<ReturnType<typeof setTimeout>>();

	/** El llavero entero solo se pide si ha cambiado cuántas llaves piden repaso: quitarle el óxido a una la quita de ahí. */
	function mirarLasLlaves() {
		const { vista, abierta } = juego;
		if (!vista || !abierta) return;
		const ahora = `${abierta.motor.id} ${vista.hoy.dia}`;
		const { llaves_por_repasar } = vista.hoy;
		if (ahora === cuando && llaves_por_repasar === piden) return;
		const antes = ahora === cuando ? oxidadas : new Set<string>();
		cuando = ahora;
		piden = llaves_por_repasar;
		oxidadas = new Set(
			abierta.motor
				.llavero()
				.filter((llave) => llave.oxido !== 'ninguno')
				.map((llave) => llave.concepto)
		);
		if (![...antes].some((llave) => !oxidadas.has(llave))) return;
		const reloj = setTimeout(() => {
			relojes.delete(reloj);
			tocar('lija');
		}, TRAS_LA_RUEDA);
		relojes.add(reloj);
	}

	const dejar = $effect.root(() => {
		$effect(() => motor.dial(puesto.sonido));
		$effect(mirarLasLlaves);
		$effect(() => {
			if (page.route.id !== '/(juego)/plano' || !juego.vista) return;
			if (oxidadas.size === 0 || avisado === cuando) return;
			const reloj = setTimeout(async () => {
				// Con el primer gesto de la partida, los sonidos pueden estar todavía llegando.
				await motor.traer('inicio');
				avisado = cuando;
				tocar('llave_oxidada');
			}, TRAS_LLEGAR);
			return () => clearTimeout(reloj);
		});
	});
	return () => {
		dejar();
		for (const reloj of relojes) clearTimeout(reloj);
	};
}

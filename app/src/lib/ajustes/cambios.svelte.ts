// Lo que se dice abajo al cambiar un ajuste. No hay botón «Guardar»: cada cambio se guarda al momento, y
// «Restablecer esta sección» no pregunta porque se puede deshacer.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import type { Ficha } from './fichas.ts';

class Cambios {
	aviso = $state('');
	deshacer = $state.raw<(() => Promise<void>) | undefined>();

	async hacer(cambio: () => unknown, dicho = 'Cambio guardado.', deshacer?: () => Promise<void>) {
		try {
			await cambio();
			this.aviso = ajustes.sinGuardar
				? 'No podemos guardar tus ajustes en este navegador. Se aplicarán hasta que cierres la pestaña.'
				: dicho;
			this.deshacer = deshacer;
		} catch (e) {
			console.error(e);
			this.aviso = `No se ha podido cambiar. ${e instanceof Error ? e.message : String(e)}`;
			this.deshacer = undefined;
		}
	}

	restablecer(fichas: Ficha[], nombre: string) {
		const antes = fichas.map((f) => f.valor());
		// De uno en uno: los de la partida se guardan todos juntos, y cada cambio parte del anterior.
		const poner = async (valores: unknown[]) => {
			for (const [i, ficha] of fichas.entries()) {
				if (ficha.valor() !== valores[i]) await ficha.poner(valores[i]);
			}
		};
		return this.hacer(
			() => poner(fichas.map((f) => f.defecto)),
			`Sección ${nombre} restablecida.`,
			() => this.hacer(() => poner(antes), 'Se ha deshecho el cambio.')
		);
	}

	olvidar() {
		this.aviso = '';
		this.deshacer = undefined;
	}
}

export const cambios = new Cambios();

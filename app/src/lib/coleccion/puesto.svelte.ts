// Lo que se lleva puesto y lo que se puede comprar, para todas las pantallas. Lo decide el núcleo: aquí se le
// pregunta una vez por cada cambio de la partida.
//
// Se reparte en valores simples (el identificador y no su ficha): el núcleo los da nuevos con cada acción, y así
// quien solo quiere saber de qué color es el dial no se repinta sin motivo.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import type { CategoriaCosmetico, VistaTrastienda } from '#lib/nucleo/motor.ts';
import { estanteria } from './genero.ts';
import {
	ESMALTE_ACCESIBLE,
	ESMALTE_DE_SERIE,
	ESMALTES,
	TELA_ACCESIBLE,
	TELAS,
	type Esmalte,
	type Tela
} from './pinturas.ts';

class LoPuesto {
	/** `undefined` hasta que se descarga la colección, un momento después de abrir la partida. */
	readonly trastienda: VistaTrastienda | undefined = $derived.by(() => {
		void juego.vista;
		return juego.abierta && juego.conColeccion ? juego.motor.trastienda() : undefined;
	});

	readonly esmalte: string = $derived(this.#de('esmalte_dial') ?? ESMALTE_DE_SERIE);
	/** El estampado, si se lleva alguno; si no, el liso del perfil. */
	readonly panuelo: string | undefined = $derived(
		this.#de('panuelo') ?? juego.vista?.perfil.panuelo
	);

	/** Sin marco, el retrato lleva solo su filo. */
	readonly marco: string | undefined = $derived(this.#de('marco'));
	readonly placa: string = $derived(this.#de('placa') ?? 'placa_de_laton');
	readonly sonido: string = $derived(this.#de('sonido_dial') ?? 'sonido_trinquete');
	readonly terciopelo: string = $derived(this.#de('terciopelo') ?? 'terciopelo_verde');
	readonly portada: string = $derived(this.#de('portada') ?? 'portada_hule_verde');
	readonly anilla: string = $derived(this.#de('anilla') ?? 'anilla_de_hierro');

	/** Los accesorios de Ferro, que se pueden llevar varios a la vez. En un texto: así solo cambia si cambian. */
	readonly #enFerro: string = $derived(
		(this.trastienda?.cosmeticos ?? [])
			.filter((c) => c.puesto && c.cosmetico.categoria === 'ferro')
			.map((c) => c.cosmetico.id)
			.join(' ')
	);
	readonly ferro: readonly string[] = $derived(this.#enFerro ? this.#enFerro.split(' ') : []);

	/** Contraste alto y colores para daltonismo mandan sobre los cosméticos de color (plan 3.11.1). */
	readonly accesible: 'contraste' | 'daltonismo' | undefined = $derived(
		ajustes.resuelto?.contraste === 'alto'
			? 'contraste'
			: (ajustes.resuelto?.daltonismo ?? 'no') !== 'no'
				? 'daltonismo'
				: undefined
	);

	/**
	 * Hay un distrito terminado sin su trofeo. Los premios se reparten con cada acción y con la colección delante: si
	 * se terminó antes de que se descargara, siguen esperando.
	 */
	readonly porRecoger: boolean = $derived(
		!!juego.vista &&
			!!this.trastienda &&
			estanteria(juego.vista, this.trastienda).some(
				({ trofeo, parada }) => !trofeo.tuyo && parada?.estado === 'terminada'
			)
	);

	#de(categoria: CategoriaCosmetico): string | undefined {
		return this.trastienda?.cosmeticos.find((c) => c.puesto && c.cosmetico.categoria === categoria)
			?.cosmetico.id;
	}
}

export const puesto = new LoPuesto();

/** Cómo se pinta un anillo. `talCual`: de su color aunque los ajustes pidan otro, para saber qué se compra. */
export function esmalteDe(id: string, talCual = false): Esmalte {
	if (puesto.accesible && !talCual) return ESMALTE_ACCESIBLE;
	return ESMALTES[id] ?? ESMALTES[ESMALTE_DE_SERIE]!;
}

export function telaDe(id: string, talCual = false): Tela {
	if (puesto.accesible && !talCual) return TELA_ACCESIBLE;
	return TELAS[id] ?? TELAS.panuelo_laton!;
}

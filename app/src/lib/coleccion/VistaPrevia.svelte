<script lang="ts">
	// Cómo queda algo antes de comprarlo o de ponérselo: el dial, el carné o Ferro de verdad, en el modo de color que se
	// está usando y en el otro (plan 4.10.2). Solo cambia el modo del escaparate: `light-dark()` mira el `color-scheme`
	// de donde está. Los sonidos, en vez de verse, se escuchan.
	import type { Snippet } from 'svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pieza from './Pieza.svelte';
	import { INTERFACES } from './piezas.ts';
	import { puesto } from './puesto.svelte.ts';
	import type { SeVe } from './secciones.ts';

	interface Props {
		que: SeVe;
		/** Vacío para «Ninguno». */
		cual: string;
		/** Lo que se ve, para quien no lo ve: «Dial con el esmalte Cobalto». */
		descripcion: string;
		/** Lo que va al lado: el nombre, el precio y los botones. */
		children?: Snippet;
	}

	let { que, cual, descripcion, children }: Props = $props();

	let alReves = $state(false);
	/** Un esmalte de la interfaz se enseña en el modo que cambia: en el otro no se notaría. */
	const cambia = $derived(que === 'esmalte_interfaz' ? INTERFACES[cual]?.cambia : undefined);
	const deDia = $derived((cambia ?? ajustes.resuelto?.tema) === 'dia' ? !alReves : alReves);

	const PRIMERO = { contraste: 'Con contraste alto', daltonismo: 'Con los colores para daltonismo' };
	/** Lo que se ve en su lugar con esos ajustes. Lo que no es de color se queda como está. */
	const EN_SU_LUGAR: Partial<Record<SeVe, string>> = {
		esmalte_dial: 'el dial usa su esmalte de alto contraste',
		panuelo: 'los pañuelos se ven lisos, de color latón',
		placa: 'la placa es siempre la de latón',
		terciopelo: 'el estuche es siempre el verde'
	};
	const aviso = $derived.by(() => {
		if (!puesto.accesible) return undefined;
		// Los colores para daltonismo no tocan las superficies.
		const enSuLugar =
			que === 'esmalte_interfaz' && puesto.accesible === 'contraste'
				? 'la interfaz usa sus propios colores'
				: EN_SU_LUGAR[que];
		return enSuLugar && `${PRIMERO[puesto.accesible]}, ${enSuLugar}.`;
	});

	async function escuchar() {
		if (sonido.silenciado) sonido.alternarSilencio();
		const { escucharDial } = await import('#lib/audio/dial-sonidos.ts');
		await escucharDial(cual);
	}
</script>

<div class="caja">
	<div class={['vista', { ancha: que === 'placa' }]}>
		<div class="cuadro">
			<div class="escaparate" style:color-scheme={deDia ? 'light' : 'dark'}>
				<div class={['pieza', que]} role="img" aria-label="{descripcion}, de {deDia ? 'día' : 'noche'}">
					<Pieza {que} {cual} puesta />
				</div>
			</div>
			{#if que === 'sonido_dial'}
				<button class="boton boton--secundario" onclick={() => void escuchar().catch(console.error)}>
					<Icono nombre="altavoz" tam={20} />Escuchar
				</button>
			{:else}
				<button class="boton boton--texto" onclick={() => (alReves = !alReves)}>
					{deDia ? 'Ver de noche' : 'Ver de día'}
				</button>
			{/if}
		</div>
		<div class="texto">
			{@render children?.()}
			{#if cambia}
				<p class="nota">
					Solo cambia {cambia === 'dia' ? 'el modo de día: de noche' : 'el modo de noche: de día'}, todo sigue como
					siempre.
				</p>
			{/if}
			{#if aviso}<p class="nota"><Icono nombre="contraste" tam={20} />{aviso}</p>{/if}
		</div>
	</div>
</div>

<style>
	.caja {
		container-type: inline-size;
	}
	/* Uno debajo de otro. Quien la usa puede ponerlos al lado: `--columnas: 8rem minmax(0, 1fr)`. */
	.vista {
		display: grid;
		grid-template-columns: var(--columnas, minmax(0, 1fr));
		gap: var(--esp-2) var(--esp-4);
	}
	.cuadro {
		display: grid;
		align-content: start;
		justify-items: center;
		gap: 2px;
		min-width: 0;
	}
	/* Una placa es ancha: en estrecho necesita la fila entera para que se lea el alias, y el texto va debajo. */
	@container (max-width: 30rem) {
		.ancha {
			grid-template-columns: minmax(0, 1fr) auto;
			align-items: start;
		}
		.ancha .cuadro {
			display: contents;
		}
		.ancha .escaparate {
			grid-column: 1 / -1;
		}
		.ancha .texto {
			grid-area: 2 / 1;
		}
		.ancha .cuadro > .boton {
			grid-area: 2 / 2;
		}
	}
	/* Con la letra muy grande, al lado no cabría ni una palabra entera. */
	@container (max-width: 17rem) {
		.vista,
		.ancha {
			grid-template-columns: minmax(0, 1fr);
		}
		.ancha .texto,
		.ancha .cuadro > .boton {
			grid-area: auto;
		}
		.ancha .cuadro > .boton {
			justify-self: center;
		}
	}
	/* Un cuadro con su marco de latón: dentro, la luz es la que se elija. */
	.escaparate {
		display: grid;
		place-items: center;
		width: 100%;
		overflow: hidden;
		padding: var(--hueco-del-marco, var(--esp-4));
		border: 4px solid var(--placa);
		border-radius: var(--radio-ventanilla);
		background: var(--grano), var(--esmalte);
		box-shadow:
			0 0 0 1px var(--placa-canto),
			inset 0 0 0 1px var(--placa-canto),
			inset 0 6px 16px rgb(0 0 0 / 0.3),
			0 4px 0 var(--sombra-chapa);
	}
	/* «Escuchar», entero también debajo del cuadro pequeño del móvil. */
	.cuadro > .boton--secundario {
		margin-top: var(--esp-2);
		padding-inline: var(--esp-2);
		white-space: nowrap;
	}
	.pieza {
		width: min(100%, 14rem);
	}
	.placa {
		width: min(100%, 22rem);
	}
	.portada {
		width: min(76%, 10rem);
	}
	.anilla,
	.sonido_dial,
	.marco {
		width: min(100%, 11rem);
	}
	/* Un retrato de cerca: los hombros llegan hasta el marco. */
	.panuelo {
		width: min(122%, 17rem);
		margin: -6% -11% calc(-1 * var(--hueco-del-marco, var(--esp-4)) - 4%);
		color: var(--texto-tenue);
	}
	.texto {
		display: grid;
		justify-items: start;
		align-content: start;
		gap: var(--esp-2);
		min-width: 0;
	}
	.nota {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-2);
		margin: 0;
		font-size: 1rem;
	}
</style>

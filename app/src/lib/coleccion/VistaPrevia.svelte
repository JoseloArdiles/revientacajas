<script lang="ts">
	// Cómo queda un esmalte o un pañuelo, antes de comprarlo o de ponérselo: el dial de verdad o la silueta de quien
	// juega, en el modo de color que se está usando y en el otro (plan 4.10.2). Solo cambia el modo del escaparate:
	// `light-dark()` mira el `color-scheme` de donde está.
	import type { Snippet } from 'svelte';
	import Dial from '#lib/cerradura/Dial.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Perfil } from '#lib/nucleo/motor.ts';
	import Silueta from '#lib/perfil/Silueta.svelte';
	import type { SeVe } from './genero.ts';
	import { puesto } from './puesto.svelte.ts';

	interface Props {
		que: SeVe;
		cual: string;
		/** Lo que se ve, para quien no lo ve: «Dial con el esmalte Cobalto». */
		descripcion: string;
		silueta?: Perfil['silueta'];
		/** Lo que va al lado: el nombre, el precio y los botones. */
		children?: Snippet;
	}

	let { que, cual, descripcion, silueta, children }: Props = $props();

	/** En reposo, con cuatro opciones, como en casi todas las ruedas. */
	const DIAL = { posiciones: 4, elegida: 1 };

	let alReves = $state(false);
	const deDia = $derived((ajustes.resuelto?.tema === 'dia') !== alReves);

	const PRIMERO = { contraste: 'Con contraste alto', daltonismo: 'Con los colores para daltonismo' };
	const aviso = $derived(
		puesto.accesible &&
			`${PRIMERO[puesto.accesible]}, ${
				que === 'esmalte_dial'
					? 'el dial usa su esmalte de alto contraste'
					: 'los pañuelos se ven lisos, de color latón'
			}.`
	);
</script>

<div class="caja">
	<div class="vista">
		<div class="cuadro">
			<div class="escaparate" style:color-scheme={deDia ? 'light' : 'dark'}>
				<div class={['pieza', que]} role="img" aria-label="{descripcion}, de {deDia ? 'día' : 'noche'}">
					{#if que === 'esmalte_dial'}
						<Dial dial={DIAL} esmalte={cual} />
					{:else}
						<Silueta {silueta} panuelo={cual} tam={null} />
					{/if}
				</div>
			</div>
			<button class="boton boton--texto" onclick={() => (alReves = !alReves)}>
				{deDia ? 'Ver de noche' : 'Ver de día'}
			</button>
		</div>
		<div class="texto">
			{@render children?.()}
			{#if aviso}<p class="aviso"><Icono nombre="contraste" tam={20} />{aviso}</p>{/if}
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
	/* Con la letra muy grande, al lado no cabría ni una palabra entera. */
	@container (max-width: 17rem) {
		.vista {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.cuadro {
		display: grid;
		align-content: start;
		justify-items: center;
		gap: 2px;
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
	.pieza {
		width: min(100%, 14rem);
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
	.aviso {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-2);
		margin: 0;
		font-size: 1rem;
	}
</style>

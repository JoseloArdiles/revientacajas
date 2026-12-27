<script lang="ts">
	// Qué ha pasado con cada chapuza del Palanca: qué prueba la descubre o, si se cuela, cuál es.
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { ChapuzaProbada } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';

	let { chapuzas }: { chapuzas: readonly ChapuzaProbada[] } = $props();
</script>

<ul>
	{#each chapuzas as { nombre, descubierta, por }, i (i)}
		<li class:descubierta>
			<Icono nombre={descubierta ? 'exito' : 'error'} tam={22} />
			<span>
				<Texto texto={nombre} />:
				{#if descubierta}la descubre {#if por}<code translate="no">{por}</code>{:else}tu ensayo{/if}.{:else}<strong
						>no la descubre ninguna prueba</strong
					>.{/if}
			</span>
		</li>
	{/each}
</ul>

<style>
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: var(--esp-2);
	}
	li > :global(svg) {
		flex: none;
		margin-top: 2px;
		color: var(--error);
	}
	.descubierta > :global(svg) {
		color: var(--exito);
	}
	span {
		min-width: 0;
		overflow-wrap: anywhere;
	}
</style>

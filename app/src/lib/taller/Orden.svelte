<script lang="ts">
	// Una orden para la terminal, con su botón de copiar. El juego no la ejecuta: solo la enseña.
	import Icono from '#lib/interfaz/Icono.svelte';

	let { orden, antes }: { orden: string; antes?: string } = $props();

	let dicho = $state('');

	async function copiar() {
		try {
			await navigator.clipboard.writeText(orden);
			dicho = 'Orden copiada.';
		} catch {
			dicho = 'No se ha podido copiar. Puedes seleccionarla y copiarla a mano.';
		}
	}
</script>

<div class="orden">
	<p>{#if antes}{antes} {/if}<code translate="no">{orden}</code></p>
	<button class="boton boton--secundario" onclick={copiar}><Icono nombre="copiar" />Copiar orden</button>
	<p role="status">{dicho}</p>
</div>

<style>
	.orden {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
	}
	p {
		margin: 0;
	}
	code {
		padding: var(--esp-1) var(--esp-2);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		overflow-wrap: anywhere;
	}
</style>

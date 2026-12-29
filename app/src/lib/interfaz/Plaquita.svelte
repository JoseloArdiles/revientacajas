<script lang="ts">
	// Una placa de latón pequeña, para un rótulo que no es un título: la versión del juego, el nombre de una caja.
	import type { Snippet } from 'svelte';
	import Chapa from './Chapa.svelte';

	let { children }: { children: Snippet } = $props();
</script>

<span class="plaquita"><Chapa pequena />{@render children()}</span>

<style>
	.plaquita {
		position: relative;
		isolation: isolate;
		display: inline-block;
		padding: 3px 24px 4px;
		color: var(--sobre-placa);
		font-size: 1rem;
		font-weight: 600;
		line-height: 1.35;
	}
</style>

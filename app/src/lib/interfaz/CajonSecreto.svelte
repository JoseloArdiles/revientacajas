<script lang="ts">
	// El cajón de abajo de la portada: sale al llevar el dial al cero tres veces seguidas. La portada lo descarga
	// entonces, porque casi nadie lo abre.
	import { MODO_CLASICO } from '#lib/enlaces.ts';
	import Dialogo from './Dialogo.svelte';
	import LogoDeTerminal from './LogoDeTerminal.svelte';

	let { abierto = $bindable() }: { abierto: boolean } = $props();
</script>

<Dialogo bind:abierto titulo="De donde viene todo" ancho="largo">
	<p>Tres veces al cero, y se abre el cajón de abajo: así se veía la portada cuando el juego vivía en una terminal.</p>
	<LogoDeTerminal />
	{#snippet botones()}
		<a class="boton boton--secundario" href={MODO_CLASICO} rel="external" target="_blank">Jugar al modo clásico</a>
		<!-- svelte-ignore a11y_autofocus -->
		<button class="boton boton--principal" autofocus onclick={() => (abierto = false)}>Cerrar el cajón</button>
	{/snippet}
</Dialogo>

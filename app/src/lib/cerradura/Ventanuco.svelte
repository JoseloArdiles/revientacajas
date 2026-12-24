<script lang="ts">
	// El ventanuco de la puerta: por ahí mira el Escribano mientras espera la combinación (plan 4.6.1). Es un
	// adorno: lo que tenga que decir lo dice después, en el resultado.
	import Busto from '#lib/personajes/Busto.svelte';
</script>

<div class="ventanuco" aria-hidden="true">
	<div class="hueco">
		<Busto quien="Escribano" cabeza />
		<span class="reja"></span>
	</div>
	<p>El Escribano espera su combinación.</p>
</div>

<style>
	.ventanuco {
		display: flex;
		align-items: center;
		gap: var(--esp-4);
	}
	/* Una abertura en la chapa, con su marco de latón y dos barrotes. */
	.hueco {
		position: relative;
		flex: none;
		overflow: hidden;
		width: 6.5rem;
		height: 4rem;
		border: 3px solid var(--metal);
		border-radius: 8px;
		background: var(--hueco);
		box-shadow:
			0 1px 0 var(--metal-luz),
			0 3px 6px -2px var(--sombra-caida),
			inset 0 6px 10px rgb(0 0 0 / 0.5);
	}
	.hueco :global(svg) {
		position: absolute;
		top: -0.4rem;
		left: 50%;
		width: 5.25rem;
		height: 5.25rem;
		translate: -50% 0;
	}
	.reja {
		position: absolute;
		inset: 0;
		background: linear-gradient(90deg, var(--metal-luz), var(--metal) 40%, var(--metal-sombra)) 22% 0 / 4px 100%
				no-repeat,
			linear-gradient(90deg, var(--metal-luz), var(--metal) 40%, var(--metal-sombra)) 78% 0 / 4px 100% no-repeat;
	}
	p {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>

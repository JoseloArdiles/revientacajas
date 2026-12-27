<script lang="ts">
	// Una tecla de baquelita, o varias que se pulsan a la vez: «Ctrl + Alt + N».
	let { partes }: { partes: readonly string[] } = $props();
</script>

<span
	>{#each partes as parte, i (i)}{#if i > 0}{' + '}{/if}<kbd>{parte}</kbd>{/each}</span
>

<style>
	span {
		white-space: nowrap;
	}
	kbd {
		display: inline-grid;
		place-items: center;
		min-width: 2rem;
		min-height: 2rem;
		padding: 0 0.5rem;
		border-radius: 6px;
		background: linear-gradient(var(--baquelita-luz), var(--baquelita) 30%);
		box-shadow: 0 3px 0 var(--sombra-chapa);
		color: var(--marfil-esfera);
		font-family: var(--fuente-texto);
		font-size: 1rem;
		font-weight: 600;
		line-height: 1.2;
	}
	:global(:root[data-contraste='alto']) kbd {
		border: 2px solid var(--texto);
		background: var(--esmalte);
		color: var(--texto);
		box-shadow: none;
	}
</style>

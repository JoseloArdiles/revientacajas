<script lang="ts">
	// El logo del juego de terminal con el que empezó todo, tal como lo pinta `src/arte.rs`, con su degradado. Sale en la
	// portada al llevar el dial al cero tres veces.
	const PALABRAS = [
		[
			'██████╗ ███████╗██╗   ██╗██╗███████╗███╗   ██╗████████╗ █████╗',
			'██╔══██╗██╔════╝██║   ██║██║██╔════╝████╗  ██║╚══██╔══╝██╔══██╗',
			'██████╔╝█████╗  ██║   ██║██║█████╗  ██╔██╗ ██║   ██║   ███████║',
			'██╔══██╗██╔══╝  ╚██╗ ██╔╝██║██╔══╝  ██║╚██╗██║   ██║   ██╔══██║',
			'██║  ██║███████╗ ╚████╔╝ ██║███████╗██║ ╚████║   ██║   ██║  ██║',
			'╚═╝  ╚═╝╚══════╝  ╚═══╝  ╚═╝╚══════╝╚═╝  ╚═══╝   ╚═╝   ╚═╝  ╚═╝'
		],
		[
			' ██████╗ █████╗      ██╗ █████╗ ███████╗',
			'██╔════╝██╔══██╗     ██║██╔══██╗██╔════╝',
			'██║     ███████║     ██║███████║███████╗',
			'██║     ██╔══██║██   ██║██╔══██║╚════██║',
			'╚██████╗██║  ██║╚█████╔╝██║  ██║███████║',
			' ╚═════╝╚═╝  ╚═╝ ╚════╝ ╚═╝  ╚═╝╚══════╝'
		]
	];
	/** Los colores 220, 214, 208, 202, 196 y 160 de la terminal, de arriba abajo. */
	const DEGRADADO = ['#ffd700', '#ffaf00', '#ff8700', '#ff5f00', '#ff0000', '#d70000'];
</script>

<div role="img" aria-label="Logo en ASCII del juego original de terminal: Revientacajas">
	{#each PALABRAS as filas, i (i)}
		<pre aria-hidden="true">{#each filas as fila, n (n)}<span style:color={DEGRADADO[n]}>{fila}
</span>{/each}</pre>
	{/each}
</div>

<style>
	div {
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: #0c0c0c;
		box-shadow: var(--grabado);
		display: grid;
		justify-content: center;
	}
	/* Una del sistema: las del juego no traen los ladrillos. */
	pre {
		margin: 0;
		font-family: 'Cascadia Mono', Consolas, Menlo, 'DejaVu Sans Mono', monospace;
		font-size: min(0.8rem, calc((100vw - 8.5rem) / 38));
		line-height: 1.15;
	}
</style>

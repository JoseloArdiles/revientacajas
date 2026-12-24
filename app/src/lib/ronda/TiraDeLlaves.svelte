<script lang="ts">
	// Las llaves que se repasan (P17): en el repaso van en el sitio de las ruedas, porque lo que se arregla son
	// ellas. La de ahora se ve marcada; las hechas, con su ✓. Está todo escrito: el dibujo solo acompaña.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { VistaRueda } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';

	let { ruedas, llaves }: { ruedas: VistaRueda[]; llaves: string[] } = $props();

	const COMO: Record<VistaRueda['estado'], string> = {
		PorJugar: 'después',
		EnJuego: 'ahora',
		EnEspera: 'vuelve luego',
		Alineada: 'hecha',
		Fallada: 'otro día'
	};
	const hechas = $derived(ruedas.filter((r) => r.estado === 'Alineada').length);
	const nombre = (id: string | undefined) =>
		juego.indice?.conceptos.find((c) => c.id === id)?.nombre ?? id ?? '';
</script>

<section aria-labelledby="titulo-llaves" data-testid="llaves">
	<h3 id="titulo-llaves">Llaves del repaso: {hechas} de {ruedas.length}</h3>
	<ol>
		{#each ruedas as rueda, i (i)}
			<li class={rueda.estado} aria-current={rueda.estado === 'EnJuego' ? 'step' : undefined}>
				<Icono nombre={rueda.estado === 'Alineada' ? 'exito' : 'llave'} tam={20} />
				<span class="nombre"><Texto texto={nombre(llaves[i])} /></span>
				<span class="como">{COMO[rueda.estado]}</span>
			</li>
		{/each}
	</ol>
</section>

<style>
	h3 {
		margin: 0 0 var(--esp-2);
		font-family: var(--fuente-texto);
		font-size: 1rem;
		font-weight: 600;
	}
	ol {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 4px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-2);
		padding: 4px var(--esp-3);
		border-radius: var(--radio-ficha);
		color: var(--texto-tenue);
		font-size: 1rem;
		line-height: 1.4;
	}
	.nombre {
		overflow-wrap: anywhere;
	}
	li :global(svg) {
		color: var(--borde);
	}
	.EnJuego {
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
		color: var(--texto);
		font-weight: 600;
	}
	.EnJuego :global(svg) {
		color: var(--laton);
	}
	.Alineada :global(svg) {
		color: var(--exito);
	}
</style>

<script lang="ts">
	// Las llaves que se repasan (P17): en el repaso van en el sitio de las ruedas, porque lo que se arregla son
	// ellas. La de ahora se ve marcada; las hechas, con su ✓. Está todo escrito: el dibujo solo acompaña.
	//
	// Cada una se ve como estaba al empezar hasta que se acierta la suya. Entonces se pone al día, y si tenía óxido, se
	// le va con una pasada de lija (plan 3.7.3).
	import { untrack } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Llave from '#lib/interfaz/Llave.svelte';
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

	const comoEstan = () => {
		const todas = juego.motor.llavero();
		return llaves.map((id) => todas.find((ll) => ll.concepto === id));
	};
	const alEmpezar = untrack(comoEstan);
	// El núcleo va por delante de lo que se ve: se miran cuando cambian las ruedas, no cuando cambia la partida.
	const ahora = $derived.by(() => {
		void ruedas;
		return untrack(comoEstan);
	});
	const lijada = (i: number) =>
		ruedas[i]?.estado === 'Alineada' && ahora[i]?.oxido === 'ninguno' ? alEmpezar[i]?.oxido : undefined;
</script>

<section aria-labelledby="titulo-llaves" data-testid="llaves">
	<h3 id="titulo-llaves">Llaves del repaso: {hechas} de {ruedas.length}</h3>
	<ol>
		{#each ruedas as rueda, i (i)}
			{@const hecha = rueda.estado === 'Alineada'}
			{@const llave = (hecha || rueda.estado === 'Fallada' ? ahora : alEmpezar)[i]}
			<li class={rueda.estado} aria-current={rueda.estado === 'EnJuego' ? 'step' : undefined}>
				{#if llave}
					<Llave
						talla={llave.talla}
						dientes={llave.dientes}
						oxido={llave.oxido}
						lijada={lijada(i)}
						tam={24}
						muda
					/>
				{:else}
					<Icono nombre="llave" tam={24} />
				{/if}
				<span class="nombre"><Texto texto={nombre(llaves[i])} /></span>
				<span class="como">{#if hecha}<Icono nombre="exito" tam={20} />{/if}{COMO[rueda.estado]}</span>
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
	.como {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}
	.EnJuego {
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
		color: var(--texto);
		font-weight: 600;
	}
	.como :global(svg) {
		color: var(--exito);
	}
</style>

<script lang="ts">
	// Lo que dice `rustc` del código que se acaba de compilar: cada error, con la ficha del Escribano; cada
	// aviso, con una nota al margen. Equivocarse compilando es el oficio, así que aquí no hay alarmas.
	import { porArticulo } from '#lib/cerradura/articulos.ts';
	import FichaEscribano from '#lib/cerradura/FichaEscribano.svelte';
	import NotaAlMargen from '#lib/cerradura/NotaAlMargen.svelte';
	import type { Diagnostico } from '#lib/taller.ts';
	import { comoError, errores, notas } from './diagnosticos.ts';

	let { diagnosticos }: { diagnosticos: readonly Diagnostico[] } = $props();

	/** Uno arrastra a otros: se arregla el primero y se vuelve a compilar. */
	const A_LA_VEZ = 3;
	const fallos = $derived(errores(diagnosticos));
	const fichas = $derived(porArticulo(fallos.slice(0, A_LA_VEZ)));
	const avisos = $derived(notas(diagnosticos));
</script>

{#if fallos.length > 1}
	<p>Empieza por el primero: al arreglarlo, a veces se van los demás.</p>
{/if}
<div class="lista">
	{#each fichas as suyos, i (i)}
		<FichaEscribano
			errores={suyos.map(comoError)}
			ficha={suyos[0]?.ficha ?? undefined}
			acertado={false}
			desplegado={i === 0}
		/>
	{/each}
	{#if fallos.length > A_LA_VEZ}
		<p>Y {fallos.length - A_LA_VEZ} más, que saldrán si siguen ahí al volver a compilar.</p>
	{/if}
	{#each avisos as d, i (i)}
		<NotaAlMargen aviso={comoError(d)} ficha={d.ficha ?? undefined} />
	{/each}
</div>

<style>
	.lista {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
	}
	p {
		margin: 0 0 var(--esp-3);
	}
</style>

<script lang="ts">
	// Lo que se gana además del botín, igual en el resumen de una caja y en el de una ronda: el oficio, el rango
	// nuevo y las insignias. Las insignias se dan por vistas al enseñarlas aquí.
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Carne from '#lib/expediente/Carne.svelte';
	import Insignia from '#lib/expediente/Insignia.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	/** El oficio que ha dado. Sin él, no se cuenta nada del rango. */
	let { oficio: ganado }: { oficio?: number } = $props();

	const vista = $derived(juego.vista);
	const oficio = $derived(vista?.oficio);
	const trato = $derived(vista?.perfil.trato);

	// Los nombres llegan con la colección, que se descarga aparte; las insignias que se ganan al cargarla se
	// añaden a la lista.
	const nuevas = new SvelteSet<string>();
	$effect(() => {
		const llegan = vista?.insignias_nuevas ?? [];
		if (!juego.conColeccion || llegan.length === 0) return;
		untrack(() => {
			for (const id of llegan) nuevas.add(id);
			void juego.jugar({ tipo: 'VerInsignias' }).catch(console.error);
		});
	});
	const insignias = $derived.by(() => {
		if (nuevas.size === 0) return [];
		return juego.motor.estuche().filter((i) => nuevas.has(i.id));
	});
</script>

{#if ganado && oficio}
	<p>
		Oficio: +{textos.numero(ganado)}.
		<!-- Con un rango nuevo, lo demás lo dice el carné. -->
		{#if juego.rangoNuevo === undefined}{textos.rangoCompleto(oficio, trato)}. {textos.loQueFalta(oficio, trato)}.{/if}
	</p>
{/if}
{#if juego.rangoNuevo !== undefined}
	<p class="nuevo">
		<Icono nombre="insignia" /><span
			><strong>Nuevo rango:</strong> {textos.rango(juego.rangoNuevo, trato)}</span
		>
	</p>
	<div class="carne"><Carne /></div>
{/if}
{#if insignias.length > 0}
	<div class={['insignias', { muchas: insignias.length > 3 }]}>
		{#each insignias as insignia (insignia.id)}
			<p class="nuevo">
				<Insignia {insignia} tam={insignias.length > 3 ? 48 : 60} nueva /><span>
					<strong>Insignia nueva:</strong>
					{#if insignia.texto?.descripcion}
						{textos.frases(insignia.texto.nombre)}
						<Texto texto={insignia.texto.descripcion} />
					{:else}
						{insignia.texto?.nombre ?? 'Insignia secreta'}
					{/if}
				</span>
			</p>
		{/each}
	</div>
{/if}

<style>
	p {
		margin: 0 0 var(--esp-3);
	}
	.nuevo {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow:
			inset 4px 0 0 var(--laton),
			var(--relieve-1);
	}
	.nuevo :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.carne {
		margin-bottom: var(--esp-4);
	}
	.insignias {
		display: grid;
		gap: var(--esp-3);
		margin-bottom: var(--esp-3);
	}
	/* Al llegar muchas de golpe, dos columnas si caben: que lo demás del resumen no se vaya de la pantalla. */
	.muchas {
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
		gap: var(--esp-2);
	}
	.insignias .nuevo {
		margin: 0;
	}
	.muchas .nuevo {
		padding: var(--esp-2) var(--esp-3);
		line-height: 1.4;
		hyphens: manual;
	}
</style>

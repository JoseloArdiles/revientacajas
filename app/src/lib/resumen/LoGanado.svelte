<script lang="ts">
	// Lo que se gana además del botín, igual en el resumen de una caja y en el de una ronda: el oficio, el rango
	// nuevo y las insignias. Las insignias se dan por vistas al enseñarlas aquí.
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { juego } from '#lib/estado/juego.svelte.ts';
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
		Oficio: +{textos.numero(ganado)}. {textos.rango(oficio.rango, trato)}{#if oficio.hasta !== null}: faltan {textos.numero(oficio.hasta - oficio.puntos)} para
			{textos.rango(oficio.rango + 1, trato)}{/if}.
	</p>
{/if}
{#if juego.rangoNuevo !== undefined}
	<p class="nuevo">
		<Icono nombre="insignia" /><span
			><strong>Nuevo rango:</strong> {textos.rango(juego.rangoNuevo, trato)}</span
		>
	</p>
{/if}
{#each insignias as insignia (insignia.id)}
	<p class="nuevo">
		<Icono nombre="insignia" /><span>
			<strong>Insignia nueva:</strong>
			{insignia.texto?.nombre ?? 'Insignia secreta'}{#if insignia.texto?.descripcion}. <Texto
					texto={insignia.texto.descripcion}
				/>{/if}
		</span>
	</p>
{/each}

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
</style>

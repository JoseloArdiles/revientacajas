<script lang="ts">
	// Ferro con lo que lleve puesto en esta partida. Los accesorios van en su propio trozo, que solo se descarga si hay
	// alguno. Mientras llega sale sin ellos y sin hacer el gesto, para no empezarlo dos veces; y si no llega, igual.
	import type { Component, ComponentProps } from 'svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import type FerroVestido from '#lib/coleccion/FerroVestido.svelte';
	import Cangrejo from './Cangrejo.svelte';

	let { celebra = false, ...gesto }: Pick<ComponentProps<typeof Cangrejo>, 'andando' | 'senala' | 'celebra'> = $props();

	let Vestido = $state.raw<Component<ComponentProps<typeof FerroVestido>>>();
	let desnudo = $state(false);

	const porVestir = $derived(puesto.ferro.length > 0 && !desnudo);
	$effect(() => {
		if (!porVestir || Vestido) return;
		import('#lib/coleccion/FerroVestido.svelte').then(
			(m) => (Vestido = m.default),
			() => (desnudo = true)
		);
	});
</script>

{#if porVestir && Vestido}
	<Vestido ids={puesto.ferro} {celebra} {...gesto} />
{:else}
	<Cangrejo celebra={celebra && !porVestir} {...gesto} />
{/if}

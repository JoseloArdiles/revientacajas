<script lang="ts">
	// Ferro con los accesorios que se le han puesto (plan 3.11.2): puede llevar varios a la vez. Es un dibujo: lo que
	// lleva se dice al lado. Va aparte de `Cangrejo.svelte` para que quien no le ha puesto nada no los descargue.
	import type { ComponentProps } from 'svelte';
	import Cangrejo from '#lib/ferro/Cangrejo.svelte';
	import { ACCESORIOS } from './accesorios.ts';

	interface Props extends Pick<ComponentProps<typeof Cangrejo>, 'andando' | 'senala' | 'celebra'> {
		/** Los de la categoría `ferro` del catálogo. */
		ids: readonly string[];
	}

	let { ids, ...gesto }: Props = $props();

	const puestos = $derived(
		Object.entries(ACCESORIOS).flatMap(([id, a]) => (ids.includes(id) ? [{ id, ...a }] : []))
	);
	const deCuerda = $derived(puestos.find((a) => a.cuerda));
	const encima = $derived(puestos.filter((a) => !a.cuerda));
</script>

<!-- Los dibujos salen de una lista fija nuestra. Dentro de un `<g>`: si no, Svelte no sabe que son SVG. -->
<!-- eslint-disable svelte/no-at-html-tags -->
{#snippet llave()}<g data-accesorio={deCuerda?.id}>{@html deCuerda?.dibujo}</g>{/snippet}
{#snippet loPuesto()}{#each encima as { id, dibujo } (id)}<g data-accesorio={id}>{@html dibujo}</g>{/each}{/snippet}

<Cangrejo {...gesto} cuerda={deCuerda && llave} {loPuesto} />

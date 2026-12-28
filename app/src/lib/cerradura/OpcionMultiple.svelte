<script lang="ts">
	// T01, opción múltiple: una pregunta y de 2 a 6 opciones. Con varias buenas, casillas.
	import { contestado, opcionesDadas } from './contestado.ts';
	import Opciones from './Opciones.svelte';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'OpcionMultiple'> = $props();

	let elegidas = $state(opcionesDadas(contestado()().antes));
	const buenas = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta: r }) =>
			r.tipo === 'Opcion' ? [r.indice] : r.tipo === 'Opciones' ? r.indices : []
		)
	);

	/** Pulsar una marca del dial. */
	export function elegir(cual: number) {
		if (!cuerpo.varias) elegidas = [cual];
	}

	$effect(() => {
		const [primera] = elegidas;
		const respuesta =
			primera === undefined
				? undefined
				: cuerpo.varias
					? ({ tipo: 'Opciones', indices: elegidas } as const)
					: ({ tipo: 'Opcion', indice: primera } as const);
		alCambiar({
			respuesta,
			falta: cuerpo.varias ? 'Marca al menos una opción' : 'Elige una opción',
			empezada: elegidas.length > 0,
			// Con casillas no hay una sola a la que apuntar.
			dial: cuerpo.varias
				? undefined
				: { posiciones: cuerpo.opciones.length, elegida: primera }
		});
	});
</script>

{#if cuerpo.varias && !resuelto}<p class="cuantas">Puede haber varias buenas.</p>{/if}
<Opciones
	etiqueta="Tu respuesta"
	grupos={[{ opciones: cuerpo.opciones.map((texto) => ({ texto })) }]}
	varias={cuerpo.varias}
	{elegidas}
	alElegir={(nuevas) => (elegidas = nuevas)}
	{buenas}
/>

<style>
	.cuantas {
		margin: 0 0 var(--esp-2);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>

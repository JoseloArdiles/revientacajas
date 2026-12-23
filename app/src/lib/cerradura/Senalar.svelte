<script lang="ts">
	// T12, señalar en el código. Se contesta en la ventanilla: aquí van la pregunta y lo que se lleva elegido.
	import Texto from '#lib/texto/Texto.svelte';
	import { cuantos, lista } from '#lib/textos.ts';
	import type { PropsDeReto } from './tipos.ts';

	interface Props extends PropsDeReto<'Senalar'> {
		/** Las líneas tocadas en el código. */
		lineas: number[];
	}
	let { cuerpo, resuelto, alCambiar, lineas }: Props = $props();

	const buenas = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta: r }) =>
			r.tipo === 'Lineas' ? r.lineas : []
		)
	);
	const nombre = (cuales: number[]) =>
		`${cuales.length === 1 ? 'la línea' : 'las líneas'} ${lista(cuales.map(String))}`;

	$effect(() => {
		alCambiar({
			respuesta: lineas.length > 0 ? { tipo: 'Lineas', lineas } : undefined,
			falta: cuerpo.varias ? 'Toca en el código las líneas' : 'Toca en el código una línea',
			empezada: lineas.length > 0,
			pideLineas: cuerpo.varias ? 'varias' : 'una'
		});
	});
</script>

<p class="pregunta"><Texto texto={cuerpo.pregunta} /></p>
{#if buenas}
	{#if resuelto?.respuesta}<p>Señalaste {nombre(lineas)}.</p>{/if}
	<p>La respuesta: <strong>{nombre(buenas)}</strong>.</p>
{:else if lineas.length === 0}
	<p class="tenue">Las líneas del código se pueden tocar{cuerpo.varias ? '. Puede haber varias' : ''}.</p>
{:else}
	<p>
		{cuantos(lineas.length, 'línea elegida', 'líneas elegidas')}: <strong>{lista(lineas.map(String))}</strong>
	</p>
{/if}

<style>
	p {
		margin: 0 0 var(--esp-2);
	}
	.pregunta {
		font-weight: 600;
	}
	.tenue {
		color: var(--texto-tenue);
	}
</style>

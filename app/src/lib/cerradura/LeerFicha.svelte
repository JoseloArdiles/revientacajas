<script lang="ts">
	// T11, leer la ficha del Escribano: el mensaje de verdad de `rustc` y unas preguntas sobre él, de una en una.
	// La siguiente sale al contestar la anterior, y las contestadas se pueden cambiar.
	import { preguntaDeFicha } from '#lib/textos.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import MensajeRustc from './MensajeRustc.svelte';
	import Opciones from './Opciones.svelte';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'LeerFicha'> = $props();

	/** Lo elegido en cada pregunta. */
	let elegidas = $state<number[]>([]);
	const total = $derived(cuerpo.preguntas.length);
	const contestadas = $derived(elegidas.length);
	const buenas = $derived.by(() => {
		const buena = resuelto?.explicacion.soluciones[0]?.respuesta;
		return buena?.tipo === 'Preguntas' ? buena.por_pregunta : undefined;
	});

	$effect(() => {
		alCambiar({
			respuesta:
				contestadas === total
					? { tipo: 'Preguntas', por_pregunta: $state.snapshot(elegidas) }
					: undefined,
			falta: total > 1 ? 'Contesta a todas las preguntas' : 'Elige una opción',
			empezada: contestadas > 0
		});
	});
</script>

{#each cuerpo.errores as error, i (i)}
	<MensajeRustc {error} notas={!!resuelto} />
{/each}

{#each cuerpo.preguntas as pregunta, i (i)}
	{#if i <= contestadas || resuelto}
		{@const buena = buenas?.[i]}
		{@const elegida = elegidas[i]}
		{@const frase = preguntaDeFicha(pregunta.pregunta, pregunta.etiqueta)}
		<div class="pregunta">
			<p>
				<strong><Texto texto={frase} /></strong>
				{#if total > 1}<span class="tenue">Pregunta {i + 1} de {total}</span>{/if}
			</p>
			<Opciones
				etiqueta={frase.replaceAll('`', '')}
				grupos={[{ opciones: pregunta.opciones.map((texto) => ({ texto })) }]}
				elegidas={elegida === undefined ? [] : [elegida]}
				alElegir={([cual]) => {
					if (cual !== undefined) elegidas[i] = cual;
				}}
				buenas={buena === undefined ? undefined : [buena]}
				atajos={i === Math.min(contestadas, total - 1)}
			/>
		</div>
	{/if}
{/each}

<style>
	.pregunta {
		margin-top: var(--esp-4);
	}
	p {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 0 var(--esp-4);
		margin: 0 0 var(--esp-2);
	}
	.tenue {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>

<script lang="ts">
	// Un reto fuera de una caja: las preguntas del plan del Jefe y el banco de pruebas. Se corrige igual, pero
	// ni da botín ni enciende alarmas.
	import type { Snippet } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Motor, Respuesta } from '#lib/nucleo/motor.ts';
	import { ponEnsayo } from './ensayo.ts';
	import Mesa from './Mesa.svelte';
	import { relato } from './relato.ts';
	import Resultado from './Resultado.svelte';
	import type { Borrador, Resuelto, VerLamina } from './tipos.ts';

	interface Props {
		id: string;
		/** Baraja las opciones. */
		semilla?: bigint;
		motor?: Motor;
		alContestar?: (bien: boolean) => void;
		/** Debajo del resultado, si hace falta algo más que «Otra vez». */
		seguir?: Snippet;
	}

	let {
		id,
		semilla = BigInt(Math.floor(Math.random() * 2 ** 32)),
		motor = juego.motor,
		alContestar,
		seguir
	}: Props = $props();

	const LIMPIO: Borrador = { falta: '', empezada: false };

	let borrador = $state.raw<Borrador>(LIMPIO);
	let resuelto = $state.raw<Resuelto>();
	let aviso = $state('');
	let vez = $state(0);
	let mesa = $state<Mesa>();

	const reto = $derived(motor.pregunta(id, semilla));
	ponEnsayo(() => !!reto?.ensayo);

	async function otraVez() {
		resuelto = undefined;
		aviso = '';
		borrador = LIMPIO;
		vez += 1;
	}

	async function probar(respuesta: Respuesta | undefined) {
		if (resuelto) return;
		if (!respuesta) {
			aviso = `${borrador.falta} antes de probar.`;
			await mesa?.enfocarLoQueFalta();
			return;
		}
		aviso = '';
		resuelto = { respuesta, explicacion: motor.corregir_pregunta(id, semilla, respuesta) };
		alContestar?.(resuelto.explicacion.veredicto.startsWith('Abierta'));
	}
</script>

<svelte:window
	onkeydown={(e) => {
		if (e.key !== 'Enter' || !(e.ctrlKey || e.metaKey)) return;
		e.preventDefault();
		void probar(borrador.respuesta);
	}}
/>

{#if reto}
	{#key vez}
		<Mesa bind:this={mesa} {reto} {resuelto} bind:borrador resultado={resuelto && elResultado}>
			{#snippet acciones()}
				{#if !resuelto}
					<p class="aviso" role="alert">{aviso}</p>
					<p class="botones">
						<button class="boton boton--principal" onclick={() => void probar(borrador.respuesta)}>
							Probar combinación
						</button>
					</p>
				{/if}
			{/snippet}
		</Mesa>
	{/key}
{:else}
	<p>No hay ningún reto con ese nombre.</p>
{/if}

{#snippet elResultado(verLamina: VerLamina)}
	{#if reto && resuelto}
		{@const vista = motor.vista()}
		<Resultado
			{reto}
			explicacion={resuelto.explicacion}
			respuesta={resuelto.respuesta}
			relato={relato({ ...resuelto, eventos: [], antes: vista, despues: vista, quienVende: 'El Jefe' })}
			{motor}
			{verLamina}
			desplegado
		>
			{@render seguir?.()}
			<button class="boton boton--secundario" onclick={otraVez}>Otra vez</button>
		</Resultado>
	{/if}
{/snippet}

<style>
	.botones {
		margin: var(--esp-4) 0 0;
	}
	.aviso {
		margin: var(--esp-3) 0 0;
		color: var(--error);
		font-weight: 600;
	}
	.aviso:empty {
		margin: 0;
	}
</style>

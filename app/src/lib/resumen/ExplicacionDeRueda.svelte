<script lang="ts">
	// La explicación de una rueda de la caja que se acaba de abrir, para releerla sin volver a jugarla (plan 4.8.1).
	//
	// Es la misma mesa de la cerradura con la solución puesta. No se guarda qué se contestó, así que tampoco se dice, y
	// nada de esto toca la partida. Se descarga aparte, al pedir la primera: la mesa pesa, y casi nadie la abre.
	import { onMount, tick } from 'svelte';
	import Mesa from '#lib/cerradura/Mesa.svelte';
	import { ponEnsayo } from '#lib/cerradura/ensayo.ts';
	import Resultado from '#lib/cerradura/Resultado.svelte';
	import type { Borrador, Resuelto } from '#lib/cerradura/tipos.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { VistaReto } from '#lib/nucleo/motor.ts';

	interface Props {
		reto: string;
		/** De qué llave es: dice de qué parada viene, si hay que descargarla. */
		concepto?: string;
		numero: number;
		alCerrar: () => void;
	}
	let { reto: id, concepto, numero, alCerrar }: Props = $props();

	let borrador = $state<Borrador>({ falta: '', empezada: false });
	let leida = $state.raw<{ reto: VistaReto; resuelto: Resuelto }>();
	let fallo = $state(false);
	let titulo = $state<HTMLElement>();

	function buscar() {
		const reto = juego.motor.pregunta(id, 0n);
		const explicacion = juego.motor.explicar_pregunta(id, 0n);
		return reto && explicacion ? { reto, resuelto: { respuesta: null, explicacion } } : undefined;
	}

	/** Las cajas mezclan ruedas de otras paradas, y tras recargar la página puede faltar la suya. */
	async function traer() {
		fallo = false;
		try {
			const parada = juego.indice?.conceptos.find((c) => c.id === concepto)?.parada;
			for (const todo of [false, true]) {
				leida = buscar();
				if (leida || parada === undefined) break;
				await juego.cargarParada(parada, { todo });
			}
			leida ??= buscar();
			fallo = !leida;
		} catch (e) {
			console.error(e);
			fallo = true;
		}
		// `Resultado` se queda con el foco al salir. Aquí se empieza por arriba, que es de qué rueda se habla.
		await tick();
		titulo?.focus();
		titulo?.scrollIntoView({ block: 'start' });
	}
	// Una vez: quien la usa pone otra para cada rueda.
	onMount(() => void traer());

	ponEnsayo(() => !!leida?.reto.ensayo);
</script>

<section aria-labelledby="titulo-repaso">
	<div class="cabecera">
		<h3 bind:this={titulo} id="titulo-repaso" tabindex="-1">Rueda {numero}, resuelta</h3>
		<button class="boton boton--secundario" onclick={alCerrar}>Cerrar la explicación</button>
	</div>
	{#if leida}
		{@const { reto, resuelto } = leida}
		<Mesa {reto} {resuelto} bind:borrador>
			{#snippet resultado(verLamina)}
				<Resultado
					{reto}
					explicacion={resuelto.explicacion}
					respuesta={null}
					relato={{ titulo: 'Así se abría', tono: 'neutro', frases: [] }}
					motor={juego.motor}
					{verLamina}
				/>
			{/snippet}
		</Mesa>
	{:else if fallo}
		<p role="alert">
			No se ha podido descargar esta rueda.
			<button class="boton boton--secundario" onclick={() => void traer()}>Volver a intentarlo</button>
		</p>
	{:else}
		<p role="status">Cargando la rueda…</p>
	{/if}
</section>

<style>
	section {
		margin-top: var(--esp-4);
		padding-top: var(--esp-4);
		border-top: 1px solid var(--borde);
	}
	.cabecera {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3);
		margin-bottom: var(--esp-3);
	}
	h3 {
		margin: 0;
		scroll-margin-top: var(--esp-4);
		font-size: 1.25rem;
	}
	p {
		margin: 0;
	}
</style>

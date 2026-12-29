<script lang="ts">
	// La terminal del taller: lo que ha escrito el programa y cómo ha acabado. Si espera que se teclee algo, se
	// escribe debajo: el programa se ejecuta otra vez desde el principio con todo lo tecleado hasta entonces.
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import type { Ejecucion } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { comoAcabo } from './textos.ts';

	interface Props {
		ejecucion: Ejecucion;
		ocupado: boolean;
		alEscribir: (linea: string) => void;
	}

	let { ejecucion, ocupado, alEscribir }: Props = $props();

	const id = $props.id();
	let linea = $state('');

	function enviar(e: SubmitEvent) {
		e.preventDefault();
		if (ocupado) return;
		alEscribir(linea);
		linea = '';
	}
</script>

<div class="terminal" role="region" aria-label="Lo que ha escrito el programa">
	<SalidaTerminal salida={{ texto: ejecucion.salida, panico: false }} />
	{#if ejecucion.fin.tipo === 'espera_entrada'}
		<form onsubmit={enviar}>
			<label for={id}>Tu programa espera que escribas algo</label>
			<div>
				<input {id} bind:value={linea} autocomplete="off" autocapitalize="off" spellcheck="false" />
				<button class="boton boton--secundario" type="submit" aria-disabled={ocupado}>Dárselo</button>
			</div>
		</form>
	{:else}
		<p><Texto texto={comoAcabo(ejecucion.fin)} /></p>
	{/if}
	{#if ejecucion.errores && ejecucion.fin.tipo !== 'panico'}
		<h3>Por la salida de errores</h3>
		<SalidaTerminal salida={{ texto: ejecucion.errores, panico: false }} />
	{/if}
</div>

<style>
	.terminal {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-3);
	}
	.terminal > :global(.salida .terminal) {
		max-height: 24rem;
		overflow: auto;
	}
	p {
		margin: 0;
	}
	h3 {
		margin: 0;
		font-size: 1.125rem;
	}
	label {
		display: block;
		margin-bottom: var(--esp-1);
		font-weight: 600;
	}
	form div {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	input {
		flex: 1 1 14rem;
		min-width: 0;
		min-height: var(--zona-pulsable);
		padding: 0 var(--esp-3);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		color: var(--texto);
		font-family: var(--fuente-codigo);
		font-size: 1.125rem;
	}
</style>

<script lang="ts" module>
	import type { Respuesta, VistaCuerpo } from '#lib/nucleo/motor.ts';

	/** ¿Se puede leer aquí? Las líneas y el orden se ven mejor en su sitio, con su marca. */
	export const seDice = (respuesta: Respuesta): boolean =>
		['Opcion', 'Opciones', 'Compila', 'NoCompila', 'Texto', 'Huecos'].includes(respuesta.tipo);
</script>

<script lang="ts">
	// Una respuesta escrita con palabras: «La respuesta» del resultado, y la que se eligió.
	import Texto from '#lib/texto/Texto.svelte';
	import SalidaTerminal from './SalidaTerminal.svelte';

	let { cuerpo, respuesta }: { cuerpo: VistaCuerpo; respuesta: Respuesta } = $props();

	const opciones = $derived.by((): string[] => {
		if (cuerpo.tipo !== 'OpcionMultiple') return [];
		const cuales =
			respuesta.tipo === 'Opcion'
				? [respuesta.indice]
				: respuesta.tipo === 'Opciones'
					? respuesta.indices
					: [];
		return cuales.flatMap((i) => cuerpo.opciones[i] ?? []);
	});
	const salida = $derived.by(() => {
		if (respuesta.tipo === 'Texto') return respuesta;
		if (cuerpo.tipo === 'PredecirSalida' && respuesta.tipo === 'Opcion') {
			return cuerpo.salidas[respuesta.indice];
		}
		if (cuerpo.tipo === 'Compila' && respuesta.tipo === 'Compila') {
			return cuerpo.salidas[respuesta.salida];
		}
		return undefined;
	});
	const motivo = $derived(
		cuerpo.tipo === 'Compila' && respuesta.tipo === 'NoCompila'
			? cuerpo.motivos[respuesta.motivo]
			: undefined
	);
</script>

{#if respuesta.tipo === 'Huecos'}
	{#each respuesta.valores as valor, i (i)}
		<p>
			{respuesta.valores.length > 1 ? `Hueco ${i + 1}: ` : ''}<code translate="no">{valor}</code>
		</p>
	{/each}
{/if}
{#each opciones as opcion (opcion)}
	<p><strong><Texto texto={opcion} /></strong></p>
{/each}
{#if motivo !== undefined}
	<p>
		<strong>No compila</strong>{respuesta.tipo === 'NoCompila' && respuesta.linea
			? `, por la línea ${respuesta.linea}`
			: ''}: <Texto texto={motivo} />
	</p>
{:else if salida}
	<p>
		{#if cuerpo.tipo === 'Compila'}<strong>Sí, compila</strong>, y esto es lo que imprime:{:else}Esto es
			lo que imprime:{/if}
	</p>
	<SalidaTerminal {salida} />
{/if}

<style>
	p {
		margin: 0 0 var(--esp-1);
	}
</style>

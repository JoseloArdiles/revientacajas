<script lang="ts">
	// Lo que imprime el programa y lo que se escribió, lado a lado y línea a línea (T02). Lo distinto va
	// subrayado, y no solo de otro color. La lista de `cargo test`, que es más ancha, va una debajo de otra.
	import type { LineaComparada } from '#lib/nucleo/motor.ts';
	import { compararEnsayo, conEnsayo } from './ensayo.ts';

	interface Props {
		diferencias: LineaComparada[];
		/** Se eligió entre varias opciones: no se escribió nada. */
		elegida?: boolean;
	}

	let { diferencias, elegida = false }: Props = $props();

	const esEnsayo = conEnsayo();
	const LADOS = $derived([
		{
			lado: 'real',
			titulo: esEnsayo() ? 'Lo que dice cargo test' : 'Lo que imprime',
			falta: esEnsayo() ? 'aquí no dice nada' : 'aquí no imprime nada'
		},
		{
			lado: 'escrita',
			titulo: elegida ? 'Lo que elegiste' : 'Lo que escribiste',
			falta: 'te falta esta línea'
		}
	] as const);

	type Trozo = NonNullable<LineaComparada['real']>[number] & { como?: 'ok' | 'FAILED' };
	/** Los trozos de una línea. En los de `cargo test`, además, cómo acaba cada prueba, con su color. */
	const conColor = (trozos: Trozo[]): Trozo[] => (esEnsayo() ? compararEnsayo(trozos) : trozos);
</script>

<div class={['lados', { apilados: esEnsayo() }]}>
	{#each LADOS as { lado, titulo, falta } (lado)}
		<div>
			<h4>{titulo}</h4>
			<ol class="terminal" translate="no">
				{#each diferencias as linea, i (i)}
					{@const trozos = linea[lado]}
					<li>
						{#if trozos}
							{#each conColor(trozos) as { texto, distinto, como }, j (j)}{#if distinto}<mark class={como}
										>{texto}</mark
									>{:else if como}<strong class={como}>{texto}</strong>{:else}{texto}{/if}{/each}
						{:else}<em>({falta})</em>{/if}
					</li>
				{/each}
			</ol>
		</div>
	{/each}
</div>

<style>
	.lados {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
		gap: var(--esp-3);
	}
	.lados.apilados {
		grid-template-columns: 1fr;
	}
	h4 {
		margin: 0 0 var(--esp-1);
		font-family: var(--fuente-texto);
		font-size: 1rem;
	}
	ol {
		min-height: 2.75rem;
		margin: 0;
		padding: var(--esp-2) var(--esp-3);
		list-style: none;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
		line-height: 1.5;
	}
	li {
		min-height: 1.5em;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		hyphens: none;
	}
	mark {
		background: var(--error-fondo);
		color: inherit;
		text-decoration: underline wavy var(--error);
		text-underline-offset: 4px;
	}
	.ok {
		color: var(--exito);
	}
	.FAILED {
		color: var(--error);
	}
	mark:is(.ok, .FAILED) {
		font-weight: 700;
	}
	em {
		color: var(--texto-tenue);
		font-family: var(--fuente-texto);
	}
</style>

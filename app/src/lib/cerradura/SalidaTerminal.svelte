<script lang="ts">
	// Lo que imprime un programa, en una terminal pequeña. Los saltos de línea y los espacios cuentan.
	import type { Salida } from '#lib/nucleo/motor.ts';
	import { conEnsayo, trozosDeEnsayo } from './ensayo.ts';

	let { salida, mostrarEspacios = false }: { salida: Salida; mostrarEspacios?: boolean } = $props();

	const esEnsayo = conEnsayo();
	const texto = $derived.by(() => {
		const sinFinal = salida.texto.replace(/\n$/, '');
		return mostrarEspacios ? sinFinal.replaceAll(' ', '·') : sinFinal;
	});
	/** Lo de `cargo test`, renglón a renglón: lo que no cabe sigue con sangría, y no parece otra prueba. */
	const renglones = $derived(esEnsayo() ? texto.split(/(?<=\n)/) : [texto]);
</script>

<span class="salida">
	{#if texto}<span class="terminal" translate="no"
			>{#each renglones as renglon, r (r)}<span class={{ renglon: esEnsayo() }}
					>{#each trozosDeEnsayo(renglon) as { texto: trozo, como }, i (i)}{#if como}<strong class={como}
								>{trozo}</strong
							>{:else}{trozo}{/if}{/each}</span
				>{/each}</span
		>{:else}<em>{esEnsayo() ? 'No dice nada' : 'No imprime nada'}</em>{/if}
	{#if salida.panico}<em>y se detiene con un error al ejecutar (pánico)</em>{/if}
</span>

<style>
	.salida {
		display: grid;
		gap: var(--esp-1);
	}
	.terminal {
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
		line-height: 1.5;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		hyphens: none;
	}
	.renglon {
		display: block;
		padding-left: 2ch;
		text-indent: -2ch;
	}
	.ok {
		color: var(--exito);
	}
	.FAILED {
		color: var(--error);
	}
</style>

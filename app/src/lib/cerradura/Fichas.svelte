<script lang="ts" module>
	import type { ClaseFicha } from '#lib/nucleo/motor.ts';

	/** Las mismas clases que usan la ventanilla y el editor (`codigo.css`). */
	const CLASES: Partial<Record<ClaseFicha, string>> = {
		PalabraClave: 'cr-clave',
		Macro: 'cr-macro',
		Texto: 'cr-cadena',
		Numero: 'cr-numero',
		Comentario: 'cr-comentario'
	};
</script>

<script lang="ts">
	// Un trozo de código ya separado en fichas por el núcleo, en una línea.
	import '#lib/codigo/codigo.css';
	import type { Ficha } from '#lib/nucleo/motor.ts';

	let { fichas }: { fichas: readonly Ficha[] } = $props();
</script>

<code translate="no"
	>{#each fichas as ficha, i (i)}<span class={CLASES[ficha.clase]}>{ficha.texto}</span>{/each}</code
>

<style>
	code {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		hyphens: none;
	}
</style>

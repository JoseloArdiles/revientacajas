<script lang="ts">
	// T13 «con red»: se escribe el programa entero, sin fichas. No se compila: se compara con los que ya se
	// compilaron. Si no es ninguno de ellos no es un fallo, porque puede que funcione.
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import EditorRust from '#lib/codigo/EditorRust.svelte';
	import ConsejoLector from '#lib/interfaz/ConsejoLector.svelte';
	import { lista } from '#lib/textos.ts';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'Escribir'> = $props();

	const EMPEZADO = 'fn main() {\n    \n}\n';
	const inicial = $derived(cuerpo.plantilla ?? EMPEZADO);
	let escrito = $state<string>();
	const programa = $derived(escrito ?? inicial);
	const empezada = $derived(programa.trim() !== inicial.trim());

	$effect(() => {
		alCambiar({
			respuesta: empezada ? { tipo: 'Programa', texto: programa } : undefined,
			falta: 'Escribe tu programa',
			empezada
		});
	});
</script>

{#if resuelto}
	{#if resuelto.respuesta?.tipo === 'Programa'}
		<h3>Tu programa</h3>
		<!-- El que se probó: mientras se compilaba se podía seguir escribiendo. -->
		<CodigoLeible codigo={resuelto.respuesta.texto} etiqueta="Tu programa" />
	{/if}
{:else}
	{#if cuerpo.nombres.length > 0}
		<p class="tenue">
			{cuerpo.nombres.length === 1 ? 'Usa este nombre' : 'Usa estos nombres'}, tal cual:
			<strong translate="no">{lista(cuerpo.nombres)}</strong>.
		</p>
	{/if}
	<EditorRust
		codigo={inicial}
		etiqueta="Editor: tu programa"
		oncambio={(texto) => (escrito = texto)}
		oncompilar={() => {
			// Lo prueba la cerradura, que oye la misma tecla.
		}}
		alCompilar="prueba la combinación"
	/>
	<ConsejoLector sobre="editor" />
{/if}

<style>
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	.tenue {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>

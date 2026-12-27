<script lang="ts">
	// Pinta un texto del contenido con sus marcas (ver `marcas.ts`). Por defecto, solo lo que cabe en una
	// línea, para meterlo en un `<p>` o en un botón; con `largo`, párrafos, listas y código en bloque.
	//
	// Con `glosario`, cada término lleva su etiqueta con la definición y, detrás, cómo se dice en inglés. No vale dentro de
	// un botón, y no se pone en las preguntas: allí se trata de recordar.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Etiqueta from '#lib/interfaz/Etiqueta.svelte';
	import { enIngles } from './ingles.ts';
	import { bloques, enLinea, type EnLinea } from './marcas.ts';

	interface Props {
		texto: string;
		largo?: boolean;
		glosario?: boolean;
	}

	let { texto, largo = false, glosario = false }: Props = $props();

	const partes = $derived(largo ? bloques(texto) : []);
	const seguido = $derived(largo ? [] : enLinea(texto));
	const originales = $derived(
		glosario && ajustes.valores.terminosIngles
			? enIngles(largo ? partes : seguido, texto, (id) => juego.terminos.get(id)?.original)
			: undefined
	);
</script>

{#snippet pintar(piezas: EnLinea[])}
	{#each piezas as p, i (i)}
		{@const termino = glosario && p.tipo === 'termino' ? juego.terminos.get(p.id) : undefined}
		{@const original = originales?.get(p)}
		{#if termino && p.tipo === 'termino'}<Etiqueta definicion={termino.definicion}>{@render pintar(p.dentro)}</Etiqueta
			>{#if original}{' '}{#if ajustes.valores.lecturaFacil}(en inglés, <span lang="en" translate="no">{original}</span
				>){:else}(<i lang="en" translate="no">{original}</i>){/if}{/if}{:else if p.tipo === 'texto'}{p.texto}{:else if p.tipo === 'codigo'}<code translate="no"
				>{#if p.texto.startsWith('#[')}<span class="junto">#[</span>{p.texto.slice(2)}{:else}{p.texto}{/if}</code
			>{:else if p.tipo === 'fuerte'}<strong>{@render pintar(p.dentro)}</strong
			>{:else if p.tipo === 'enfasis'}<em>{@render pintar(p.dentro)}</em
			>{:else if p.tipo === 'enlace'}<a href={p.destino} rel="external">{@render pintar(p.dentro)}</a
			>{:else}{@render pintar(p.dentro)}{/if}
	{/each}
{/snippet}

{#if largo}
	{#each partes as b, i (i)}
		{#if b.tipo === 'parrafo'}
			<p>{@render pintar(b.dentro)}</p>
		{:else if b.tipo === 'codigo'}
			<!-- Se puede desplazar de lado, así que tiene que poder recibir el foco. -->
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre tabindex="0" role="region" aria-label="Código" translate="no"><code>{b.codigo}</code></pre>
		{:else}
			<svelte:element this={b.ordenada ? 'ol' : 'ul'}>
				{#each b.elementos as elemento, j (j)}<li>{@render pintar(elemento)}</li>{/each}
			</svelte:element>
		{/if}
	{/each}
{:else}
	{@render pintar(seguido)}
{/if}

<style>
	p,
	pre {
		margin: 0 0 var(--esp-3);
	}
	:where(p, pre):last-child {
		margin-bottom: 0;
	}
	/* Si no, el navegador deja la `#` sola al final de un renglón. */
	.junto {
		white-space: nowrap;
	}
	code {
		font-size: 0.94em;
		overflow-wrap: anywhere;
		hyphens: none;
	}
	pre {
		padding: var(--esp-3) var(--esp-4);
		overflow-x: auto;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	pre code {
		overflow-wrap: normal;
	}
	li + li {
		margin-top: var(--esp-1);
	}
</style>

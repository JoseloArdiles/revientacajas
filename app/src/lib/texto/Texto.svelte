<script lang="ts">
	// Pinta un texto del contenido con sus marcas (ver `marcas.ts`). Por defecto, solo lo que cabe en una
	// línea, para meterlo en un `<p>` o en un botón; con `largo`, párrafos, listas y código en bloque.
	import { bloques, enLinea, type EnLinea } from './marcas.ts';

	let { texto, largo = false }: { texto: string; largo?: boolean } = $props();
</script>

{#snippet pintar(piezas: EnLinea[])}
	{#each piezas as p, i (i)}
		{#if p.tipo === 'texto'}{p.texto}{:else if p.tipo === 'codigo'}<code translate="no">{p.texto}</code
			>{:else if p.tipo === 'fuerte'}<strong>{@render pintar(p.dentro)}</strong
			>{:else if p.tipo === 'enfasis'}<em>{@render pintar(p.dentro)}</em
			>{:else if p.tipo === 'enlace'}<a href={p.destino} rel="external">{@render pintar(p.dentro)}</a
			>{:else}{@render pintar(p.dentro)}{/if}
	{/each}
{/snippet}

{#if largo}
	{#each bloques(texto) as b, i (i)}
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
	{@render pintar(enLinea(texto))}
{/if}

<style>
	p,
	pre {
		margin: 0 0 var(--esp-3);
	}
	:where(p, pre):last-child {
		margin-bottom: 0;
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

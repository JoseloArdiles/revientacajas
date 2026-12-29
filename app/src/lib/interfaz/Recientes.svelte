<script lang="ts">
	// Los avisos recientes (P32, plan 4.11.4): los de esta sesión, para que nada dependa de leer un aviso a tiempo.
	import { avisos } from './avisos.svelte.ts';
	import Dialogo from './Dialogo.svelte';
	import { paneles } from './paneles.svelte.ts';

	$effect(() => {
		if (paneles.abierto === 'recientes' && avisos.sinLeer > 0) avisos.leidos();
	});
</script>

<Dialogo
	bind:abierto={
		() => paneles.abierto === 'recientes', (v) => (paneles.abierto = v ? 'recientes' : undefined)
	}
	titulo="Avisos recientes"
>
	{#if avisos.recientes.length === 0}
		<p>No hay avisos recientes.</p>
	{:else}
		<ul>
			{#each avisos.recientes as { id, titulo, texto, accion } (id)}
				<li>
					<strong>{titulo}</strong>
					{#if texto}<span>{texto}</span>{/if}
					{#if accion}
						<button
							class="boton boton--texto"
							onclick={() => {
								paneles.abierto = undefined;
								accion.hacer();
							}}
						>
							{accion.texto}
						</button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
	{#snippet botones()}
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (paneles.abierto = undefined)}>
			Cerrar
		</button>
	{/snippet}
</Dialogo>

<style>
	p {
		margin: 0;
	}
	ul {
		display: grid;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		justify-items: start;
	}
	li + li {
		padding-top: var(--esp-3);
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	span {
		color: var(--texto-tenue);
	}
</style>

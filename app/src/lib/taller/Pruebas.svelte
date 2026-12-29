<script lang="ts">
	// El ensayo: las pruebas que se han pasado, una por línea. Las que fallan van primero y dicen por qué.
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { PropiaHecha, PruebaHecha } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { enOrden, pasa, salidasDe } from './textos.ts';

	interface Props {
		pruebas?: readonly PruebaHecha[];
		/** Las `#[test]` que ha escrito quien juega. */
		propias?: readonly PropiaHecha[];
	}

	let { pruebas = [], propias = [] }: Props = $props();

	const lineas = $derived(
		[
			...enOrden(pruebas).map(({ prueba: p, repetida }) => ({
				nombre: p.nombre,
				codigo: false,
				bien: pasa(p),
				dice: repetida ? 'Por lo mismo.' : p.explicacion,
				salidas: repetida ? [] : salidasDe(p)
			})),
			...propias.map((p) => ({
				nombre: p.prueba.nombre,
				codigo: true,
				bien: pasa(p),
				dice: p.explicacion,
				salidas: []
			}))
		].toSorted((a, b) => Number(a.bien) - Number(b.bien))
	);
</script>

<ul>
	{#each lineas as { nombre, codigo, bien, dice, salidas }, i (i)}
		<li class:bien>
			<Icono nombre={bien ? 'exito' : 'error'} tam={22} />
			<div>
				<p>
					{#if codigo}<code translate="no">{nombre}</code>{:else}<strong><Texto texto={nombre} /></strong>{/if}{bien
						? ': pasa'
						: ': no pasa'}
				</p>
				{#if !bien}<p class="dice"><Texto texto={dice} /></p>{/if}
				{#if salidas.length > 0}
					<dl>
						{#each salidas as { titulo, texto } (titulo)}
							<div>
								<dt>{titulo}</dt>
								<dd><SalidaTerminal salida={{ texto, panico: false }} /></dd>
							</div>
						{/each}
					</dl>
				{/if}
			</div>
		</li>
	{/each}
</ul>

<style>
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: var(--esp-3);
		max-width: none;
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	li > :global(svg) {
		flex: none;
		margin-top: 2px;
		color: var(--error);
	}
	.bien > :global(svg) {
		color: var(--exito);
	}
	div {
		min-width: 0;
	}
	li > div {
		flex: 1;
	}
	p,
	dd {
		margin: 0;
	}
	dl {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
		gap: var(--esp-2) var(--esp-3);
		margin: var(--esp-2) 0 var(--esp-1);
	}
	dt {
		margin-bottom: var(--esp-1);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.dice {
		overflow-wrap: anywhere;
	}
</style>

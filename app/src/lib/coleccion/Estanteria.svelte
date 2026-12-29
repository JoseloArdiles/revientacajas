<script lang="ts">
	// La estantería de la trastienda (plan 4.10.1): un trofeo por distrito y el del Banco. Donde falta, el cerco que deja
	// el polvo y lo que hay que terminar para llenarlo.
	import Plaquita from '#lib/interfaz/Plaquita.svelte';
	import type { Sitio } from './genero.ts';
	import './madera.css';
	import Reloj from './Reloj.svelte';
	import Trofeo from './Trofeo.svelte';

	let { sitios }: { sitios: readonly Sitio[] } = $props();

	const conseguidos = $derived(sitios.filter(({ trofeo }) => trofeo.tuyo).length);
</script>

<section class="estanteria" aria-labelledby="titulo-trofeos">
	<div class="cabeza">
		<h2 id="titulo-trofeos"><Plaquita>Trofeos</Plaquita></h2>
		<p class="papel">
			{conseguidos} de {sitios.length}. Cada distrito que termines deja aquí el suyo.
		</p>
	</div>
	<div class="reloj"><Reloj /></div>
	<ul>
		{#each sitios as { trofeo, parada } (trofeo.cosmetico.id)}
			<li>
				{#if trofeo.tuyo}
					<div class="trofeo"><Trofeo cual={trofeo.cosmetico.id} /></div>
					<p class="papel"><strong>{trofeo.cosmetico.nombre}</strong>{parada?.nombre ?? ''}</p>
				{:else}
					<div class="trofeo hueco" aria-hidden="true"></div>
					<p class="papel"><strong>Un sitio libre</strong>Termina «{parada?.nombre}» para llenarlo.</p>
				{/if}
			</li>
		{/each}
	</ul>
</section>

<style>
	h2,
	p {
		margin: 0;
	}
	.papel {
		padding: 6px 12px;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow:
			0 2px 0 rgb(0 0 0 / 0.34),
			0 8px 12px -8px rgb(0 0 0 / 0.6);
		font-size: 1rem;
		line-height: 1.35;
	}
	/* El mueble: el fondo de tablas dentro de su marco, y un estante grueso por cada fila de trofeos. */
	.estanteria {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: start;
		gap: 0 var(--esp-5);
		padding: var(--esp-5);
		border-radius: 6px;
		background: linear-gradient(rgb(0 0 0 / 0.42), transparent 4.5rem), var(--tablas), var(--madera);
		box-shadow:
			inset 0 0 0 8px var(--madera),
			inset 0 0 0 9px var(--madera-luz),
			inset 0 0 0 11px var(--madera-sombra),
			inset 0 14px 18px rgb(0 0 0 / 0.45),
			var(--relieve-1);
	}
	.cabeza {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
	}
	.cabeza h2 {
		font-size: 1.25rem;
	}
	.reloj {
		grid-column: 2;
		grid-row: 1 / span 2;
		width: 7.5rem;
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(9.5rem, 100%), 1fr));
		row-gap: var(--esp-4);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	/* Cada trofeo trae su trozo de tabla: en fila, es un solo estante. */
	li {
		display: grid;
		grid-template-rows: auto 1fr;
		justify-items: center;
		text-align: center;
	}
	.trofeo {
		display: grid;
		justify-items: center;
		align-content: end;
		width: 100%;
		height: 9.25rem;
		padding-bottom: 1rem;
		background: var(--canto-de-madera) 0 100% / 100% 1.125rem no-repeat;
	}
	.trofeo > :global(svg) {
		width: 7.5rem;
	}
	/* Donde no hay nada, el cerco que deja el polvo. */
	.hueco::after {
		content: '';
		width: 5.5rem;
		height: 0.75rem;
		margin-bottom: 2px;
		border: 2px dashed rgb(255 255 255 / 0.4);
		border-radius: 50%;
	}
	li .papel {
		margin: -5px var(--esp-2) 0;
	}
	li strong {
		display: block;
	}
	@media (max-width: 599px) {
		.estanteria {
			grid-template-columns: minmax(0, 1fr);
			padding: var(--esp-4);
		}
		.reloj {
			display: none;
		}
	}
</style>

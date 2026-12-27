<script lang="ts">
	// Los carteles que llevan de una sección a otra, en el mercado y en la trastienda. Son enlaces, como los separadores
	// del expediente, pero todos a la vista: con ocho, una fila que se desplaza de lado escondería la mitad. En el móvil
	// van de cuatro en cuatro, y con la letra grande, los que quepan.
	import { CARTELES, type NombreCartel } from './carteles.ts';

	interface Props {
		/** Para el lector de pantalla: «El género». */
		nombre: string;
		partes: readonly { ruta: string; nombre: string; dibujo: NombreCartel }[];
		actual: string;
	}

	let { nombre, partes, actual }: Props = $props();
</script>

<!-- Pasar de uno a otro no es cambiar de pantalla: ni el foco ni la página se mueven. -->
<nav aria-label={nombre} data-sveltekit-keepfocus data-sveltekit-noscroll data-sveltekit-replacestate>
	<ul>
		{#each partes as { ruta, nombre, dibujo } (ruta)}
			<li>
				<a href={ruta} aria-current={ruta === actual ? 'page' : undefined}>
					<!-- Los dibujos salen de una lista fija nuestra. -->
					<!-- eslint-disable-next-line svelte/no-at-html-tags -->
					<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false">{@html CARTELES[dibujo]}</svg>
					{nombre}
				</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(5.25rem, 100%), 1fr));
		gap: var(--esp-1);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	a {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: 2px;
		height: 100%;
		min-height: max(var(--zona-pulsable), 3.75rem);
		padding: 6px 2px;
		border-radius: var(--radio-boton);
		background: var(--grano), var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto-tenue);
		font-size: 0.9375rem;
		line-height: 1.2;
		text-align: center;
		text-decoration: none;
		hyphens: manual;
	}
	a:hover {
		color: var(--texto);
		text-decoration: underline;
		text-underline-offset: 4px;
	}
	svg {
		width: 1.625rem;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.6;
		stroke-linejoin: round;
	}
	/* El elegido no se distingue solo por el color: va en negrita y con su filo entero. */
	a[aria-current] {
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
		color: var(--texto);
		font-weight: 700;
	}
	a[aria-current] svg {
		color: var(--laton);
	}
	@media (forced-colors: active) {
		a {
			border: 1px solid;
		}
		a[aria-current] {
			outline: 3px solid Highlight;
			outline-offset: -4px;
		}
	}
</style>

<script lang="ts">
	// Los separadores de un archivador (CMP-12): el elegido comparte superficie con lo que hay debajo, lleva su
	// raya de latón y va en negrita. Cada uno es una dirección, así que son enlaces y no pestañas ARIA: se
	// pueden abrir aparte, y «atrás» vuelve al anterior.
	interface Props {
		/** Para el lector de pantalla: «Expediente». */
		nombre: string;
		partes: { ruta: string; nombre: string }[];
		actual: string;
	}
	let { nombre, partes, actual }: Props = $props();

	let lista: HTMLUListElement;
	// Si no caben, se desplazan de lado: el elegido, siempre a la vista.
	$effect(() => {
		void actual;
		const elegido = lista.querySelector<HTMLElement>('[aria-current]');
		if (elegido) lista.scrollLeft = elegido.offsetLeft - lista.clientWidth / 2 + elegido.offsetWidth / 2;
	});
</script>

<nav aria-label={nombre}>
	<ul bind:this={lista}>
		{#each partes as parte (parte.ruta)}
			<li>
				<a href={parte.ruta} aria-current={parte.ruta === actual ? 'page' : undefined}>{parte.nombre}</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	nav {
		padding: var(--esp-4) var(--esp-5) 0;
		border-bottom: 1px solid var(--borde);
	}
	ul {
		position: relative;
		display: flex;
		gap: 4px;
		margin: 0;
		padding: 4px 4px 0;
		overflow-x: auto;
		list-style: none;
	}
	li {
		flex: none;
	}
	a {
		display: flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		padding: 6px var(--esp-4);
		border-radius: 8px 8px 0 0;
		color: var(--texto-tenue);
		text-decoration: none;
	}
	a:hover {
		color: var(--texto);
		text-decoration: underline;
		text-underline-offset: 5px;
	}
	a[aria-current] {
		border: var(--borde-elegido, 0);
		background: var(--esmalte-alto);
		box-shadow: inset 0 3px 0 var(--laton);
		color: var(--texto);
		font-weight: 600;
	}
	a:focus-visible {
		outline-offset: -3px;
	}
	@media (max-width: 599px) {
		nav {
			padding: var(--esp-3) var(--esp-3) 0;
		}
	}
</style>

<script lang="ts">
	// La pieza que hace sonar el dial, para verla en el puesto. Es un dibujo: su nombre va siempre al lado.
	import '#lib/caja/materiales.css';
	import { MECANISMOS } from './mecanismos.ts';

	let { id }: { id: string } = $props();
</script>

<svg viewBox="0 0 100 100" aria-hidden="true" focusable="false">
	<!-- Los dibujos salen de una lista fija nuestra. -->
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{@html MECANISMOS[id] ?? ''}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		filter: drop-shadow(0 3px 3px rgb(0 0 0 / 0.4));
	}
</style>

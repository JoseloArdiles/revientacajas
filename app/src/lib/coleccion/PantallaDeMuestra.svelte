<script lang="ts">
	// Una pantalla del juego en pequeño, para ver un esmalte de la interfaz sin ponérselo: su barra, un panel y la
	// ventanilla del código. Solo cambian las superficies; lo que se escribe encima, no (plan 3.11.3).
	import { INTERFACES, INTERFAZ_DE_SERIE } from './piezas.ts';

	interface Props {
		id: string;
		/** De día o de noche, según lo que cambie: en el otro modo todas las muestras serían iguales. */
		enSuModo?: boolean;
	}

	let { id, enSuModo = false }: Props = $props();

	const interfaz = $derived(INTERFACES[id]);
	const superficies = $derived((interfaz ?? INTERFAZ_DE_SERIE).superficies);
	const modo = $derived(enSuModo && interfaz ? (interfaz.cambia === 'dia' ? 'light' : 'dark') : undefined);
	/** Las líneas del programa: dónde empiezan y cuánto miden. */
	const CODIGO = [
		[0, 34],
		[5, 26],
		[5, 41],
		[10, 22],
		[0, 6]
	] as const;
</script>

<svg
	viewBox="0 0 120 84"
	style:color-scheme={modo}
	style:--esmalte={superficies[0]}
	style:--esmalte-alto={superficies[1]}
	style:--pizarra={superficies[2]}
	style:--papel={superficies[3]}
	aria-hidden="true"
	focusable="false"
>
	<rect class="borde" x="1" y="1" width="118" height="82" rx="6" />
	<rect x="3" y="3" width="114" height="78" rx="4" fill="var(--esmalte)" />
	<rect x="7" y="7" width="38" height="9" rx="1.5" fill="var(--placa)" /><rect x="12" y="10.5" width="28" height="2" rx="1" fill="var(--sobre-placa)" />
	<rect x="98" y="8" width="15" height="7" rx="1.5" fill="var(--pizarra)" /><circle cx="102.5" cy="11.5" r="1.7" fill="var(--laton)" />
	<rect x="7" y="20" width="64" height="57" rx="3" fill="var(--esmalte-alto)" />
	<rect x="11" y="24" width="56" height="34" rx="2" fill="var(--pizarra)" stroke="var(--borde)" stroke-width=".5" />
	{#each CODIGO as [x, ancho], i (i)}
		<rect x={15 + x} y={28 + i * 5.6} width={ancho} height="2" rx="1" fill={i === 1 ? 'var(--codigo-comentario)' : 'var(--texto)'} />
	{/each}
	<rect x="11" y="63" width="27" height="9" rx="2" fill="var(--laton)" /><rect x="16" y="66.5" width="17" height="2" rx="1" fill="var(--sobre-laton)" />
	<rect x="42" y="63" width="25" height="9" rx="2" fill="none" stroke="var(--borde)" /><rect x="47" y="66.5" width="15" height="2" rx="1" fill="var(--texto)" />
	<rect x="75" y="20" width="38" height="33" rx="2" fill="var(--papel)" stroke="var(--borde)" stroke-width=".5" /><path d="M75 21h38" stroke="var(--laton)" stroke-width="2" />
	{#each [27, 32.5, 38, 43.5] as y, i (y)}
		<rect x="79" {y} width={[30, 27, 30, 18][i]} height="2" rx="1" fill={i === 0 ? 'var(--texto)' : 'var(--texto-tenue)'} />
	{/each}
	<circle cx="80" cy="64" r="3.5" fill="none" stroke="var(--exito)" stroke-width="1.5" /><path d="m78.5 64 1.2 1.3 2-2.5" fill="none" stroke="var(--exito)" /><rect x="87" y="63" width="22" height="2" rx="1" fill="var(--exito)" />
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		filter: drop-shadow(0 3px 3px rgb(0 0 0 / 0.4));
	}
	.borde {
		fill: var(--placa-canto);
		stroke: var(--placa);
		stroke-width: 1.5;
	}
</style>

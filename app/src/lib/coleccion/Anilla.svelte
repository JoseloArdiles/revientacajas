<script lang="ts">
	// Una anilla del llavero (plan 3.11.2): el aro del que cuelgan las llaves. Es un dibujo: su nombre va al lado.
	import '#lib/caja/materiales.css';
	import { ANILLA_DE_SERIE, ANILLAS, CENTRO, RADIO } from './anillas.ts';

	interface Props {
		id: string;
		/**
		 * Solo estos trozos del aro, en grados y contando desde la derecha: es lo que pasa por delante de la cabeza de
		 * cada llave. El resto del aro va por detrás de ellas.
		 */
		tramos?: readonly [desde: number, hasta: number][];
	}

	let { id: cual, tramos }: Props = $props();

	const id = $props.id();
	const anilla = $derived(ANILLAS[cual] ?? ANILLAS[ANILLA_DE_SERIE]!);

	const en = (grados: number) => {
		const a = (grados * Math.PI) / 180;
		return `${(CENTRO + 90 * Math.cos(a)).toFixed(2)} ${(CENTRO + 90 * Math.sin(a)).toFixed(2)}`;
	};
	const porciones = $derived(tramos?.map(([a, b]) => `M${CENTRO} ${CENTRO}L${en(a)} ${en(b)}Z`).join(''));
</script>

<svg viewBox="0 0 120 120" aria-hidden="true" focusable="false" data-anilla={cual}>
	<defs>
		<linearGradient id="{id}-metal" gradientUnits="userSpaceOnUse" x1="20" y1="14" x2="98" y2="106">
			<stop offset="0" stop-color={anilla.metal[0]} />
			<stop offset=".34" stop-color={anilla.metal[1]} />
			<stop offset=".62" stop-color={anilla.metal[2]} />
			<stop offset=".8" stop-color={anilla.metal[1]} />
			<stop offset="1" stop-color={anilla.metal[2]} />
		</linearGradient>
		{#if porciones !== undefined}<clipPath id="{id}-tramos"><path d={porciones} /></clipPath>{/if}
	</defs>
	<g clip-path={porciones === undefined ? undefined : `url(#${id}-tramos)`}>
		{#if anilla.grosor}
			<circle class="contorno" cx={CENTRO} cy={CENTRO} r={RADIO} stroke-width={anilla.grosor + 2.6} />
			<circle cx={CENTRO} cy={CENTRO} r={RADIO} stroke="url(#{id}-metal)" stroke-width={anilla.grosor} />
		{/if}
		<!-- Los dibujos salen de una lista fija nuestra. -->
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		{@html anilla.dibujo(`url(#${id}-metal)`)}
	</g>
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
		--contorno: #17110a;
	}
	circle {
		fill: none;
	}
	.contorno {
		stroke: var(--contorno);
	}
</style>

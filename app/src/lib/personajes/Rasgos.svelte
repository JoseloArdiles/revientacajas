<script lang="ts">
	// Las cejas, los ojos, la nariz y la boca de un busto, según el gesto. Va dentro de un `<svg>`.
	import { BOCA, CEJA, CEJA_ALZADA, OJO, type Gesto } from './gestos.ts';

	interface Props {
		gesto: Gesto;
		/** El centro de la cara, a la altura de los ojos. */
		x?: number;
		y?: number;
		/** De los ojos al centro. */
		abre?: number;
		/** De los ojos a la boca. */
		boca?: number;
		ceja: string;
		grosor?: number;
		iris?: string;
		/** Hacia dónde mira, si no es hacia donde manda el gesto. */
		mira?: { x: number; y: number };
		/** El ojo que no se ve, porque lleva algo encima. */
		tapado?: 'izquierdo' | 'derecho';
		sinBoca?: boolean;
	}

	let {
		gesto,
		x = 100,
		y = 96,
		abre = 16,
		boca = 34,
		ceja,
		grosor = 4,
		iris = '#2B2118',
		mira,
		tapado,
		sinBoca = false
	}: Props = $props();

	const ojo = $derived({ ...OJO[gesto], ...mira });
	const LADOS = [
		['izquierdo', -1],
		['derecho', 1]
	] as const;
</script>

<g transform="translate({x} {y})" stroke-linecap="round" stroke-linejoin="round">
	{#each LADOS as [lado, signo] (lado)}
		{#if lado !== tapado}
			<g transform="translate({signo * abre} 0)">
				{#if ojo.alto > 0}
					<ellipse rx="7.6" ry={ojo.alto} fill="#FBF6E9" />
					<circle cx={ojo.x} cy={ojo.y} r={Math.min(3.7, ojo.alto)} fill={iris} />
					<circle cx={ojo.x + 1.3} cy={ojo.y - 1.4} r="1.1" fill="#fff" />
					<path
						d="M-8.4 {1 - ojo.alto * 0.35}Q0 {-ojo.alto * 1.55} 8.4 {1 - ojo.alto * 0.35}"
						class="linea fina"
					/>
				{:else}
					<path d="M-8 2Q0-8 8 2" class="linea" />
				{/if}
			</g>
		{/if}
		<path
			transform="translate({signo * abre} 0) scale({-signo} 1)"
			d={gesto === 'pensativo' && signo === 1 ? CEJA_ALZADA : CEJA[gesto]}
			fill="none"
			stroke={ceja}
			stroke-width={grosor}
		/>
	{/each}
	<path d="M1 4Q8 17-4 18" class="linea fina" />
	{#if !sinBoca}
		<path
			transform="translate(0 {boca})"
			d={BOCA[gesto]}
			class="linea"
			style:fill={BOCA[gesto].endsWith('Z') ? '#5B1F22' : 'none'}
		/>
	{/if}
</g>

<style>
	.linea {
		fill: none;
		stroke: #0c1f1a;
		stroke-width: 2.6;
	}
	.fina {
		stroke-width: 2.1;
	}
</style>

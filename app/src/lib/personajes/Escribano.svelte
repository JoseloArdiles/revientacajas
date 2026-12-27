<script lang="ts" module>
	/** Lo que hace con el papel que se le ha pasado. */
	export type Postura = 'leyendo' | 'aprobando' | 'rechazando';
</script>

<script lang="ts">
	// El Escribano, en su ventanuco, con el papel que se le ha pasado (ART-P04, plan 5.6.2). Tiene tres posturas: lo lee con
	// la pluma en la mano, lo sella o lo devuelve. Lo que ha decidido se ve en el papel sin mirar el color: un sello redondo
	// con su visto o una cruz de lado a lado.
	//
	// Es un adorno: el resultado se dice siempre en texto.
	import CabezaDelEscribano from './CabezaDelEscribano.svelte';
	import './retrato.css';

	let { postura }: { postura: Postura } = $props();

	const GESTO = { leyendo: 'neutral', aprobando: 'contento', rechazando: 'serio' } as const;
</script>

{#snippet manga(d: string)}
	<path class="g" {d} stroke="#0C1F1A" stroke-width="15" />
	<path class="g" {d} stroke="#C08F2E" stroke-width="10" />
{/snippet}

<svg class="retrato" viewBox="0 0 200 198" aria-hidden="true" focusable="false">
	<path class="t" fill="#D9A93F" d="M12 176V84C12 34 50 6 100 6S188 34 188 84V176Z" />
	<path class="t" fill="#0F2722" d="M25 176V86C25 44 58 19 100 19S175 44 175 86V176Z" />
	<g transform={postura === 'leyendo' ? 'translate(0 2) rotate(4 100 150)' : 'translate(0 -8)'}>
		<path class="t" fill="#C08F2E" d="M46 200C54 192 66 187 82 182H118C134 187 146 192 154 200Z" />
		<CabezaDelEscribano gesto={GESTO[postura]} mira={postura === 'leyendo' ? { x: -1.5, y: 3 } : undefined} />
	</g>

	<!-- La repisa, y el papel encima. -->
	{#if postura === 'leyendo'}
		<path class="t" fill="#C08F2E" d="M4 176H196V196H4Z" />
		<path class="t" fill="#F6EFDD" d="M44 142 118 136 126 184 36 190Z" />
		<path class="l fina" d="M54 151 108 147M52 160 110 156M50 169 96 166M48 178 84 176" />
		{@render manga('M176 190C178 174 170 164 156 160')}
		<circle class="t" cx="150" cy="158" r="10" fill="#D9A93F" />
		<path class="g" d="M118 176 146 154" stroke="#0C1F1A" stroke-width="6" />
		<path class="g" d="M118 176 146 154" stroke="#D9A93F" stroke-width="2.6" />
		<path class="t" fill="#F6EFDD" d="M142 160C148 134 166 118 190 116 188 138 174 156 150 164Z" />
		<path class="l fina" d="M146 160Q162 138 182 122" />
	{:else if postura === 'aprobando'}
		<path class="t" fill="#C08F2E" d="M4 176H196V196H4Z" />
		<path class="t" fill="#F6EFDD" d="M26 146 104 140 112 184 18 190Z" />
		<path class="l fina" d="M36 155 60 153M34 164 56 162M32 173 54 171M31 181 52 180" />
		<!-- Ya está sellado: el tampón sube. -->
		<g transform="translate(83 163) rotate(-6)">
			<circle r="17" fill="none" stroke="#1F6B4C" stroke-width="3.4" />
			<path class="g" d="M-8 0-2 7 9-7" stroke="#1F6B4C" stroke-width="4.6" />
		</g>
		{@render manga('M178 190C184 164 176 142 160 132')}
		<g transform="translate(142 122) rotate(-14)">
			<path class="t" fill="#8B2A36" d="M-19 14H19V24H-19Z" />
			<path class="t" fill="#5A3A22" d="M-6 14C-4 4-10-2-10-10A10 10 0 0 1 10-10C10-2 4 4 6 14Z" />
		</g>
		<circle class="t" cx="153" cy="124" r="10.5" fill="#D9A93F" />
	{:else}
		<path class="t" fill="#C08F2E" d="M4 176H196V196H4Z" />
		<!-- El papel vuelve por donde ha venido, por encima de la repisa. -->
		<g transform="rotate(7 80 170)">
			<path class="t" fill="#F6EFDD" d="M38 144H122V197H38Z" />
			<path class="l fina" d="M48 153H112M48 163H112M48 173H112M48 183H92" />
			<path class="g" d="M50 150 110 190M110 150 50 190" stroke="#A8323F" stroke-width="5.5" />
		</g>
		{@render manga('M20 190C14 178 18 168 30 164')}
		<circle class="t" cx="37" cy="164" r="10" fill="#D9A93F" />
		<!-- Y la otra mano, levantada: así no pasa. -->
		{@render manga('M182 190C188 168 182 150 170 138')}
		<path class="t" fill="#D9A93F" d="M156 136C150 128 150 118 152 112L150 98C150 92 157 92 158 98L159 90C159 84 166 84 167 90L168 93C169 87 176 88 176 94L176 100C178 96 184 98 183 104L180 126C178 138 162 144 156 136Z" />
		<path class="l fina" d="M158 98V112M167 93V111M176 98 175 113" />
	{/if}
</svg>

<style>
	.fina {
		stroke-width: 1.6;
	}
</style>

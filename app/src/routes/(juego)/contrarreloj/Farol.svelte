<script lang="ts">
	// El farol del sereno: dentro hay una vela que se va gastando, así que lo que queda se ve también en su altura, no solo
	// en la luz. Es solo dibujo: el tiempo está escrito al lado.
	//
	// Con «Completas» baja de seguido, muy despacio. Con menos movimiento, cambia de golpe y cada cinco segundos.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';

	interface Props {
		/** Los segundos que quedan y los que dura la rueda. */
		quedan: number;
		dura: number;
	}
	let { quedan, dura }: Props = $props();

	const id = $props.id();
	const ESCALON = 5;
	const luz = $derived.by(() => {
		if (dura <= 0) return 0;
		const seguido = ajustes.resuelto?.movimiento === 'completo';
		return Math.min(1, (seguido ? quedan : Math.ceil(quedan / ESCALON) * ESCALON) / dura);
	});
</script>

<svg viewBox="0 0 96 136" class={{ apagado: luz === 0 }} style:--luz={luz} aria-hidden="true" focusable="false">
	<defs>
		<radialGradient id="{id}-halo">
			<stop offset="0" stop-color="var(--luz-sodio)" stop-opacity=".95" />
			<stop offset=".45" stop-color="var(--luz-sodio)" stop-opacity=".4" />
			<stop offset="1" stop-color="var(--luz-sodio)" stop-opacity="0" />
		</radialGradient>
		<clipPath id="{id}-cristal"><path d="M22 44h52l-6 66H28Z" /></clipPath>
	</defs>

	<path class="asa" d="M34 24C34 4 62 4 62 24" />
	<path class="metal" d="M40 20h16l4 8H36Z" />
	<path class="metal" d="M34 28h28l16 16H18Z" />

	<path class="cristal" d="M22 44h52l-6 66H28Z" />
	<g clip-path="url(#{id}-cristal)">
		<circle class="halo" cx="48" cy="70" r="46" fill="url(#{id}-halo)" />
		<path class="vela" d="M41 64h14v46H41Z" />
		<g class="llama">
			<path class="mecha" d="M48 64v-5" />
			<path class="fuego" d="M48 42c5 7 7 10 7 14a7 7 0 0 1-14 0c0-4 2-7 7-14Z" />
			<path class="corazon" d="M48 51c2.4 3 3.2 4.4 3.2 6a3.2 3.2 0 0 1-6.4 0c0-1.6.8-3 3.2-6Z" />
		</g>
	</g>
	<path class="varilla" d="M22 44l6 66M74 44l-6 66M20.5 66h55" />

	<path class="metal" d="M24 110h48l5 12H19Z" />
	<path class="metal" d="M26 122h44v7H26Z" />
</svg>

<style>
	svg {
		display: block;
		flex: none;
		width: 4.5rem;
		height: auto;
	}
	.metal {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 2;
		stroke-linejoin: round;
	}
	.asa,
	.varilla {
		fill: none;
		stroke: var(--placa-canto);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.varilla {
		stroke-width: 3;
	}
	/* Dentro del farol es de noche con cualquier modo de color: así la vela se distingue siempre. */
	.cristal {
		fill: var(--tinta-esfera);
	}
	.halo {
		opacity: calc(0.25 + 0.75 * var(--luz));
	}
	.vela {
		fill: var(--marfil-esfera);
		transform: scaleY(calc(0.06 + 0.94 * var(--luz)));
		transform-origin: 48px 110px;
	}
	/* La llama baja con la vela y se hace más pequeña. */
	.llama {
		transform: translateY(calc(43.2px * (1 - var(--luz))));
	}
	.mecha {
		stroke: var(--marfil-esfera);
		stroke-width: 2;
	}
	.fuego {
		fill: var(--luz-sodio);
	}
	.corazon {
		fill: var(--marfil-esfera);
	}
	.fuego,
	.corazon {
		transform: scale(calc(0.55 + 0.45 * var(--luz)));
		transform-origin: 48px 63px;
	}
	.apagado :is(.halo, .fuego, .corazon) {
		visibility: hidden;
	}
	:global(:root[data-movimiento='completo']) :is(.halo, .vela, .llama, .fuego, .corazon) {
		transition:
			transform 1s linear,
			opacity 1s linear;
	}
	@media (max-width: 599px) {
		svg {
			width: 3.25rem;
		}
	}
</style>

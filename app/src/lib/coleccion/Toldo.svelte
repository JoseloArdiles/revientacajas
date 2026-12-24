<script lang="ts">
	// El toldo del puesto: rayas de lona granate y marfil, con su festón. Es solo un adorno.
</script>

<div class="toldo" aria-hidden="true"></div>

<style>
	.toldo {
		--raya: 2.25rem;
		position: relative;
		z-index: 1;
		height: 4.75rem;
		/* La lona cae hacia delante: arriba le da la luz, y el borde de abajo cuelga derecho. */
		background:
			linear-gradient(
				rgb(255 255 255 / 0.16),
				rgb(0 0 0 / 0.02) 34%,
				rgb(0 0 0 / 0.24) calc(100% - 1.75rem),
				rgb(0 0 0 / 0.5) calc(100% - 1.7rem),
				rgb(0 0 0 / 0.08) calc(100% - 1.5rem) 100%
			),
			repeating-linear-gradient(
				90deg,
				var(--granate) 0 var(--raya),
				var(--marfil-esfera) var(--raya) calc(2 * var(--raya))
			);
		/* El festón: medias lunas del ancho de una raya. */
		mask:
			linear-gradient(#000 0 0) 0 0 / 100% calc(100% - var(--raya) / 2) no-repeat,
			radial-gradient(calc(var(--raya) / 2) at 50% 0, #000 97%, transparent) 0 100% / var(--raya)
				calc(var(--raya) / 2 + 0.5px) repeat-x;
	}
	@media (max-width: 599px) {
		.toldo {
			--raya: 1.75rem;
			height: 3.5rem;
		}
	}
</style>

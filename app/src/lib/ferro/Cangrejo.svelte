<script lang="ts">
	// Ferro: un cangrejo de cuerda de latón que construyó Reme (plan 1.12.6). Es un guiño a Ferris, la mascota de la
	// comunidad de Rust, con dibujo propio: el caparazón de hojalata, la llave de darle cuerda y una pinza que señala.
	//
	// Mira siempre hacia arriba a la izquierda, que es hacia donde señala; quien lo coloca le da la vuelta.
	interface Props {
		/** Mueve las patas, como cuando va de un sitio a otro. */
		andando?: boolean;
		/** Levanta la pinza hacia lo que hay que mirar. */
		senala?: boolean;
	}

	let { andando = false, senala = false }: Props = $props();

	const id = $props.id();
	/** De dónde sale cada pata, y hacia dónde: tres por lado. */
	const PATAS = [
		'M30 56 18 58 12 68',
		'M34 61 24 66 21 75',
		'M41 64 36 71 36 78',
		'M66 56 78 58 84 68',
		'M62 61 72 66 75 75',
		'M55 64 60 71 60 78'
	];
</script>

<svg
	class={{ andando, senala }}
	viewBox="0 0 96 84"
	style:--laton-de-ferro="url(#{id}-laton)"
	aria-hidden="true"
	focusable="false"
>
	<defs>
		<linearGradient id="{id}-laton" x1="0" y1="0" x2="0" y2="1">
			<stop offset="0" stop-color="#f3dc9b" />
			<stop offset=".45" stop-color="#cfa54a" />
			<stop offset="1" stop-color="#8c661d" />
		</linearGradient>
	</defs>

	{#each PATAS as pata, i (i)}
		<path class={['pata', i % 2 ? 'par' : 'impar']} d={pata} />
	{/each}

	<!-- La llave de darle cuerda, en la espalda. -->
	<g class="cuerda">
		<path class="eje" d="M48 30V18" />
		<path d="M48 19C40 21 36 17 37 12.5 38 8 45 8 48 14 51 8 58 8 59 12.5 60 17 56 21 48 19Z" />
	</g>

	<!-- La pinza de descanso, a la derecha. -->
	<g>
		<path class="brazo" d="M66 46 76 40" />
		<path d="M75 43C71 36 74 27 82 26 80 30 81 32 84 33 86 31 88 30 90 31 91 39 83 46 75 43Z" />
	</g>

	<path d="M20 48C20 34 32 28 48 28S76 34 76 48 64 66 48 66 20 62 20 48Z" />
	<path class="luz" d="M27 43C30 35 38 32 48 32" />
	<path class="junta" d="M22 52C34 58 62 58 74 52" />
	{#each [30, 48, 66] as x, i (x)}<circle class="remache" cx={x} cy={i === 1 ? 61 : 58.5} r="1.7" />{/each}

	<!-- Los ojos: dos lentes en sus tubos. -->
	{#each [40, 56] as x (x)}
		<path class="brazo" d="M{x} 40V34" />
		<circle cx={x} cy="42" r="6" />
		<circle class="lente" cx={x} cy="42" r="4" />
		<circle class="brillo" cx={x - 1.4} cy="40.4" r="1.2" />
	{/each}

	<!-- La que señala, delante de todo. -->
	<g class="pinza">
		<path class="brazo" d="M29 46 20 38" />
		<path d="M23 40C14 41 7 34 9 25 13 27 15 26 16 23 14 21 13 18 15 16 23 18 28 28 23 40Z" />
	</g>
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		overflow: visible;
	}
	path,
	circle {
		fill: var(--laton-de-ferro);
		stroke: #4a3410;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.pata,
	.brazo,
	.eje {
		fill: none;
		stroke: #4a3410;
		stroke-width: 6;
	}
	.pata,
	.brazo {
		stroke: #a47c2c;
		stroke-width: 4;
		paint-order: stroke;
		filter: drop-shadow(0 0 0.6px #2b1d07);
	}
	.luz {
		fill: none;
		stroke: rgb(255 255 255 / 0.65);
		stroke-width: 2.5;
	}
	.junta {
		fill: none;
		stroke-width: 1.4;
		opacity: 0.7;
	}
	.remache {
		fill: #f3dc9b;
		stroke-width: 1;
	}
	.lente {
		fill: #14332c;
		stroke-width: 1;
	}
	.brillo {
		fill: #fff;
		stroke: none;
	}
	.pinza {
		transform-origin: 29px 46px;
		transition: rotate var(--dur-base) var(--curva-salida);
	}
	.senala .pinza {
		rotate: 14deg;
	}
	svg:not(.senala) .pinza {
		rotate: -22deg;
	}
	.cuerda {
		transform-origin: 48px 14px;
	}
	.pata {
		transform-origin: 48px 56px;
	}
	/* Patas por turnos, y la llave que da vueltas mientras le dura la cuerda. */
	.andando .pata {
		animation: paso 150ms ease-in-out infinite alternate;
	}
	.andando .par {
		animation-direction: alternate-reverse;
	}
	.andando .cuerda {
		animation: cuerda 300ms linear infinite alternate;
	}
	@keyframes paso {
		from {
			rotate: -7deg;
		}
		to {
			rotate: 7deg;
		}
	}
	@keyframes cuerda {
		to {
			scale: 0.25 1;
		}
	}
	:global(:root:not([data-movimiento='completo'])) :is(.pata, .cuerda, .pinza) {
		animation: none;
		transition: none;
	}
</style>

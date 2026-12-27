<script lang="ts" module>
	export type EstadoPiloto = 'apagado' | 'verde' | 'ambar' | 'ocupado' | 'rojo';

	const CIRCULO = 'M12 3.5a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17Z';
	/** El cristal: cada estado tiene el suyo, para que no dependa solo del color. */
	const CRISTAL: Record<EstadoPiloto, string> = {
		apagado: CIRCULO,
		verde: CIRCULO,
		ambar: 'M12 3.6 21.4 20H2.6Z',
		ocupado: CIRCULO,
		rojo: 'M8.3 3h7.4L21 8.3v7.4L15.7 21H8.3L3 15.7V8.3Z'
	};
	/** Lo que lleva dibujado encima. */
	const SENAL: Record<EstadoPiloto, string> = {
		apagado: '',
		verde: 'M7.9 12.4l2.9 2.9 5.4-5.9',
		ambar: 'M12 9.4v5M12 16v2',
		ocupado: 'M12 7.4V12l3.2 2',
		rojo: 'M8.9 8.9l6.2 6.2M15.1 8.9l-6.2 6.2'
	};
</script>

<script lang="ts">
	// Un piloto (CMP-08): una lámpara con su aro, su cristal y su forma. Es solo dibujo: lo que significa va
	// siempre escrito al lado. `late` son los latidos que da al encenderse; con el movimiento reducido
	// o con «Pilotos que laten» en «No», ninguno.
	let { estado = 'apagado', late = 0 }: { estado?: EstadoPiloto; late?: number } = $props();
</script>

<svg
	viewBox="0 0 24 24"
	class={[estado, { late: late > 0 }]}
	style:--latidos={late}
	aria-hidden="true"
	focusable="false"
>
	<path class="aro" d={CRISTAL[estado]} />
	<path class="cristal" d={CRISTAL[estado]} />
	<!-- El reflejo de la sala en el cristal: arriba, y solo un trazo. -->
	<path class="reflejo" d={estado === 'ambar' ? 'M9.4 11.2l2.3-4' : 'M6.7 9.6A6 6 0 0 1 9.7 6.5'} />
	{#if SENAL[estado]}<path class="senal" d={SENAL[estado]} />{/if}
</svg>

<style>
	svg {
		flex: none;
		width: 1.375rem;
		height: 1.375rem;
		overflow: visible;
		fill: none;
		stroke-linejoin: round;
	}
	.aro {
		stroke: var(--placa-canto);
		stroke-width: 4.5;
	}
	.cristal {
		fill: var(--color);
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	.senal {
		stroke: var(--esmalte);
		stroke-width: 2.25;
	}
	.reflejo {
		stroke: #fff;
		stroke-opacity: 0.6;
		stroke-width: 1.5;
		stroke-linecap: round;
	}
	.verde {
		--color: var(--exito);
	}
	.ambar,
	.ocupado {
		--color: var(--aviso);
	}
	.rojo {
		--color: var(--error);
	}
	/* Encendido, el cristal da un poco de luz alrededor. */
	:global(:root:not([data-contraste='alto'])) svg:not(.apagado) {
		filter: drop-shadow(0 0 2px color-mix(in srgb, var(--color) 45%, transparent));
	}
	/* Apagado es un cristal oscuro: se ve por el aro. */
	.apagado {
		--color: var(--pizarra);
	}
	.apagado .cristal {
		stroke: var(--borde);
	}
	.apagado .aro {
		stroke: none;
	}
	.apagado .reflejo {
		stroke: var(--borde);
	}
	.late {
		animation: latido 500ms var(--curva-salida) var(--latidos);
	}
	@keyframes latido {
		50% {
			transform: scale(1.3);
		}
	}
	:global(:root:is([data-movimiento='reducido'], [data-pilotos='fijos'])) .late {
		animation: none;
	}
</style>

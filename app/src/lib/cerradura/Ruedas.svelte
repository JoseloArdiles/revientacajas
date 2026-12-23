<script lang="ts">
	// Las ruedas de la caja tras su cristal (CMP-03). Cada una tiene una muesca: la que está alineada la tiene
	// arriba, justo debajo de la cerca de latón. Cuando lo están todas, la cerca cae y la caja se abre.
	//
	// Lo que dice el dibujo está escrito debajo, así que para el lector de pantalla el dibujo no cuenta.
	import type { VistaRueda } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';

	let { ruedas }: { ruedas: VistaRueda[] } = $props();

	const PASO = 54;
	/** Cada rueda sin alinear mira a un sitio distinto. */
	const GIROS = [135, 220, 300, 60, 180];

	const alineadas = $derived(ruedas.filter((r) => r.estado === 'Alineada').length);
	const enEspera = $derived(
		ruedas.flatMap((r, i) =>
			r.estado === 'EnEspera' ? [textos.ruedaEnEspera(i + 1, r.vuelve_tras)] : []
		)
	);
	const ancho = $derived(ruedas.length * PASO + 6);
	const todas = $derived(alineadas === ruedas.length);
</script>

<div class="ruedas" data-testid="ruedas">
	<svg viewBox="0 0 {ancho} 84" style:max-width={`${ancho / 16}rem`} aria-hidden="true">
		{#each ruedas as rueda, i (i)}
			<g
				class="rueda {rueda.estado}"
				transform="translate({30 + i * PASO} 46)"
				style:--giro="{rueda.estado === 'Alineada' ? 0 : (GIROS[i % GIROS.length] ?? 0)}deg"
			>
				<circle class="disco" r="22" />
				<circle class="eje" r="5" />
				<rect class="muesca" x="-5" y="-24" width="10" height="10" rx="1.5" />
				{#if rueda.estado === 'EnEspera'}<path class="reloj" d="M0-13V0l8 5" />{/if}
				<text y="37">{rueda.estado === 'EnJuego' ? 'ahora' : i + 1}</text>
			</g>
		{/each}
		<rect class={{ cerca: true, todas }} x="3" y="4" width={ancho - 6} height="9" rx="3" />
	</svg>
	<p>{textos.ruedasAlineadas(alineadas, ruedas.length)}</p>
	{#each enEspera as frase (frase)}<p class="espera">{frase}</p>{/each}
</div>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
	}
	p {
		margin: var(--esp-1) 0 0;
		font-size: 1rem;
	}
	.espera {
		color: var(--texto-tenue);
	}
	.disco {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 2;
	}
	.eje {
		fill: var(--borde);
	}
	.muesca {
		fill: var(--pizarra);
		stroke: var(--borde);
		stroke-width: 1.5;
		transform: rotate(var(--giro));
		transition: transform 240ms var(--curva-mecanica);
	}
	.reloj {
		fill: none;
		stroke: var(--texto-tenue);
		stroke-width: 2.5;
	}
	text {
		fill: var(--texto-tenue);
		font: 500 14px var(--fuente-texto);
		text-anchor: middle;
	}
	/* La de ahora lleva un anillo a trazos, para que se vea sin distinguir el color. */
	.EnJuego .disco {
		stroke: var(--texto);
		stroke-width: 3;
		stroke-dasharray: 5 3;
	}
	.EnJuego text {
		fill: var(--texto);
		font-weight: 700;
	}
	.Alineada .disco {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.Alineada .eje,
	.Alineada .muesca {
		fill: var(--laton);
		stroke: var(--laton);
	}
	.cerca {
		fill: var(--laton);
		stroke: var(--esmalte);
		transition: transform var(--dur-base) var(--curva-entrada);
	}
	.todas {
		transform: translateY(4px);
	}
	:global(:root[data-movimiento='reducido']) :is(.muesca, .cerca) {
		transition: none;
	}
</style>

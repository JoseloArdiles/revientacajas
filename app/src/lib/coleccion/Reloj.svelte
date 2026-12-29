<script lang="ts">
	// Un reloj de pared de la Relojería La Puntual, parado a las cuatro y cinco. Es solo un adorno.
	import '#lib/caja/materiales.css';
	import './madera.css';

	const HORAS = Array.from({ length: 12 }, (_, i) => i * 30);
</script>

<svg viewBox="0 0 120 210" aria-hidden="true" focusable="false">
	<path class="sombra" d="M20 34Q64 0 108 34V178L64 206 20 178Z" />
	<path class="caja" d="M14 28Q60-6 106 28V172L60 200 14 172Z" />
	<path class="filo" d="M20 32Q60 3 100 32V168L60 192 20 168Z" />
	<rect class="fondo" x="36" y="104" width="48" height="66" rx="3" />
	<path class="varilla" d="M60 96V146" /><circle class="lenteja" cx="60" cy="148" r="11" />
	<circle class="brillo" cx="56.5" cy="144" r="3" />
	<circle class="aro" cx="60" cy="62" r="37" /><circle class="cara" cx="60" cy="62" r="32" />
	{#each HORAS as giro (giro)}
		<path class="hora" d="M60 33V{giro % 90 === 0 ? 41 : 38}" transform="rotate({giro} 60 62)" />
	{/each}
	<path class="aguja" d="M60 62V46" transform="rotate(122 60 62)" />
	<path class="aguja fina" d="M60 62V37" transform="rotate(30 60 62)" />
	<circle class="lenteja" cx="60" cy="62" r="3.4" />
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.38);
	}
	.caja {
		fill: var(--madera-sombra);
		stroke: rgb(0 0 0 / 0.5);
	}
	.filo {
		fill: var(--madera);
		stroke: var(--madera-luz);
		stroke-width: 1.4;
	}
	.fondo {
		fill: rgb(0 0 0 / 0.5);
		stroke: var(--placa-canto);
		stroke-width: 2;
	}
	.varilla {
		stroke: var(--placa);
		stroke-width: 2.6;
	}
	.lenteja,
	.aro {
		fill: var(--placa);
		stroke: var(--placa-canto);
	}
	.brillo {
		fill: rgb(255 255 255 / 0.6);
	}
	.cara {
		fill: var(--marfil-esfera);
		stroke: var(--placa-canto);
	}
	.hora,
	.aguja {
		fill: none;
		stroke: var(--tinta-esfera);
		stroke-width: 2.4;
	}
	.aguja {
		stroke-width: 4;
		stroke-linecap: round;
	}
	.fina {
		stroke-width: 2.4;
	}
</style>

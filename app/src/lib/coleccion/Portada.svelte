<script lang="ts">
	// La portada del Cuaderno (plan 3.11.2): su tapa, con el lomo y el canto de las hojas. Es un dibujo: su nombre va
	// al lado, y lo que pone en ella se lee también en el título de la pantalla.
	import { PORTADA_DE_SERIE, PORTADAS } from './portadas.ts';

	interface Props {
		id: string;
		/** En píxeles con el texto a su tamaño: crece con él. Sin él, llena su sitio. */
		ancho?: number;
	}

	let { id: cual, ancho }: Props = $props();

	const id = $props.id();
	const tapa = $derived(PORTADAS[cual] ?? PORTADAS[PORTADA_DE_SERIE]!);
	const FORMA = 'M3 0H92A4 4 0 0 1 96 4V120A4 4 0 0 1 92 124H3A3 3 0 0 1 0 121V3A3 3 0 0 1 3 0Z';
</script>

<svg
	viewBox="0 0 102 131"
	aria-hidden="true"
	focusable="false"
	data-portada={cual}
	style:width={ancho === undefined ? '100%' : `${ancho / 16}rem`}
>
	<defs>
		<clipPath id="{id}-forma"><path d={FORMA} /></clipPath>
		<linearGradient id="{id}-luz" x2=".7" y2="1">
			<stop offset="0" stop-color="#fff" stop-opacity=".24" /><stop offset=".45" stop-color="#fff" stop-opacity="0" />
			<stop offset="1" stop-color="#000" stop-opacity=".2" />
		</linearGradient>
		<linearGradient id="{id}-lomo">
			<stop offset="0" stop-color="#000" stop-opacity=".32" /><stop offset=".4" stop-color="#fff" stop-opacity=".2" />
			<stop offset="1" stop-color="#000" stop-opacity=".34" />
		</linearGradient>
	</defs>
	<!-- La tapa de atrás y las hojas, que asoman por abajo y por la derecha. -->
	<path d={FORMA} transform="translate(5 6)" fill={tapa.lomo} />
	<path class="hojas" d="M4 122H97V6H99.5V127.5H4Z" />
	<path class="hoja" d="M4 124.4H98.2V7M4 126.2H99V7" />

	<g clip-path="url(#{id}-forma)">
		<path d={FORMA} fill={tapa.color} />
		<!-- Los dibujos salen de una lista fija nuestra. -->
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		{@html tapa.dibujo}
		<path d="M0 0H12V124H0Z" fill={tapa.lomo} />
		<path d="M0 0H12V124H0Z" fill="url(#{id}-lomo)" />
		<path class="doblez" d="M13 0V124" />
		<path d={FORMA} fill="url(#{id}-luz)" />
	</g>
	<path class="borde" d={FORMA} />
</svg>

<style>
	svg {
		display: block;
		max-width: 100%;
		height: auto;
		overflow: visible;
		font-family: var(--fuente-titulos);
		font-weight: 700;
		text-anchor: middle;
	}
	.hojas {
		fill: #efe7d0;
	}
	.hoja {
		fill: none;
		stroke: #a99c7c;
		stroke-width: 0.6;
	}
	.doblez {
		stroke: rgb(0 0 0 / 0.42);
		stroke-width: 1.6;
	}
	.borde {
		fill: none;
		stroke: rgb(0 0 0 / 0.5);
	}
</style>

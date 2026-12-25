<script lang="ts">
	// La piel «Herrumbre» del organigrama del Ayuntamiento (lámina L13): `mod`, `pub`, rutas y `use`.
	//
	// Como en el resto de la lámina, cada estado tiene color, forma y texto:
	// - una puerta: cerrada, con su pomo; con el letrero `pub`, una ventanilla con su mostrador. Si es privada, pero el
	//   camino pasa por ella desde dentro del mismo departamento, entreabierta;
	// - `main`: el portal de la calle;
	// - un campo: un sobre con lacre si es privado, y una hoja a la vista si es `pub`;
	// - `use`: una tarjeta de visita, con la ruta entera debajo;
	// - un archivo sin dar de alta o un *crate* que falta en `Cargo.toml`: fuera del edificio y a trazos;
	// - el camino: una línea de latón de puerta en puerta. Acaba en una flecha o, si no se llega, en una ✕.
	import type { Nodo } from '#lib/nucleo/laminas.ts';

	let { nodo }: { nodo: Nodo } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza);

	/** Cómo se escribe en el código lo que hay detrás de cada puerta. */
	const PALABRA: Partial<Record<string, string>> = {
		modulo: 'mod ',
		funcion: 'fn ',
		constante: 'const ',
		formulario: 'struct ',
		selector: 'enum ',
		visita: 'use '
	};
</script>

{#if p.clase === 'despacho'}
	{@const de = p.despacho}
	{@const fuera = de === 'archivo' || (de === 'edificio' && !p.publico)}
	{@const recuadro = h > 46 || de === 'modulo' || de === 'edificio' || de === 'archivo'}
	<rect
		class={['chapa', p.estado, { recuadro, fuera }]}
		width={w}
		height={h}
		rx={de === 'visita' || de === 'campo' ? 2 : 6}
	/>
	<g transform="translate(14 5)">
		{#if de === 'campo' && p.publico}
			<path class="papel" d="M3 1h14v18H3z" />
			<path class="renglones" d="M6 6h8M6 10h8M6 14h5" />
		{:else if de === 'campo'}
			<path class="papel" d="M0 3h20v14H0z" />
			<path class="solapa" d="M0 3l10 8l10 -8" />
			<circle class="lacre" cx="10" cy="11" r="4" />
		{:else if de === 'variante'}
			<circle class="esfera" cx="10" cy="10" r="8" />
			<path class="marca" d="M10 10V4" />
		{:else if de === 'visita'}
			<path class="papel" d="M0 4h20v13H0z" />
			<path class="renglones" d="M3 8h9M3 12h13" />
		{:else if de === 'archivo'}
			<path class="papel" d="M3 1h10l4 4v14H3z" />
			<path class="renglones" d="M13 1v4h4M6 10h8M6 14h8" />
		{:else if de === 'edificio'}
			<path class="papel" d="M0 7L10 1l10 6zM2 7v12h16V7" />
			<path class="renglones" d="M6 10v6M10 10v6M14 10v6" />
		{:else if p.nombre === 'main'}
			<path class="hueco" d="M1 19V8a9 7 0 0 1 18 0v11z" />
			<path class="marca" d="M10 19V9M7 13l3 -4l3 4" />
		{:else if p.publico}
			<path class="hueco" d="M2 12V3h16v9z" />
			<path class="hoja" d="M0 12h20v3H0zM3 15v4M17 15v4" />
		{:else if p.estado === 'activa'}
			<path class="hueco" d="M3 1h14v18H3z" />
			<path class="hoja" d="M3 1l8 3v18l-8 -3z" />
		{:else}
			<path class="hoja" d="M3 1h14v18H3z" />
			<circle class="pomo" cx="14" cy="11" r="1.8" />
		{/if}
	</g>
	<text class="codigo" x="42" y="20"
		><tspan class="palabra">{PALABRA[de] ?? ''}</tspan>{p.nombre}{de === 'archivo' ? '.rs' : ''}</text
	>
	{#if p.nota}<text class="nota" x="42" y="37">{p.nota}</text>{/if}
	{#if fuera}
		<!-- Si es lo que da el error, a la derecha va la ✕ (`Escenario.svelte`). -->
		<text class="pie" x={w - (p.estado === 'falta' ? 36 : 10)} y="20" text-anchor="end"
			>{de === 'archivo' ? 'sin dar de alta' : 'sin apuntar'}</text
		>
	{:else if p.publico && de !== 'variante' && de !== 'edificio'}
		<g transform="translate({w - 42} 6)">
			<rect class="letrero" width="34" height="18" rx="3" />
			<text class="codigo pub" x="17" y="13.5" text-anchor="middle">pub</text>
		</g>
	{/if}
{:else if p.clase === 'camino'}
	{@const trazo = `M${p.puntos.map(({ x, y }) => `${x} ${y}`).join('L')}`}
	{@const final = p.puntos.at(-1)}
	{#key trazo}
		<path class="camino borde" d={trazo} />
		<path class="camino" d={trazo} pathLength="1" />
	{/key}
	{#if final}
		<g class="meta" transform="translate({final.x} {final.y})">
			{#if p.cortado}
				<circle class="tope" r="8" />
				<path class="aspa" d="M-3.5 -3.5l7 7m0 -7l-7 7" />
			{:else}
				<path class="punta" d="M-7 -6l9 6l-9 6z" />
			{/if}
		</g>
	{/if}
{/if}

<style>
	.codigo {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 600;
		fill: var(--texto);
	}
	.palabra {
		font-weight: 400;
		fill: var(--texto-tenue);
	}
	.nota {
		font-family: var(--fuente-codigo);
		font-size: 12px;
		fill: var(--texto-tenue);
	}
	.pie {
		font-family: var(--fuente-texto);
		font-size: 12px;
		font-style: italic;
		fill: var(--texto-tenue);
	}
	path {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.chapa {
		fill: var(--esmalte-alto);
		stroke: none;
	}
	.chapa.recuadro {
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.chapa.activa {
		stroke: var(--laton);
		stroke-width: 2;
	}
	.chapa.mal,
	.chapa.falta {
		stroke: var(--error);
		stroke-width: 2;
	}
	.chapa.fuera {
		fill: none;
		stroke-dasharray: 5 4;
	}
	.hoja {
		fill: var(--esmalte-alto);
		stroke: var(--texto-tenue);
		stroke-width: 1.8;
	}
	.hueco {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.8;
	}
	.pomo {
		fill: var(--laton);
	}
	.papel {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 1.2;
	}
	.renglones,
	.solapa {
		stroke: var(--tinta-esfera);
		stroke-width: 1.2;
	}
	.lacre {
		fill: var(--error);
		stroke: var(--placa-canto);
		stroke-width: 1;
	}
	.esfera {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.8;
	}
	.marca {
		stroke: var(--laton);
		stroke-width: 2;
	}
	.letrero {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 1.2;
	}
	.pub {
		font-size: 12px;
		fill: var(--tinta-esfera);
	}
	.camino {
		stroke: var(--laton);
		stroke-width: 3;
		stroke-dasharray: 1;
		animation: recorrer var(--dur-media, 320ms) var(--curva-mecanica, ease) backwards;
	}
	/* Un filo del color del fondo: así se distingue de los recuadros que cruza. */
	.camino.borde {
		stroke: var(--pizarra);
		stroke-width: 7;
		stroke-dasharray: none;
		animation: none;
	}
	@keyframes recorrer {
		from {
			stroke-dashoffset: 1;
		}
	}
	.punta {
		fill: var(--laton);
		stroke: var(--pizarra);
		stroke-width: 1.5;
	}
	.tope {
		fill: var(--pizarra);
		stroke: var(--error);
		stroke-width: 2;
	}
	.aspa {
		stroke: var(--error);
		stroke-width: 2.5;
	}
	:global(.al-final) .camino,
	:global([data-movimiento='reducido']) .camino,
	:global([data-movimiento='ninguno']) .camino {
		animation: none;
	}
	@media (prefers-reduced-motion: reduce) {
		:global(:root:not([data-movimiento])) .camino {
			animation: none;
		}
	}
</style>

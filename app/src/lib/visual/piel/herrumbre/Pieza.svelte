<script lang="ts">
	// La piel «Herrumbre» de una pieza de la lámina (plan 6.9.9). Dibuja en coordenadas locales:
	// (0, 0) es la esquina de la pieza; `Escenario` la coloca con `transform`. No decide nada: el
	// estado, el halo y las marcas del error vienen calculados de Rust.
	//
	// Cada estado tiene color, forma e icono (canon b.6 y d.13):
	// - dueño: contorno sólido grueso y llave patentada;
	// - pase de visita (`&`): contorno discontinuo y ojo;
	// - pase de obra (`&mut`): contorno doble y llave inglesa;
	// - movido: trama rayada, sello «Movido» y gancho vacío;
	// - taquilla vaciada: solo contorno punteado.
	import type { Nodo } from '#lib/nucleo/motor.ts';

	let { nodo, prefijo }: { nodo: Nodo; prefijo: string } = $props();
	const p = $derived(nodo.pieza);
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
</script>

{#if p.clase === 'zona'}
	<rect class="zona" width={w} height={h} rx="10" />
	<text class="titulo-zona" x="10" y="19">{p.titulo}</text>
	{#if p.vacia}
		<text class="vacia" x="10" y="44">Nada todavía</text>
	{/if}
{:else if p.clase === 'bandeja'}
	<rect class="bandeja" width={w} height={h} rx="8" />
	<text class="rotulo" x="10" y="18">bandeja de {p.funcion}</text>
{:else if p.clase === 'ambito'}
	<rect class="ambito" width={w} height={h} rx="6" />
	<text class="rotulo" x="8" y="15">bloque de la línea {p.linea}</text>
{:else if p.clase === 'casillero'}
	{@const movido = p.estado.estado === 'movido'}
	{@const sinValor = p.estado.estado === 'sin_valor'}
	<g class="casillero" class:movido class:sin-valor={sinValor} class:tapado={p.tapado}>
		<rect
			class="cuerpo"
			width={w}
			height={h}
			rx="4"
			fill={movido ? `url(#${prefijo}-rayado)` : undefined}
		/>
		<text class="nombre" x="12" y="21">{p.nombre}</text>
		<text class="tipo" x="12" y="39">{p.tipo}{p.mutable ? ' · mut' : ''}</text>
		{#if p.valor !== undefined}
			<text class="valor" x={w - 12} y="30" text-anchor="end">{p.valor}</text>
		{/if}
		{#if sinValor}
			<text class="tipo" x={w - 12} y="30" text-anchor="end">sin valor</text>
		{/if}
		{#if movido}
			<use
				class="gancho"
				href="#{prefijo}-gancho"
				x={w - 38}
				y="10"
				width="28"
				height="28"
			/>
			<g class="sello" transform="translate({w - 116} 12) rotate(-4)">
				<rect width="70" height="24" rx="3" />
				<text x="35" y="17" text-anchor="middle">Movido</text>
			</g>
		{/if}
	</g>
{:else if p.clase === 'taquilla'}
	{@const vaciada = p.estado.estado === 'vaciada'}
	<g class="taquilla" class:vaciada>
		<rect class="cuerpo" width={w} height={h} rx="3" />
		<text class="numero" x="6" y="15">{String(p.numero).padStart(2, '0')}</text>
		{#each p.celdas as c, i (i)}
			<rect class="celda" x={c.x} y={c.y} width={c.ancho} height="22" />
			<text class="letra" x={c.x + c.ancho / 2} y={c.y + 16} text-anchor="middle">{c.texto}</text>
		{/each}
		<text class="pie" x="6" y={h - 6}>
			{#if vaciada}
				vaciada
			{:else if p.capacidad !== undefined}
				{p.ocupado} de {p.capacidad} {p.estante ? 'huecos' : 'bytes'}
			{:else}
				{p.ocupado} {p.estante ? 'huecos' : 'bytes'} · capacidad: suficiente
			{/if}
		</text>
	</g>
{:else if p.clase === 'llave'}
	<g class="llave">
		<rect class="fondo-icono" width={w} height={h} rx="5" />
		<use href="#{prefijo}-llave" x="3" y="3" width={w - 6} height={h - 6} />
	</g>
{:else if p.clase === 'pase'}
	<g class="pase {p.tipo}" class:caducado={!p.vivo}>
		<rect class="fondo-icono" width={w} height={h} rx="5" />
		{#if p.tipo === 'obra'}
			<rect class="doble" x="3" y="3" width={w - 6} height={h - 6} rx="3" />
		{/if}
		<use
			href="#{prefijo}-{p.tipo === 'obra' ? 'llave-inglesa' : 'ojo'}"
			x="5"
			y="5"
			width={w - 10}
			height={h - 10}
		/>
	</g>
{/if}

<style>
	text {
		font-family: var(--fuente-texto);
		font-size: 13px;
		fill: var(--texto-tenue);
	}
	.zona {
		fill: none;
		stroke: color-mix(in srgb, var(--borde) 40%, transparent);
		stroke-width: 1;
	}
	.titulo-zona {
		font-weight: 600;
		font-size: 14px;
		fill: var(--texto);
	}
	.vacia {
		font-style: italic;
	}
	.bandeja {
		fill: none;
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.ambito {
		fill: none;
		stroke: var(--borde);
		stroke-width: 1.5;
		stroke-dasharray: 6 4;
	}
	.casillero .cuerpo {
		fill: var(--esmalte-alto);
		stroke: var(--mem-dueno);
		stroke-width: 3;
	}
	.casillero.movido .cuerpo {
		stroke: var(--mem-movido);
		stroke-width: 1.5;
	}
	.casillero.sin-valor .cuerpo {
		stroke: var(--borde);
		stroke-width: 1.5;
		stroke-dasharray: 4 3;
	}
	.casillero.tapado {
		opacity: 0.5;
	}
	.nombre,
	.valor {
		font-family: var(--fuente-codigo);
		font-size: 16px;
		font-weight: 500;
		fill: var(--texto);
	}
	.tipo {
		font-family: var(--fuente-codigo);
		font-size: 12px;
	}
	.gancho {
		fill: none;
		stroke: var(--mem-movido);
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.sello rect {
		fill: var(--pizarra);
		stroke: var(--granate-texto);
		stroke-width: 2;
	}
	.sello text {
		fill: var(--granate-texto);
		font-weight: 700;
		font-size: 14px;
	}
	.taquilla .cuerpo {
		fill: var(--esmalte-alto);
		stroke: var(--mem-dueno);
		stroke-width: 3;
	}
	.taquilla.vaciada .cuerpo {
		fill: none;
		stroke: var(--mem-movido);
		stroke-width: 2;
		stroke-dasharray: 2 5;
		stroke-linecap: round;
	}
	.numero {
		font-weight: 700;
		fill: var(--texto);
	}
	.celda {
		fill: var(--pizarra);
		stroke: color-mix(in srgb, var(--borde) 60%, transparent);
		stroke-width: 1;
	}
	.taquilla.vaciada .celda {
		stroke-dasharray: 2 3;
		fill: none;
	}
	.letra {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		fill: var(--texto);
	}
	.pie {
		font-size: 11px;
	}
	.fondo-icono {
		fill: var(--esmalte-alto);
		stroke: none;
	}
	.llave use {
		fill: none;
		stroke: var(--mem-dueno);
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.pase .fondo-icono {
		stroke-width: 2.5;
	}
	.pase.visita .fondo-icono {
		stroke: var(--mem-compartido);
		stroke-dasharray: 5 3;
	}
	.pase.obra .fondo-icono {
		stroke: var(--mem-mutable);
	}
	.pase .doble {
		fill: none;
		stroke: var(--mem-mutable);
		stroke-width: 1.5;
	}
	.pase use {
		fill: none;
		stroke-width: 2.2;
		stroke-linejoin: round;
	}
	.pase.visita use {
		stroke: var(--mem-compartido);
	}
	.pase.obra use {
		stroke: var(--mem-mutable);
	}
	.pase.caducado {
		opacity: 0.4;
	}
</style>

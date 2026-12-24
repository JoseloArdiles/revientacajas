<script lang="ts">
	// La piel «Herrumbre» de las cocheras del tranvía (lámina L04): los `if` y los bucles.
	//
	// Como en el resto de la lámina, cada estado tiene color, forma y texto:
	// - una aguja: la vía por la que se va, gruesa; el semáforo, con ✓ en verde, una raya en rojo y «?» si lo
	//   que recibe no es `true` ni `false`;
	// - una parada: contorno grueso si el tranvía está en ella, ✓ si ya se hizo, una flecha que salta si la dejó
	//   `continue` y punteada, con su vía cortada, si el rango no la incluye;
	// - el freno de un bucle: la palanca, levantada mientras da vueltas y echada cuando acaba.
	import type { Nodo } from '#lib/nucleo/laminas.ts';

	let { nodo }: { nodo: Nodo } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza.clase === 'tarjeta' ? nodo.pieza : undefined);
	/** Donde empieza el dibujo de una aguja o de un circuito, a la derecha del texto. */
	const D = $derived(w - 128);
	/** Los travesaños de una vía. */
	const travesanos = (ancho: number) =>
		Array.from({ length: Math.floor(ancho / 13) }, (_, i) => `M${6.5 + 13 * i} 22v5`).join('');
</script>

{#snippet texto()}
	{#each p?.titulo ?? [] as renglon, i (i)}
		<text class="codigo" x="10" y={20 + 18 * i}>{renglon}</text>
	{/each}
	{#each p?.detalle ?? [] as renglon, i (i)}
		<text class="pie" x="10" y={19 + 18 * (p?.titulo.length ?? 0) + 15 * i}>{renglon}</text>
	{/each}
{/snippet}

{#if p?.tarjeta === 'via'}
	<path class="travesanos" d={travesanos(w)} />
	<path class="rail" d="M0 24.5H{w}" />
	<!-- La boca de las cocheras, de donde sale. -->
	<path class="cochera" d="M1 25V4q0 -8 8 -8H48q8 0 8 8V25" />
{:else if p?.tarjeta === 'tranvia'}
	<path class="trole" d="M22 4l7 -8M25 -4h8" />
	<rect class="carroceria" x="1" y="4" width="42" height="15.5" rx="4.5" />
	<path class="franja" d="M1.5 13.5h41" />
	{#each [5.5, 14, 22.5, 31] as x (x)}<rect class="ventana" {x} y="6.6" width="6.5" height="5" rx="1" />{/each}
	<circle class="rueda" cx="12" cy="20.5" r="3.4" />
	<circle class="rueda" cx="32" cy="20.5" r="3.4" />
{:else if p?.tarjeta === 'circuito'}
	{@const acabado = p.estado === 'bien'}
	<rect class={['chapa', p.estado]} width={w} height={h} rx="6" />
	{@render texto()}
	<g transform="translate({D} {h / 2 - 30})">
		<rect class="rail circular" x="42" y="14" width="78" height="32" rx="16" />
		<path class="punta" d="M74 9l8 5l-8 5" />
		<!-- La palanca de freno. -->
		<path class="palanca" d={acabado ? 'M10 46h20M20 46L36 34' : 'M10 46h20M20 46V24'} />
		<circle class="pomo" cx={acabado ? 36 : 20} cy={acabado ? 34 : 23} r="4" />
	</g>
{:else if p?.tarjeta === 'parada'}
	{@const falta = p.estado === 'falta'}
	{#if !falta}<path class="travesanos" d={travesanos(w)} />{/if}
	<path class={['rail', { cortado: falta }]} d="M0 24.5H{w}" />
	<path class="poste" d="M{w / 2} 26v6" />
	<rect class={['letrero', p.estado]} x="5" y="31" width={w - 10} height="20" rx="4" />
	<text class="codigo" x={w / 2 - (p.estado === 'bien' ? 5 : 0)} y="46" text-anchor="middle">{p.titulo.join('')}</text>
	{#if p.estado === 'bien'}
		<path class="visto" d="M{w - 17} 41l3 4l5 -7" />
	{:else if p.estado === 'mal'}
		<path class="salto" d="M10 21q{w / 2 - 10} -22 {w - 20} -2m-8 0h8v-8" />
	{/if}
	{#if p.detalle.length > 0}
		<text class="pie" x={w / 2} y="61" text-anchor="middle">{p.detalle.join(' ')}</text>
	{/if}
{:else if p?.tarjeta === 'anden'}
	<path class="travesanos" d={travesanos(w)} />
	<path class="rail" d="M0 24.5H{w}" />
	<path class="anden" d="M6 50H{w - 6}" />
	<rect class="paquete" x="16" y="28" width={w - 32} height="20" rx="2" />
	<text class="codigo" x={w / 2} y="43" text-anchor="middle">{p.titulo.join(' ')}</text>
	<text class="pie" x={w / 2} y="61" text-anchor="middle">{p.detalle.join(' ')}</text>
{:else if p?.tarjeta === 'aguja'}
	{@const si = p.estado === 'bien'}
	{@const no = p.estado === 'mal'}
	<rect class={['chapa', p.estado]} width={w} height={h} rx="6" />
	{@render texto()}
	<g transform="translate({D} {h / 2 - 30})">
		<path class="rail" d="M0 42.5H46" />
		<path class={['rail', { tomada: si, dejada: !si }]} d="M46 42.5q16 0 24 -14H122" />
		<path class={['rail', { tomada: no, dejada: !no }]} d="M46 42.5q16 0 24 14H122" />
		<!-- El semáforo. -->
		<rect class="semaforo" x="46" y="2" width="18" height="34" rx="5" />
		<circle class={['luz', { verde: si }]} cx="55" cy="11" r="6" />
		<circle class={['luz', { roja: no }]} cx="55" cy="27" r="6" />
		{#if si}
			<path class="signo" d="M52 11l2.2 2.6l3.8 -5" />
		{:else if no}
			<path class="signo" d="M52 27h6" />
		{:else}
			<text class="duda" x="55" y="15.5" text-anchor="middle">?</text>
			<text class="duda" x="55" y="31.5" text-anchor="middle">?</text>
		{/if}
	</g>
{/if}

<style>
	.codigo {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 500;
		fill: var(--texto);
	}
	.pie {
		font-family: var(--fuente-texto);
		font-size: 11px;
		fill: var(--texto-tenue);
	}
	path,
	.circular {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.rail {
		stroke: var(--texto-tenue);
		stroke-width: 3;
	}
	.travesanos {
		stroke: var(--borde);
		stroke-width: 3;
		stroke-linecap: butt;
	}
	.rail.cortado {
		stroke-width: 2;
		stroke-dasharray: 0.1 6;
	}
	.rail.tomada {
		stroke: var(--laton);
		stroke-width: 4.5;
	}
	.rail.dejada {
		stroke: var(--borde);
		stroke-width: 2;
	}
	.cochera {
		stroke: var(--borde);
		stroke-width: 2.5;
	}
	.trole {
		stroke: var(--texto);
		stroke-width: 1.5;
	}
	.carroceria {
		fill: var(--marfil-esfera);
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	.franja {
		stroke: var(--cardenillo);
		stroke-width: 3;
		stroke-linecap: butt;
	}
	.ventana {
		fill: var(--tinta-esfera);
	}
	.rueda {
		fill: var(--tinta-esfera);
		stroke: var(--marfil-esfera);
		stroke-width: 1.5;
	}
	.chapa {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.chapa.activa {
		stroke: var(--laton);
		stroke-width: 2.5;
	}
	.chapa.falta {
		stroke: var(--error);
		stroke-width: 2.5;
	}
	.punta,
	.palanca {
		stroke: var(--texto);
		stroke-width: 2.5;
	}
	.pomo {
		fill: var(--laton);
		stroke: var(--texto);
		stroke-width: 1.5;
	}
	.poste {
		stroke: var(--borde);
		stroke-width: 3;
	}
	.letrero {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.letrero.activa {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.letrero.falta {
		fill: none;
		stroke-dasharray: 4 3;
	}
	.visto {
		stroke: var(--exito);
		stroke-width: 2.5;
	}
	.salto {
		stroke: var(--aviso);
		stroke-width: 2.5;
	}
	.anden {
		stroke: var(--borde);
		stroke-width: 5;
	}
	.paquete {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 1.5;
	}
	.paquete + .codigo {
		fill: var(--tinta-esfera);
		font-weight: 700;
	}
	.semaforo {
		fill: var(--baquelita);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.luz {
		fill: none;
		stroke: var(--baquelita-luz);
		stroke-width: 1.5;
	}
	/* Las luces lucen igual de día y de noche: van sobre una caja oscura. */
	.luz.verde {
		fill: #86e0a8;
		stroke: none;
	}
	.luz.roja {
		fill: #ff9a8f;
		stroke: none;
	}
	.signo {
		stroke: var(--baquelita);
		stroke-width: 2.2;
	}
	.duda {
		font-family: var(--fuente-codigo);
		font-size: 11px;
		font-weight: 700;
		fill: var(--marfil-esfera);
	}
</style>

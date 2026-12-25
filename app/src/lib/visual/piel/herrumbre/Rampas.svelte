<script lang="ts">
	// La piel «Herrumbre» de la mesa de las rampas (láminas L12 y L15): `enum`, `Option`, `Result`, `match`, `if let` y
	// `let … else`.
	//
	// Como en el resto de la lámina, cada estado tiene color, forma y texto:
	// - un selector: la aguja apunta a la posición del valor, y esa chapa va con el borde grueso;
	// - un apartado (`Option`): cerrado si todavía no se ha mirado, con un papel dentro si es `Some` y vacío si es
	//   `None`;
	// - un telegrama (`Result`): doblado si todavía no se ha leído; abierto, con sus renglones si es `Ok`, y con una franja a
	//   rayas y un triángulo de aviso si es `Err`;
	// - una rampa: gruesa si la ficha baja por ella, con una ✕ en la bandeja si no encaja, punteada si falta, y con un
	//   triángulo de aviso si no le llega ninguna;
	// - el portero de una condición `if`: la barrera, levantada solo si la deja pasar.
	import type { Nodo } from '#lib/nucleo/laminas.ts';
	import { apretado } from './medidas.ts';

	let { nodo }: { nodo: Nodo } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza);

	/** Hasta dónde gira la aguja a cada lado, en grados. */
	const GIRO = 115;
	const giro = (n: number, de: number) => (de < 2 ? 0 : -GIRO + (2 * GIRO * n) / (de - 1));
	/** `Roja(u32)` son `Roja` y lo que lleva dentro, `(u32)`. */
	function partida(texto: string): [string, string] {
		const corte = texto.search(/[({]/);
		return corte < 0 ? [texto, ''] : [texto.slice(0, corte), texto.slice(corte)];
	}
</script>

{#if p.clase === 'selector'}
	<rect class="chapa" width={w} height={h} rx="6" />
	<text class="nombre" x="10" y="18">{p.titulo}</text>
	{#if p.titulo.startsWith('Result<')}
		<g transform="translate(10 30)">
			<path class="papel telegrama" d="M2 2h54v42h-54z" />
			{#if p.actual == null}
				<path class="pliegues" d="M2 2l27 21l27 -21M2 44l20 -26M56 44l-20 -26" />
			{:else if p.actual === 0}
				<path class="renglones" d="M9 12h40M9 20h40M9 28h26" />
			{:else}
				<path class="franja" d="M3 9h52" />
				<path class="franja rayada" d="M3 9h52" />
				<path class="renglones" d="M9 24h20M9 32h16" />
				<path class="triangulo" d="M44 19l9 17h-18z" />
				<path class="signo" d="M44 25v5m0 3v.5" />
			{/if}
		</g>
	{:else if p.apartado}
		<g transform="translate(10 28)">
			<rect class="buzon" width="54" height="46" rx="4" />
			{#if p.actual == null}
				<path class="hoja" d="M5 5h44v36H5z" />
				<circle class="pomo" cx="42" cy="23" r="3" />
			{:else}
				<path class="hueco" d="M5 5h44v36H5z" />
				<path class="hoja abierta" d="M49 5l9 6v36l-9 -6" />
				{#if p.actual === 0}
					<path class="papel" d="M14 14h26v20H14z" />
					<path class="renglones" d="M18 20h18M18 25h18M18 30h10" />
				{:else}
					<text class="nada" x="27" y="28" text-anchor="middle">vacío</text>
				{/if}
			{/if}
		</g>
	{:else}
		<g transform="translate(38 53)">
			<circle class="esfera" r="26" />
			{#each p.posiciones as _, n (n)}
				<path class="marca" d="M0 -24v5" transform="rotate({giro(n, p.posiciones.length)})" />
			{/each}
			{#if p.actual != null}
				<g class="gira" style:transform="rotate({giro(p.actual, p.posiciones.length)}deg)">
					<path class="flecha" d="M0 -19l5 12v12h-10v-12z" />
				</g>
			{:else}
				<circle class="tapon" r="7" />
			{/if}
		</g>
	{/if}
	{#each p.posiciones as c, n (n)}
		{@const [nombre, dentro] = partida(c.texto)}
		<rect
			class={['posicion', { actual: p.actual === n }]}
			x={c.x}
			y={c.y}
			width={c.ancho}
			height="24"
			rx="4"
		/>
		<text class="codigo" x={c.x + c.ancho / 2} y={c.y + 16.5} text-anchor="middle"
			>{nombre}<tspan class="dentro">{dentro}</tspan></text
		>
	{/each}
{:else if p.clase === 'boca'}
	<path class="embudo" d="M0 4h30l-5 16v{h - 16}M0 4l5 16v{h - 16}" />
	<text class="codigo" x="42" y="18">{p.rotulo}</text>
	<text
		class={p.valor ? 'codigo cae' : 'pie'}
		x="42"
		y="37"
		textLength={apretado(p.valor ?? '', 7.8, w - 46)}
		lengthAdjust="spacingAndGlyphs">{p.valor ?? 'todavía no cae ninguna ficha'}</text
	>
{:else if p.clase === 'rampa'}
	{@const activa = p.estado === 'activa'}
	{@const falta = p.estado === 'falta'}
	<rect class={['chapa', p.estado]} x="32" width={w - 32} height={h} rx="6" />
	{#if !falta}
		<path class={['tubo', { recorrida: p.recorrida }]} d="M15 0V{activa || p.ultima ? h - 11 : h + 4}" />
		{#if activa && !p.ultima}<path class="tubo" d="M15 {h - 6}V{h + 4}" />{/if}
		<path class={['carril', p.estado]} d="M20 {h - 11}L{w - 40} {h - 6}" />
	{/if}
	{#each p.titulo as renglon, i (i)}
		<text class="codigo" x="42" y={18 + 18 * i}>{renglon}</text>
	{/each}
	{#each p.detalle as renglon, i (i)}
		<text class={['pie', { sale: activa }]} x="42" y={16 + 18 * p.titulo.length + 15 * i}>{renglon}</text>
	{/each}
	{#if p.portero}
		<path class="poste" d="M{w - 50} {h - 7}v-28" />
		<path class="barrera" d={activa ? `M${w - 50} ${h - 28}l-20 -14` : `M${w - 50} ${h - 24}h-32`} />
		<path class="rayas" d={activa ? `M${w - 50} ${h - 28}l-20 -14` : `M${w - 50} ${h - 24}h-32`} />
	{/if}
	{#if falta}
		<text class="duda" x={w - 22} y={h / 2 + 7} text-anchor="middle">?</text>
	{:else}
		{#if p.resto}
			<path class="cajon" d="M{w - 41} {h - 31}v26h37v-26M{w - 41} {h - 14}h37" />
		{:else}
			<path class="bandeja" d="M{w - 40} {h - 22}q1 17 18 17t18 -17" />
		{/if}
		{#if p.estado === 'mal'}
			<path class="aspa" d="M{w - 27} {h - 32}l10 10m0 -10l-10 10" />
		{:else if p.estado === 'apagada'}
			<path class="triangulo" d="M{w - 22} {h - 40}l11 19h-22z" />
			<path class="signo" d="M{w - 22} {h - 34}v6m0 3v.5" />
		{/if}
	{/if}
{:else if p.clase === 'salida'}
	<path class={['tubo', { recorrida: p.de_largo }]} d="M15 0V6" />
	<path class="punta" d="M8 {h - 3}h14" />
	<text class="pie" x="42" y={h / 2 + 5}>{p.de_largo ? 'no encaja: sigue de largo' : 'lo que no encaje, de largo'}</text>
{:else if p.clase === 'ficha'}
	<circle class="ficha" cx={w / 2} cy={h / 2} r={w / 2 - 1.5} />
	<circle class="canto" cx={w / 2} cy={h / 2} r={w / 2 - 3.5} />
	<circle class="centro" cx={w / 2} cy={h / 2} r="5.5" />
{/if}

<style>
	.nombre,
	.codigo {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 500;
		fill: var(--texto);
	}
	.nombre {
		font-weight: 700;
	}
	.dentro {
		fill: var(--texto-tenue);
	}
	.cae {
		font-weight: 700;
	}
	.pie,
	.nada {
		font-family: var(--fuente-texto);
		font-size: 12px;
		fill: var(--texto-tenue);
	}
	.nada {
		font-size: 11px;
		font-style: italic;
	}
	.sale {
		font-family: var(--fuente-codigo);
		fill: var(--texto);
	}
	path {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.chapa {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.chapa.activa {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.chapa.falta {
		fill: none;
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	.chapa.apagada {
		stroke-dasharray: 2 4;
	}
	.esfera,
	.buzon {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 2;
	}
	.marca {
		stroke: var(--texto-tenue);
		stroke-width: 2;
	}
	.flecha {
		fill: var(--laton);
		stroke: var(--esmalte-alto);
		stroke-width: 1;
	}
	.tapon {
		fill: var(--borde);
	}
	.gira {
		transition: transform var(--dur-media, 320ms) var(--curva-mecanica, cubic-bezier(0.5, 0, 0.1, 1));
	}
	.hoja {
		fill: var(--esmalte-alto);
		stroke: var(--laton);
		stroke-width: 2;
	}
	.pomo {
		fill: var(--laton);
	}
	.hueco {
		fill: var(--pizarra);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.papel {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 1.5;
	}
	.renglones,
	.pliegues {
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	.pliegues {
		opacity: 0.6;
	}
	.papel.telegrama {
		fill: var(--marfil-esfera);
		stroke: var(--tinta-esfera);
	}
	.franja {
		stroke: var(--marfil-esfera);
		stroke-width: 9;
		stroke-linecap: butt;
	}
	.franja.rayada {
		stroke: var(--granate);
		stroke-dasharray: 6 5;
	}
	.posicion {
		fill: var(--pizarra);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.posicion.actual {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.embudo {
		stroke: var(--texto-tenue);
		stroke-width: 2;
	}
	.tubo {
		stroke: var(--borde);
		stroke-width: 9;
		stroke-linecap: butt;
	}
	.tubo.recorrida {
		stroke: var(--laton);
	}
	.carril {
		stroke: var(--borde);
		stroke-width: 3;
	}
	.carril.activa {
		stroke: var(--laton);
		stroke-width: 5;
	}
	.carril.apagada {
		stroke-dasharray: 0.1 7;
	}
	.bandeja,
	.cajon {
		stroke: var(--texto-tenue);
		stroke-width: 2.5;
	}
	.poste {
		stroke: var(--texto-tenue);
		stroke-width: 3.5;
	}
	.barrera {
		stroke: var(--texto);
		stroke-width: 6;
		stroke-linecap: butt;
	}
	.rayas {
		stroke: var(--error);
		stroke-width: 6;
		stroke-linecap: butt;
		stroke-dasharray: 5 5;
	}
	.aspa {
		stroke: var(--error);
		stroke-width: 3;
	}
	.triangulo {
		fill: var(--pizarra);
		stroke: var(--aviso);
		stroke-width: 2.2;
	}
	/* Encima del papel de un telegrama, los colores del papel. */
	.telegrama ~ .triangulo {
		fill: none;
		stroke: var(--granate);
	}
	.telegrama ~ .signo {
		stroke: var(--granate);
	}
	.signo {
		stroke: var(--texto);
		stroke-width: 2.2;
	}
	.punta {
		stroke: var(--texto-tenue);
		stroke-width: 2;
	}
	.duda {
		font-family: var(--fuente-codigo);
		font-size: 20px;
		font-weight: 700;
		fill: var(--error);
	}
	/* Una ficha de casino: el canto a trozos y el centro liso. */
	.ficha {
		fill: var(--marfil-esfera);
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	.canto {
		fill: none;
		stroke: var(--tinta-esfera);
		stroke-width: 4;
		stroke-dasharray: 5 5;
	}
	.centro {
		fill: var(--laton);
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	:global(.al-final) .gira,
	:global([data-movimiento='reducido']) .gira,
	:global([data-movimiento='ninguno']) .gira {
		transition: none;
	}
	@media (prefers-reduced-motion: reduce) {
		:global(:root:not([data-movimiento])) .gira {
			transition: none;
		}
	}
</style>

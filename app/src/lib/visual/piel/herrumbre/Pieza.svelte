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
	// - taquilla vaciada: solo contorno punteado; la de una hipótesis o de otra ejecución, a trazos;
	// - un estante: cada hueco sobre su balda, y los libres, a trazos;
	// - un guardarropa: cada resguardo, con su agujero, y al lado el abrigo, en su percha;
	// - lo que falta (una puerta, un gremio, la posición 3 de un *array* de 3): punteado; lo que sale
	//   mal, con una ✕;
	// - un taller: cada ventanilla, un arco; el mostrador de salida, una mesa; una fotocopia, dos hojas;
	//   la caja vacía `()`, una caja abierta;
	// - un telegrama (`Result`): un papel, con una franja y un triángulo si trae un error; el tubo de `?`, con sus dos bridas, y
	//   a trazos y con una ✕ si no lleva a ninguna parte;
	// - una navaja (*closure*): abierta, y debajo lo que lleva en el bolsillo; la cinta de la Conservera, en `Cinta.svelte`;
	// - la báscula: candado si se bloquea, flecha en redondo si da la vuelta, visto si cabe.
	import type { Nodo } from '#lib/nucleo/laminas.ts';
	import Cinta from './Cinta.svelte';
	import Ensayo from './Ensayo.svelte';
	import Firma from './Firma.svelte';
	import Gremio from './Gremio.svelte';
	import { apretado } from './medidas.ts';
	import Organigrama from './Organigrama.svelte';
	import Rampas from './Rampas.svelte';
	import Vias from './Vias.svelte';

	let { nodo, prefijo }: { nodo: Nodo; prefijo: string } = $props();
	const p = $derived(nodo.pieza);
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	/** Las tarjetas de las cocheras (L04) tienen su propio dibujo. */
	const DE_LAS_VIAS = new Set(['via', 'tranvia', 'circuito', 'parada', 'aguja', 'anden']);
	/** Las de la mesa del casino (L12), también. */
	const DE_LAS_RAMPAS = new Set(['selector', 'boca', 'rampa', 'salida', 'ficha']);
	/** Y las de la cinta de la Conservera (L19). */
	const DE_LA_CINTA = new Set(['extremo', 'estacion', 'lata']);
	const UNIDADES = { bytes: ['byte', 'bytes'], huecos: ['hueco', 'huecos'], perchas: ['percha', 'perchas'] } as const;
	/** «2 de 4 huecos». Sin la capacidad comprobada, «2 huecos · capacidad: suficiente», si cabe en ese ancho. */
	function cuenta(t: { ocupado: number; capacidad: number | null; unidad: keyof typeof UNIDADES }, ancho: number) {
		const [una, varias] = UNIDADES[t.unidad];
		if (t.capacidad != null) return `${t.ocupado} de ${t.capacidad} ${t.capacidad === 1 ? una : varias}`;
		const corta = `${t.ocupado} ${t.ocupado === 1 ? una : varias}`;
		return t.ocupado > 0 && ancho >= 190 ? `${corta} · capacidad: suficiente` : corta;
	}
	/** El alto del renglón del nombre: debajo, si es un formulario, van sus campos. */
	const RENGLON = 48;
	/**
	 * El valor va centrado en el casillero. Si no cabe al lado de un tipo largo, como `(i32, char) · mut`, sube
	 * al renglón del nombre. Los anchos de letra son aproximados: medirlos obligaría a dibujar dos veces.
	 */
	const alturaDelValor = (tipo: string, valor: string, ancho: number) =>
		12 + tipo.length * 6.8 + 8 + valor.length * 8.6 + 12 > ancho ? 21 : 30;
	/**
	 * Dónde va el sello «Movido», para no tapar ni el nombre ni el tipo: entre los dos renglones si ninguno llega a él; si
	 * no, junto al más corto. Con los dos largos, abajo y un poco más a la derecha.
	 */
	function sitioDelSello(nombre: string, tipo: string, ancho: number): string {
		const llega = (texto: string, letra: number) => 12 + texto.length * letra > ancho - 120;
		if (!llega(nombre, 8.6)) return `${ancho - 116} ${llega(tipo, 7.2) ? 4 : 12}`;
		return llega(tipo, 7.2) ? `${ancho - 101} 26` : `${ancho - 116} 24`;
	}
	/** Dentro de cada byte, las 7 rayas que separan sus 8 compartimentos. */
	const rayas = (ancho: number, alto: number) =>
		[1, 2, 3, 4, 5, 6, 7].map((n) => `M${(ancho * n) / 8} 0v${alto}`).join('');
</script>

{#if p.clase === 'zona'}
	<!-- Su título lo pone el escenario, por encima de las flechas. -->
	<rect class="zona" width={w} height={h} rx="10" />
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
	<!-- Un tipo largo (`HashMap<i32, String>`) no deja sitio al `mut` antes de la llave: sube al renglón del nombre. -->
	{@const mutArriba = p.mutable && p.tipo.length > 12 && (p.tipo.length + 6) * 8 > w - 56}
	{@const tipo = p.mutable && !mutArriba ? `${p.tipo} · mut` : p.tipo}
	<!-- El dial de un `enum` ocupa el final del renglón. -->
	{@const tope = p.posicion ? w - 34 : w}
	<g class="casillero" class:movido class:sin-valor={sinValor} class:tapado={p.tapado}>
		<rect
			class="cuerpo"
			width={w}
			height={h}
			rx="4"
			fill={movido ? `url(#${prefijo}-rayado)` : undefined}
		/>
		<text class="nombre" x="12" y="21"
			>{p.nombre}{#if mutArriba}<tspan class="tipo">{' · mut'}</tspan>{/if}</text
		>
		<text class="tipo" x="12" y="39" textLength={apretado(tipo, 7.2, w - 20)} lengthAdjust="spacingAndGlyphs">{tipo}</text>
		{#if p.molde && p.tipo === 'char' && p.valor}
			<!-- Una ficha suelta: un solo carácter. -->
			<rect class="ficha" x={w - 54} y="7" width="42" height="34" rx="5" />
			<text class="valor" x={w - 33} y="30" text-anchor="middle">{p.valor}</text>
		{:else if p.valor != null && p.compuesto !== 'navaja'}
			<text class="valor" x={tope - 12} y={alturaDelValor(tipo, p.valor, p.posicion ? w - 44 : w)} text-anchor="end">{p.valor}</text>
		{/if}
		{#if p.posicion}
			{@const [cual, de] = p.posicion}
			<!-- Encima de un tipo largo, el dibujo sube al renglón del nombre. -->
			<g transform="translate({w - 26} {tipo.length * 7.2 > w - 56 ? 16 : 24})">
				{#if p.compuesto === 'telegrama'}
					<path class="papel telegrama" d="M-12 -9h24v18h-24z" />
					{#if cual === 0}
						<path class="letras" d="M-8 -4h16M-8 0h16M-8 4h9" />
					{:else}
						<path class="franja" d="M-12 -6h24" />
						<path class="alerta" d="M0 -3l6 10h-12z" />
					{/if}
				{:else if p.compuesto === 'apartado'}
					<path class="buzon" d="M-12 -9h24v18h-24z" />
					{#if cual === 0}<path class="papel" d="M-7 -5h14v10h-14z" />{/if}
				{:else}
					<circle class="buzon" r="13" />
					<path class="punta" d="M0 -10l4 8h-8z" transform="rotate({de < 2 ? 0 : -115 + (230 * cual) / (de - 1)})" />
				{/if}
			</g>
		{/if}
		{#if p.compuesto === 'navaja' && !movido}
			<!-- Una *closure*: la navaja, abierta, con su bolsillo debajo. -->
			<g class="navaja" transform="translate({w - 46} 14)">
				<path class="hoja" d="M16 9L31 -4q3 6 -5 13z" />
				<rect class="mango" y="6" width="22" height="9" rx="4.5" />
				<path class="remache" d="M4.5 10.5h.1M17.5 10.5h.1" />
			</g>
		{/if}
		{#if p.compuesto}
			<line class="separa" x1="0" x2={w} y1={RENGLON} y2={RENGLON} />
		{/if}
		{#if p.molde}
			{@const m = p.molde}
			{@const fin = m.bytes.at(-1)}
			<line class="separa" x1="0" x2={w} y1={m.y} y2={m.y} />
			{#each m.renglones as renglon, i (i)}
				<text class="tipo" x="12" y={m.y + 17 + 16 * i}>{renglon}</text>
			{/each}
			{#each m.bytes as byte, i (i)}
				<g transform="translate({byte.x} {byte.y})">
					<rect class="byte" width={byte.ancho} height="16" rx="2" />
					{#each m.bits ?? '' as bit, n (n)}
						{#if bit === '1'}
							<rect class="uno" x={(byte.ancho * n) / 8} width={byte.ancho / 8} height="16" />
						{/if}
					{/each}
					<path class="separa" d={rayas(byte.ancho, 16)} />
				</g>
			{/each}
			{#if m.bits && fin}
				<text class="tipo bits" x={fin.x + fin.ancho + 7} y={fin.y + 12}>{m.bits}</text>
			{/if}
			{#if m.regla && fin}
				{@const r = m.regla}
				<g class="regla" transform="translate({r.x} {fin.y + 11})">
					<path d="M0 -6v12M0 0h{r.ancho}M{r.ancho} -6v12M{r.ancho / 4} -3v6M{r.ancho / 2} -3v6M{(r.ancho * 3) / 4} -3v6" />
					{#if typeof r.aguja === 'number'}
						<path class="aguja" d="M{r.aguja} 0l-5 -11h10z" />
					{/if}
				</g>
			{/if}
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
			<g class="sello" transform="translate({sitioDelSello(p.nombre, tipo, w)}) rotate(-4)">
				<rect width="70" height="24" rx="3" />
				<text x="35" y="17" text-anchor="middle">Movido</text>
			</g>
		{/if}
	</g>
{:else if p.clase === 'campo'}
	<g class="campo" class:movido={p.movido}>
		<rect width={w} height={h} rx="3" fill={p.movido ? `url(#${prefijo}-rayado)` : undefined} />
		<text class="nombre-campo" x="8" y="18">{p.nombre}</text>
		{#if p.movido}
			<text class="entregado" x={w - 8} y="18" text-anchor="end">movido</text>
		{:else if p.valor != null}
			<text class="letra" x={w - 8} y="18" text-anchor="end">{p.valor}</text>
		{/if}
	</g>
{:else if p.clase === 'casilla'}
	<g class="casilla" class:falta={!p.valor}>
		<rect width={w} height={h} rx="3" />
		<text class="posicion" x="8" y="16">{p.etiqueta}</text>
		{#if p.tipo}<text class="tipo" x={w - 8} y="16" text-anchor="end">{p.tipo}</text>{/if}
		{#if p.valor}
			<text class="valor" x={w / 2} y="38" text-anchor="middle">{p.valor}</text>
		{:else}
			<text x={w / 2} y="37" text-anchor="middle">no existe</text>
		{/if}
	</g>
{:else if p.clase === 'bascula'}
	<g class="bascula" class:bloqueada={p.como === 'bloqueada'}>
		<rect class="caja" width={w} height={h} rx="8" />
		<text class="titulo-zona" x="10" y="19">Báscula de {p.variable} ({p.tipo})</text>
		{#each p.ruedas as cifra, i (i)}
			<g transform="translate({10 + 26 * i} 28)">
				<rect class="rueda" width="24" height="40" rx="3" />
				<path class="separa" d="M1 7h22M1 33h22" />
				<text class="cifra" x="12" y="27" text-anchor="middle">{cifra}</text>
			</g>
		{/each}
		{#each p.renglones as renglon, i (i)}
			<text class="letra" x={20 + 26 * p.ruedas.length} y={43 + 18 * i}>{renglon}</text>
		{/each}
		<g class="como" transform="translate({w - 28} 6)">
			{#if p.como === 'bloqueada'}
				<path d="M3 9h12v8H3zM6 9V6a3 3 0 0 1 6 0v3" />
			{:else if p.como === 'da_la_vuelta'}
				<path d="M15 9a6 6 0 1 1-2 -4.5M14 1v4h-4" />
			{:else if p.como === 'cabe'}
				<path d="M3 9l4 5l8 -10" />
			{/if}
		</g>
	</g>
{:else if p.clase === 'puesto'}
	{@const vacia = p.valor === '()'}
	<g class="puesto">
		<rect class="caja" width={w} height={h} rx="5" />
		<text class="letra" x={w / 2} y="16" text-anchor="middle">{p.rotulo}</text>
		{#if p.entrada}
			<path class="hueco" d="M10 {h - 5}V34q0 -11 12 -11H{w - 22}q12 0 12 11V{h - 5}z" />
		{:else}
			<path class="mesa" d="M6 {h - 14}H{w - 6}M14 {h - 14}V{h - 4}M{w - 14} {h - 14}V{h - 4}" />
		{/if}
		{#if vacia}
			<path class="caja-vacia" d="M{w / 2 - 15} 29v19h30v-19M{w / 2 - 15} 29l-7 -6M{w / 2 + 15} 29l7 -6" />
			<text class="letra" x={w / 2} y="42" text-anchor="middle">()</text>
		{:else if p.valor}
			{#if p.copia}
				<use class="fotocopia" href="#{prefijo}-fotocopia" x="16" y="32" width="24" height="24" />
			{/if}
			<text class="valor" x={w / 2 + (p.copia ? 14 : 0)} y={p.entrada ? 50 : 46} text-anchor="middle"
				>{p.valor}</text
			>
		{/if}
	</g>
{:else if p.clase === 'taquilla'}
	{@const vaciada = p.estado.estado === 'vaciada'}
	{@const estante = p.unidad === 'huecos'}
	{@const guardarropa = p.unidad === 'perchas' && !vaciada}
	<g class="taquilla" class:vaciada class:supuesta={p.numero === 0}>
		<rect class="cuerpo" width={w} height={h} rx="3" />
		<text class="numero" x="6" y="15">{p.numero === 0 ? '?' : String(p.numero).padStart(2, '0')}</text>
		{#each p.celdas as c, i (i)}
			{@const abrigo = guardarropa && i % 2 === 1}
			<rect class="celda" class:libre={estante && i >= p.ocupado} x={c.x} y={c.y} width={c.ancho} height="22" />
			{#if guardarropa && !abrigo}
				<!-- El resguardo: una chapa con su agujero. -->
				<path class="chapa" d="M{c.x + 7} {c.y + 3}h{c.ancho - 10}v16h-{c.ancho - 10}l-4 -4v-8z" />
				<circle class="ojal" cx={c.x + 9} cy={c.y + 11} r="1.8" />
			{:else if abrigo}
				<path class="percha" d="M{c.x + 5} {c.y + 16}l7 -6l7 6zM{c.x + 12} {c.y + 10}v-2a2 2 0 1 0 -2 -2" />
			{:else if estante && !vaciada}
				<path class="balda" d="M{c.x} {c.y + 21}h{c.ancho}" />
			{/if}
			<text class="letra" class:en-chapa={guardarropa && !abrigo} x={c.x + c.ancho / 2 + (guardarropa ? 7 : 0)} y={c.y + 16} text-anchor="middle"
				>{c.texto}</text
			>
		{/each}
		{#if estante && !vaciada}
			<!-- Arriba: a un hueco se le mira por debajo, y la flecha taparía la cuenta. -->
			{@const van = cuenta(p, w - 30)}
			<text class="pie" x={w - 6} y="15" text-anchor="end" textLength={apretado(van, 5.3, w - 32)} lengthAdjust="spacingAndGlyphs">{van}</text>
			{#if p.ocultos > 0}<text class="pie" x="6" y={h - 6}>y {p.ocultos} más</text>{/if}
		{:else}
			<text class="pie" x="6" y={h - 6}>
				{vaciada ? 'vaciada' : cuenta(p, w)}
				{#if p.ocultos > 0}· y {p.ocultos} más{/if}
			</text>
		{/if}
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
		{#if p.hilo}<text class="hilo" x={w / 2} y="-3" text-anchor="middle">{p.hilo}</text>{/if}
	</g>
{:else if p.clase === 'ventanilla'}
	<!-- Donde empieza entra, y donde acaba no: el borde izquierdo es continuo, y el derecho, de puntos. -->
	<g class="ventanilla {p.tipo}">
		<path d="M-2 -2h{w + 4}M-2 {h + 2}h{w + 4}" />
		<path class="empieza" d="M-2 -3.5v{h + 7}" />
		<path class="acaba" d="M{w + 2} 1v{h - 1}" />
	</g>
{:else if p.clase === 'rotulo'}
	<g class="rotulo-esmaltado">
		<rect width={w} height={h} rx="3" />
		{#each p.celdas as c, i (i)}
			<!-- Un tramo de cinta de teletipo: una letra en cada casilla y los agujeros de arrastre. -->
			{#if i > 0}<path class="separa" d="M{c.x} 0v{h}" />{/if}
			<circle class="agujero" cx={c.x + c.ancho / 2} cy="3.5" r="1.3" />
			<circle class="agujero" cx={c.x + c.ancho / 2} cy={h - 3.5} r="1.3" />
			<text class="letra" x={c.x + c.ancho / 2} y={h / 2 + 4.5} text-anchor="middle">{c.texto}</text>
		{:else}
			<text class="letra" x="8" y={h / 2 + 5}>{p.texto}</text>
		{/each}
	</g>
{:else if DE_LAS_RAMPAS.has(p.clase)}
	<Rampas {nodo} />
{:else if p.clase === 'despacho' || p.clase === 'camino'}
	<Organigrama {nodo} />
{:else if p.clase === 'gremio'}
	<Gremio {nodo} />
{:else if p.clase === 'firma'}
	<Firma {nodo} />
{:else if p.clase === 'tarjeta' && DE_LAS_VIAS.has(p.tarjeta)}
	<Vias {nodo} />
{:else if p.clase === 'tarjeta' && p.tarjeta === 'ensayo'}
	<Ensayo {nodo} />
{:else if p.clase === 'tarjeta' && DE_LA_CINTA.has(p.tarjeta)}
	<Cinta {nodo} {prefijo} />
{:else if p.clase === 'tarjeta' && p.tarjeta === 'tubo'}
	<!-- El tubo neumático: baja al mostrador de quien llamó o, si la firma no promete nada, se queda sin salida. -->
	<g class="tubo {p.estado}">
		<path class="cuerpo-tubo" d="M7 0H{w - 7}V{h}H7z" />
		{#if p.estado === 'falta'}
			<path class="aspa" d="M{w - 24} {h / 2 - 5}l10 10m0 -10l-10 10" />
		{:else}
			<path class="flecha-tubo" d="M{w - 28} {h / 2 - 5}h8v5h5l-9 9l-9 -9h5z" />
		{/if}
		<path class="brida" d="M1.5 -2h7v{h + 4}h-7zM{w - 8.5} -2h7v{h + 4}h-7z" />
		{#each p.titulo as renglon, i (i)}
			<text class="letra" x="16" y={18 + 18 * i} textLength={apretado(renglon, 7.8, w - 50)} lengthAdjust="spacingAndGlyphs"
				>{renglon}</text
			>
		{/each}
	</g>
{:else if p.clase === 'tarjeta'}
	<g class="tarjeta {p.estado}">
		<rect width={w} height={h} rx="5" />
		{#each p.titulo as renglon, i (i)}
			<text class="letra" x="8" y={18 + 18 * i}>{renglon}</text>
		{/each}
		{#each p.detalle as renglon, i (i)}
			<text class="pie" x="8" y={17 + 18 * p.titulo.length + 15 * i}>{renglon}</text>
		{/each}
		{#if p.estado === 'mal'}
			<path class="aspa" d="M{w - 16} 7 l9 9 m0 -9 l-9 9" />
		{:else if p.estado === 'bien'}
			<path class="visto" d="M{w - 17} 11 l4 5 l7 -9" />
		{/if}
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
		stroke: var(--mem-dueno);
		stroke-width: 3;
	}
	.casillero:not(.movido) .cuerpo {
		fill: var(--esmalte-alto);
	}
	/* Lo movido va rayado, y sus letras llevan un cerco del color del fondo para que se lean encima. */
	.casillero.movido .cuerpo {
		stroke: var(--mem-movido);
		stroke-width: 1.5;
	}
	.movido :is(.nombre, .tipo, .nombre-campo, .entregado) {
		paint-order: stroke;
		stroke: var(--pizarra);
		stroke-width: 6px;
		stroke-linejoin: round;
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
	.separa {
		stroke: color-mix(in srgb, var(--borde) 60%, transparent);
	}
	.ficha {
		fill: var(--pizarra);
		stroke: var(--laton);
		stroke-width: 2;
	}
	.buzon {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.5;
	}
	.papel {
		fill: var(--placa);
		stroke: var(--placa-canto);
	}
	.punta {
		fill: var(--laton);
	}
	.navaja .hoja {
		fill: var(--texto-tenue);
	}
	.navaja .mango {
		fill: var(--granate);
		stroke: var(--laton);
		stroke-width: 1.2;
	}
	.navaja .remache {
		stroke: var(--laton);
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.letras {
		fill: none;
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	.papel.telegrama {
		fill: var(--marfil-esfera);
		stroke: var(--tinta-esfera);
	}
	.franja {
		fill: none;
		stroke: var(--granate);
		stroke-width: 5;
		stroke-dasharray: 4 3;
	}
	.alerta {
		fill: none;
		stroke: var(--granate);
		stroke-width: 1.5;
		stroke-linejoin: round;
	}
	.byte {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.5;
	}
	.uno {
		fill: var(--laton);
	}
	.regla path {
		fill: none;
		stroke: var(--texto-tenue);
		stroke-width: 1.5;
	}
	.regla .aguja {
		fill: var(--laton);
		stroke: var(--esmalte-alto);
		stroke-width: 1;
	}
	.casilla rect {
		fill: var(--pizarra);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.casilla.falta rect {
		fill: none;
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	.posicion {
		font-family: var(--fuente-codigo);
		font-weight: 600;
	}
	.bascula .caja {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.bascula.bloqueada .caja {
		stroke: var(--error);
		stroke-width: 2.5;
	}
	.rueda {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.5;
	}
	.cifra {
		font-family: var(--fuente-codigo);
		font-size: 20px;
		font-weight: 600;
		fill: var(--texto);
	}
	.como path {
		fill: none;
		stroke: var(--texto);
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.puesto .caja {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.hueco {
		fill: var(--pizarra);
		stroke: var(--laton);
		stroke-width: 2;
	}
	:is(.mesa, .caja-vacia, .fotocopia) {
		fill: none;
		stroke: var(--laton);
		stroke-width: 2.5;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.fotocopia {
		stroke-width: 2;
	}
	.agujero {
		fill: var(--mem-compartido);
	}
	.campo:not(.movido) rect {
		fill: var(--pizarra);
	}
	.campo rect {
		stroke: color-mix(in srgb, var(--borde) 60%, transparent);
	}
	.campo.movido rect {
		stroke: var(--mem-movido);
	}
	.nombre-campo {
		font-family: var(--fuente-codigo);
	}
	.entregado {
		font-weight: 700;
		fill: var(--granate-texto);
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
	.taquilla.supuesta .cuerpo {
		stroke-width: 2;
		stroke-dasharray: 7 4;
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
	.taquilla.vaciada .celda,
	.celda.libre {
		stroke-dasharray: 2 3;
		fill: none;
	}
	.balda {
		stroke: var(--laton);
		stroke-width: 2.5;
	}
	.chapa {
		fill: var(--placa);
		stroke: var(--placa-canto);
	}
	.ojal {
		fill: var(--pizarra);
	}
	.percha {
		fill: none;
		stroke-linejoin: round;
		stroke: var(--laton);
		stroke-width: 1.8;
		stroke-linecap: round;
	}
	.letra {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		fill: var(--texto);
	}
	.letra.en-chapa {
		font-weight: 700;
		fill: var(--sobre-placa);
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
	.hilo {
		font-family: var(--fuente-codigo);
		font-weight: 700;
		fill: var(--laton);
	}
	.ventanilla {
		fill: none;
		stroke-width: 2.5;
	}
	.ventanilla.visita {
		stroke: var(--mem-compartido);
		stroke-dasharray: 5 3;
	}
	.ventanilla .empieza {
		stroke-width: 4;
		stroke-dasharray: none;
	}
	.ventanilla .acaba {
		stroke-width: 3;
		stroke-linecap: round;
		stroke-dasharray: 0.1 5;
	}
	.ventanilla.obra {
		stroke: var(--mem-mutable);
	}
	.rotulo-esmaltado rect {
		fill: var(--esmalte-alto);
		stroke: var(--mem-compartido);
		stroke-width: 1.5;
	}
	.tarjeta rect {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.tarjeta.activa rect {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.tarjeta.falta rect {
		fill: none;
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	.tarjeta.mal rect {
		stroke: var(--error);
		stroke-width: 2.5;
	}
	.cuerpo-tubo {
		fill: var(--esmalte-alto);
		stroke: var(--laton);
		stroke-width: 3;
	}
	.brida,
	.flecha-tubo {
		fill: var(--laton);
	}
	.tubo.falta .cuerpo-tubo {
		fill: none;
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	.tubo.falta .brida {
		fill: var(--texto-tenue);
	}
	.aspa,
	.visto {
		fill: none;
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.aspa {
		stroke: var(--error);
	}
	.visto {
		stroke: var(--mem-dueno);
	}
	.pase.caducado {
		opacity: 0.4;
	}
</style>

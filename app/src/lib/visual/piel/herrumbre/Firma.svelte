<script lang="ts">
	// La piel «Herrumbre» de la Torre del Reloj (lámina L17): la firma de una función y sus hilos de latón.
	//
	// - A la izquierda, los pases que entran, cada uno con una anilla; a la derecha, la del que sale. Encima de cada una, el
	//   nombre de su hilo. Un parámetro que no es un pase no lleva anilla.
	// - Una anilla a trazos todavía no tiene hilo. El de latón que las une dice de quién depende la salida.
	// - Debajo, los tres sellos del Escribano: de lacre los puestos, en hueco los que no tocan, a trazos los que faltan.
	// - Lo que el cuerpo devuelve va enmarcado y con una flecha. Si no lleva el hilo de la salida, a trazos, con una ✕.
	import type { Cabo, Nodo } from '#lib/nucleo/laminas.ts';
	import { apretado } from './medidas.ts';

	let { nodo }: { nodo: Nodo } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza);

	// Los altos son los de `crates/memoria/src/disponer/sellos.rs`.
	const CABECERA = 30;
	const CABO = 34;
	const RENGLON = 24;

	const entra = $derived(Math.round(w * 0.51));
	const sale = $derived(Math.round(w * 0.68));
	const alto = (i: number) => CABECERA + CABO * i + 22;

	/** La curva que va de la anilla que está en `y` a la de la salida, en `fin`. */
	function hilo(y: number, fin: number): string {
		const medio = (entra + sale) / 2;
		return `M${entra + 6} ${y}C${medio} ${y} ${medio} ${fin} ${sale - 6} ${fin}`;
	}
	const atado = (c: Cabo, salida: Cabo | null) => c.hilos.some((uno) => salida?.hilos.includes(uno));

	const SELLOS = [
		['Cada pase que entra, con su propio hilo', 'Cada pase, con su hilo'],
		['Si solo entra un hilo, la salida va con él', 'Uno solo: la salida, con él'],
		['Si entra &self, la salida va con self', 'Con &self: la salida, con él']
	] as const;
	const ESTADOS = { pendiente: '', puesto: 'puesto', no_toca: 'no toca' } as const;
</script>

{#if p.clase === 'firma'}
	{@const filas = Math.max(1, p.cabos.length)}
	{@const fin = CABECERA + (CABO * filas) / 2 + 5}
	{@const debajo = CABECERA + CABO * filas + 10}
	<rect class={['chapa', p.estado]} width={w} height={h} rx="6" />
	<!-- Un carrete de hilo. -->
	<path class="carrete" d="M13 6h18M13 24h18M16 6v18M28 6v18" />
	<path class="vuelta" d="M16 11l12 -2M16 15l12 -2M16 19l12 -2M16 22.5l12 -2" />
	<text class="codigo" x="42" y="20" textLength={apretado(p.titulo, 7.9, w - 52)} lengthAdjust="spacingAndGlyphs">{p.titulo}</text>
	{#each p.cabos as c, i (i)}
		{@const y = alto(i)}
		{@const falta = c.sueltos > 0 && p.estado === 'mal'}
		{#if c.pase}
			{#if c.sale === false}
				<path class="hilo mal" d={hilo(y, fin)} />
				<path class="aspa" d="M{(entra + sale) / 2 - 5} {(y + fin) / 2 - 5}l10 10m0 -10l-10 10" />
			{:else if atado(c, p.salida)}
				<path class="hilo" class:sale={c.sale} d={hilo(y, fin)} />
			{:else if c.hilos.length > 0}
				<!-- Un hilo suyo, que no va a ninguna parte. -->
				<path class="hilo" d="M{entra + 6} {y}q9 0 11 7" />
			{/if}
		{/if}
		<g class={['cabo', { sale: c.sale !== null, mal: c.sale === false || falta }]}>
			<rect class="etiqueta" x="10" y={y - 12} width={entra - 22} height="24" rx="4" />
			{#if c.sale !== null}<path class="punta" d="M3 {y - 5}l7 5l-7 5z" />{/if}
			<text class={['codigo', { tenue: !c.pase }]} x="17" y={y + 4.5} textLength={apretado(c.texto, 7.9, entra - 36)} lengthAdjust="spacingAndGlyphs"
				>{c.texto}</text
			>
			{#if c.pase}
				<circle class="anilla" class:suelta={c.sueltos > 0} cx={entra} cy={y} r="5.5" />
				<text class="nombre" x={entra} y={y - (falta ? 11 : 9)} text-anchor="middle">{falta ? '¿?' : c.hilos.join(' ')}</text>
			{/if}
		</g>
	{/each}
	{#if p.salida}
		{@const s = p.salida}
		{@const falta = s.sueltos > 0 && p.estado === 'mal'}
		<g class={['cabo', { mal: falta }]}>
			<rect class="etiqueta" x={sale + 11} y={fin - 12} width={w - sale - 20} height="24" rx="4" />
			<text class={['codigo', { tenue: !s.pase }]} x={sale + 16} y={fin + 4.5} textLength={apretado(s.texto, 7.9, w - sale - 30)} lengthAdjust="spacingAndGlyphs"
				>{s.texto}</text
			>
			{#if s.pase}
				<circle class="anilla" class:suelta={s.sueltos > 0} cx={sale} cy={fin} r="5.5" />
				<text class="nombre" x={sale} y={fin - (falta ? 11 : 9)} text-anchor="middle">{falta ? '¿?' : s.hilos.join(' ')}</text>
			{/if}
		</g>
	{/if}
	{#if p.sellos.length > 0}<path class="separa" d="M10 {debajo - 4}H{w - 10}" />{/if}
	{#each p.sellos as sello, i (i)}
		{@const y = debajo + RENGLON * i + 12}
		<g class={['sello', sello]}>
			<circle class="lacre" cx="22" cy={y} r="9" />
			<text class="numero" x="22" y={y + 4.5} text-anchor="middle">{i + 1}</text>
			<text class="pie" x="40" y={y + 4}>{SELLOS[i]?.[w >= 360 ? 0 : 1]}</text>
			<text class="estado" x={w - 12} y={y + 4} text-anchor="end">{ESTADOS[sello]}</text>
		</g>
	{/each}
{/if}

<style>
	path {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.codigo {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 600;
		fill: var(--texto);
	}
	.codigo.tenue {
		font-weight: 500;
		fill: var(--texto-tenue);
	}
	.chapa {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.chapa.mal {
		stroke: var(--error);
		stroke-width: 2;
	}
	.carrete {
		stroke: var(--texto-tenue);
		stroke-width: 2.2;
	}
	.vuelta {
		stroke: var(--laton);
		stroke-width: 2;
	}
	.etiqueta {
		fill: var(--pizarra);
		stroke: var(--borde);
		stroke-width: 1;
	}
	.sale .etiqueta {
		stroke: var(--laton);
		stroke-width: 2;
	}
	.punta {
		fill: var(--laton);
	}
	.anilla {
		fill: var(--pizarra);
		stroke: var(--laton);
		stroke-width: 2.6;
	}
	.anilla.suelta {
		stroke: var(--texto-tenue);
		stroke-width: 1.8;
		stroke-dasharray: 3 2.4;
	}
	.nombre {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 700;
		fill: var(--laton);
	}
	.hilo {
		stroke: var(--laton);
		stroke-width: 2.4;
	}
	.hilo.sale {
		stroke-width: 4;
	}
	.hilo.mal {
		stroke: var(--error);
		stroke-dasharray: 6 5;
	}
	.aspa {
		stroke: var(--error);
		stroke-width: 3;
	}
	.mal :is(.etiqueta, .anilla) {
		stroke: var(--error);
	}
	.mal :is(.punta, .nombre) {
		fill: var(--error);
	}
	.separa {
		stroke: var(--borde);
		stroke-width: 1;
	}
	.lacre {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 1.2;
	}
	.numero {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 700;
		fill: var(--tinta-esfera);
	}
	.pie,
	.estado {
		font-family: var(--fuente-texto);
		font-size: 12px;
		fill: var(--texto);
	}
	.estado {
		font-style: italic;
		fill: var(--texto-tenue);
	}
	.puesto .estado {
		font-weight: 700;
		fill: var(--texto);
	}
	:is(.pendiente, .no_toca) .lacre {
		fill: none;
		stroke: var(--texto-tenue);
	}
	.pendiente .lacre {
		stroke-dasharray: 3 2.4;
	}
	:is(.pendiente, .no_toca) :is(.numero, .pie) {
		fill: var(--texto-tenue);
	}
</style>

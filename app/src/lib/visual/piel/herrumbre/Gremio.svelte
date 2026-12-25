<script lang="ts">
	// La piel «Herrumbre» del Barrio de los Gremios (lámina L16): *traits* y genéricos.
	//
	// Como en el resto de la lámina, cada estado tiene color, forma y texto:
	// - una insignia (`trait`): un escudo, con la lista de lo que hay que saber hacer;
	// - quien se examina (`impl … for …`): una figura, con el escudo puesto si aprueba;
	// - una oferta (`<T: …>`): un cartel colgado de dos clavos, con lo que se usa dentro;
	// - una copia tallada del molde: una llave recién cortada;
	// - cada habilidad: una casilla vacía si la pide la insignia, marcada si está demostrada, con un escudo si ya viene hecha,
	//   y a trazos con una ✕ si falta. La que se usa en el paso va enmarcada y con una flecha.
	import type { Nodo } from '#lib/nucleo/laminas.ts';
	import { apretado } from './medidas.ts';

	let { nodo }: { nodo: Nodo } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza);

	const ESCUDO = 'M12 1l9 3v7q0 8 -9 12q-9 -4 -9 -12V4z';

	/** Lo que se lee a la derecha de una habilidad. Con poco sitio, más corto. */
	function rotulo(como: string, de: string, ancho: number): string {
		const cabe = ancho >= 280;
		switch (como) {
			case 'pide':
				return cabe ? 'hay que demostrarlo' : 'por demostrar';
			case 'de_serie':
				return cabe ? 'viene con la insignia' : 'viene hecho';
			case 'a_su_manera':
				return 'a su manera';
			case 'falta':
				return de === 'oferta' ? (cabe ? 'nadie lo ha prometido' : 'sin promesa') : 'sin demostrar';
			default:
				return '';
		}
	}
</script>

{#if p.clase === 'gremio'}
	{@const de = p.gremio}
	{@const primera = p.nota ? 46 : 30}
	<rect class={['chapa', p.estado, de]} width={w} height={h} rx={de === 'oferta' ? 2 : 6} />
	{#if de === 'oferta'}
		<circle class="clavo" cx="8" cy="7" r="2.2" />
		<circle class="clavo" cx={w - 8} cy="7" r="2.2" />
	{/if}
	<g transform="translate(12 4)">
		{#if de === 'insignia'}
			<path class="escudo" d={ESCUDO} />
			<path class="marca" d="M12 6v9M8.5 9.5h7" />
		{:else if de === 'gremial'}
			<circle class="figura" cx="12" cy="6.5" r="5" />
			<path class="figura" d="M2 23q0 -10 10 -10t10 10z" />
			{#if p.estado !== 'mal'}
				<path class="escudo" d={ESCUDO} transform="translate(6.6 13.4) scale(0.45)" />
			{/if}
		{:else if de === 'oferta'}
			<path class="papel" d="M4 3h16v19H4z" />
			<path class="renglones" d="M8 8h8M8 12h8M8 16h5" />
		{:else}
			<circle class="llave" cx="7" cy="12" r="4.5" />
			<path class="llave" d="M11.5 12H23M17 12v5M21 12v4" />
		{/if}
	</g>
	<text class="codigo" x="42" y="20" textLength={apretado(p.titulo, 7.9, w - 52)} lengthAdjust="spacingAndGlyphs">{p.titulo}</text>
	{#if p.nota}
		<text class="nota" x="42" y="37" textLength={apretado(p.nota, 6.4, w - 52)} lengthAdjust="spacingAndGlyphs">{p.nota}</text>
	{/if}
	{#each p.lista as habilidad, i (i)}
		{@const lado = rotulo(habilidad.como, de, w)}
		<g class={['habilidad', habilidad.como, { activa: habilidad.activa }]} transform="translate(0 {primera + 22 * i})">
			{#if habilidad.activa}
				<rect class="en-uso" x="6" y="1" width={w - 12} height="20" rx="4" />
				<path class="punta" d="M2 6l7 5l-7 5z" />
			{/if}
			<rect class="casilla" x="17" y="4.5" width="13" height="13" rx="2" />
			{#if habilidad.como === 'hecha' || habilidad.como === 'a_su_manera'}
				<path class="visto" d="M19.5 11l3 4l6 -9" />
			{:else if habilidad.como === 'de_serie'}
				<path class="escudo" d={ESCUDO} transform="translate(18 5.4) scale(0.46)" />
			{:else if habilidad.como === 'falta'}
				<path class="aspa" d="M20 7.5l7 7m0 -7l-7 7" />
			{/if}
			<text class="codigo" x="38" y="15.5" textLength={apretado(habilidad.nombre, 7.9, w - 52)} lengthAdjust="spacingAndGlyphs"
				>{habilidad.nombre}</text
			>
			{#if lado}<text class="pie" x={w - 12} y="15.5" text-anchor="end">{lado}</text>{/if}
		</g>
	{/each}
{/if}

<style>
	.codigo {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 600;
		fill: var(--texto);
	}
	.habilidad .codigo {
		font-weight: 500;
	}
	.nota,
	.pie {
		font-family: var(--fuente-texto);
		font-size: 12px;
		fill: var(--texto-tenue);
	}
	.pie {
		font-style: italic;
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
	.chapa.insignia {
		stroke: var(--laton);
		stroke-width: 2;
	}
	.chapa.oferta {
		stroke-dasharray: none;
	}
	.chapa.copia {
		fill: var(--pizarra);
	}
	.chapa.mal {
		stroke: var(--error);
		stroke-width: 2;
	}
	.clavo {
		fill: var(--laton);
	}
	.escudo {
		fill: var(--laton);
		stroke: var(--placa-canto);
		stroke-width: 1.2;
	}
	.marca {
		stroke: var(--tinta-esfera);
		stroke-width: 2;
	}
	.figura {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.8;
	}
	.papel {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 1.2;
	}
	.renglones {
		stroke: var(--tinta-esfera);
		stroke-width: 1.4;
	}
	.llave {
		fill: none;
		stroke: var(--laton);
		stroke-width: 2.4;
	}
	.casilla {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 1.6;
	}
	.falta .casilla {
		stroke: var(--error);
		stroke-dasharray: 3 2.5;
	}
	.visto {
		stroke: var(--texto);
		stroke-width: 2.4;
	}
	.aspa {
		stroke: var(--error);
		stroke-width: 2.4;
	}
	.en-uso {
		fill: var(--pizarra);
		stroke: var(--laton);
		stroke-width: 1.8;
	}
	.falta .en-uso {
		stroke: var(--error);
	}
	.punta {
		fill: var(--laton);
	}
	.falta .punta {
		fill: var(--error);
	}
</style>

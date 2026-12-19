<script lang="ts">
	// Muestrario de la tipografía (spike S11). Solo existe en desarrollo (ver `+page.ts`).
	//
	// Enseña las tres familias (Besley, Archivo y Recursive) en los tamaños de la escala del plan
	// (5.4.3), con los caracteres del español y el cero frente a la O a 16 px. Noche o día con el
	// conmutador: un panel con otro `color-scheme` no sirve para ver los dos a la vez, porque los
	// navegadores resuelven el `light-dark()` de los tokens en `:root`, donde se declaran.
	//
	// Sirve para que el usuario apruebe la tipografía en su pantalla
	// (docs/plan/spikes/s11-revision.md) y para las capturas de la regresión visual
	// (app/test/visual/).
	import { onMount } from 'svelte';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';
	import '#lib/codigo/codigo.css';

	type Muestra = {
		token: string;
		medida: string;
		familia: 'titulos' | 'texto' | 'codigo';
		peso: number;
		tamano: number;
		interlinea: number;
		texto: string;
		estilo?: string;
	};

	// La escala de 5.4.3 (tamaño e interlínea en píxeles al 100 %; aquí en rem, para que crezcan con
	// «Tamaño del texto» como en el juego).
	const escala: Muestra[] = [
		{
			token: 't-placa',
			medida: '72/76 Besley 800',
			familia: 'titulos',
			peso: 800,
			tamano: 72,
			interlinea: 76,
			texto: 'Revientacajas'
		},
		{
			token: 't-titulo-1',
			medida: '48/52 Besley 700',
			familia: 'titulos',
			peso: 700,
			tamano: 48,
			interlinea: 52,
			texto: 'El Muelle de Óxido'
		},
		{
			token: 't-titulo-2',
			medida: '36/42 Besley 700',
			familia: 'titulos',
			peso: 700,
			tamano: 36,
			interlinea: 42,
			texto: 'Insignias y señales'
		},
		{
			token: 't-titulo-3',
			medida: '24/30 Besley 600',
			familia: 'titulos',
			peso: 600,
			tamano: 24,
			interlinea: 30,
			texto: 'La caja de caudales nº 8'
		},
		{
			token: 't-subtitulo',
			medida: '21/28 Archivo 600',
			familia: 'texto',
			peso: 600,
			tamano: 21,
			interlinea: 28,
			texto: '¿Compila este código? ¡Piénsalo antes de girar!'
		},
		{
			token: 't-cuerpo',
			medida: '18/28 Archivo 400',
			familia: 'texto',
			peso: 400,
			tamano: 18,
			interlinea: 28,
			texto: '«Mover es entregar la llave», dijo el Jefe. La cigüeña tocaba el saxofón detrás del palenque de paja; el pingüino, más cauto, esperó a que la caja hiciera clac.'
		},
		{
			token: 't-cuerpo-s',
			medida: '16/24 Archivo 400',
			familia: 'texto',
			peso: 400,
			tamano: 16,
			interlinea: 24,
			texto: 'Pista del Tuerto: mira quién tiene la llave después de la línea 3 — y quién ya no.'
		},
		{
			token: 't-hud',
			medida: '16/20 Archivo 600, anchura 75, cifras tabulares',
			familia: 'texto',
			peso: 600,
			tamano: 16,
			interlinea: 20,
			texto: 'Botín 1.000 · 0 pilotos · Rueda 2 de 5 · 11:10',
			estilo: 'font-stretch: 75%; font-variant-numeric: tabular-nums;'
		},
		{
			token: 't-nota',
			medida: '14/20 Archivo 500',
			familia: 'texto',
			peso: 500,
			tamano: 14,
			interlinea: 20,
			texto: 'Lámina 3 de 5. Nunca menos de 14 px.'
		},
		{
			token: 't-codigo',
			medida: '18/28 Recursive MONO 1, CASL 0, 420',
			familia: 'codigo',
			peso: 420,
			tamano: 18,
			interlinea: 28,
			texto: 'let maleta = botin; // 0 copias'
		},
		{
			token: 't-codigo-s',
			medida: '16/24 Recursive, igual',
			familia: 'codigo',
			peso: 420,
			tamano: 16,
			interlinea: 24,
			texto: 'if intentos != 0 && botin >= 100 => {}'
		}
	];

	const familias = [
		['titulos', 'Besley'],
		['texto', 'Archivo'],
		['codigo', 'Recursive']
	] as const;

	const caracteres = [
		'ABCDEFGHIJKLMNÑOPQRSTUVWXYZ',
		'abcdefghijklmnñopqrstuvwxyz',
		'ÁÉÍÓÚÜ áéíóúü ¿? ¡! «» “” ‘’ — – … · º ª °',
		'0123456789 € % & @ # ( ) [ ] { } < > / \\ | ~ ^'
	];


	// Qué fuentes ha cargado el navegador: Recursive solo aparece cargada si algo la usa.
	let estado = $state<{ familia: string; estado: string }[]>([]);
	onMount(() => {
		document.fonts.ready.then(() => {
			const vistas = new Map<string, string>();
			document.fonts.forEach((f) => vistas.set(f.family.replaceAll(/["']/g, ''), f.status));
			estado = [...vistas].map(([familia, s]) => ({
				familia,
				estado: s === 'loaded' ? 'cargada' : s === 'loading' ? 'cargando' : 'sin usar'
			}));
		});
	});
</script>

<svelte:head>
	<title>Muestrario de la tipografía. Revientacajas</title>
</svelte:head>

<a class="saltar" href="#contenido">Saltar al muestrario</a>

<header class="cabecera">
	<h1>Muestrario de la tipografía</h1>
	<div class="herramientas">
		<a href="/">Volver a la portada</a>
		<a href="/dev/tema">Muestrario del tema</a>
		<ConmutadorTema />
	</div>
</header>

<main id="contenido" tabindex="-1">
	<p>
		Besley (títulos y placas), Archivo (interfaz y lectura) y Recursive (código), servidas desde
		<code>/fuentes/</code> en <code>woff2</code>, al tamaño real de la escala (al 100 %). Mira la
		página de noche y de día con el conmutador de arriba.
	</p>
	<p class="tenue" data-estado-fuentes>
		{#each estado as f, i (f.familia)}{i > 0 ? ' · ' : ''}{f.familia}: {f.estado}{/each}
	</p>

	<section aria-labelledby="t-cero">
		<h2 id="t-cero">El cero y la O a 16 px</h2>
		<p>
			En el código, el cero lleva barra y la O no: <code>0O0O</code> no se puede confundir. Lo mismo
			con el uno, la ele, la i mayúscula y la barra vertical.
		</p>
		<div class="panel" data-cero>
			<p class="cero cero--16"><span>0O0O</span> <span>1lI|</span> <span>O0o0</span></p>
			<p class="cero cero--16 cr-comentario"><span>0O0O</span> <span>1lI|</span> comentario</p>
			<p class="cero cero--64" aria-hidden="true">0O 1lI|</p>
		</div>
	</section>

	<section aria-labelledby="t-escala">
		<h2 id="t-escala">La escala</h2>
		<div class="panel">
			{#each escala as m (m.token)}
				<div class="muestra">
					<p class="ficha-token"><code>{m.token}</code> {m.medida}</p>
					<p
						class="texto-muestra"
						style:font-family="var(--fuente-{m.familia})"
						style:font-weight={m.peso}
						style:font-size="{m.tamano / 16}rem"
						style:line-height="{m.interlinea / m.tamano}"
						style={m.estilo}
					>
						{m.texto}
					</p>
				</div>
			{/each}
		</div>
	</section>

	<section aria-labelledby="t-codigo">
		<h2 id="t-codigo">Código</h2>
		<p>
			Código sobrio (canon K87): palabras clave en 600, tipos y macros en 500, cadenas en cursiva
			(oblicua sintética: Recursive no trae su cursiva para caber en 40 KB) y comentarios con el eje
			informal, que parece lápiz. Sin ligaduras: <code>=&gt;</code>, <code>!=</code> y
			<code>&gt;=</code> se ven como se teclean.
		</p>
		<div class="panel">
			<pre class="codigo"><code
					><span class="cr-comentario">// Cuenta el botín: 0 de 10 cajas abiertas, ¿o ninguna?</span>
<span class="cr-clave">fn</span> main() {'{'}
    <span class="cr-clave">let</span> botin: <span class="cr-tipo">u32</span> = <span class="cr-numero">1_000</span>;
    <span class="cr-clave">let</span> pista = <span class="cr-cadena">"¡Señal! «Ñandú» y pingüino"</span>;
    <span class="cr-clave">if</span> botin != <span class="cr-numero">0</span> &amp;&amp; botin &gt;= <span
						class="cr-numero">100</span
					> {'{'}
        <span class="cr-macro">println!</span>(<span class="cr-cadena">"{'{'}pista{'}'} =&gt; {'{'}botin{'}'}"</span>);
    {'}'}
{'}'}</code
				></pre>
		</div>
	</section>

	<section aria-labelledby="t-caracteres">
		<h2 id="t-caracteres">Caracteres del español</h2>
		<div class="panel">
			{#each familias as [familia, nombre] (familia)}
				<div class="muestra">
					<p class="ficha-token">{nombre}</p>
					{#each caracteres as linea (linea)}
						<p class="caracteres" style:font-family="var(--fuente-{familia})">{linea}</p>
					{/each}
				</div>
			{/each}
		</div>
	</section>
</main>

<style>
	.cabecera {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-4);
		padding: var(--esp-5) var(--esp-5) 0;
	}
	.cabecera h1 {
		margin: 0;
		font-size: 2.25rem;
	}
	.herramientas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4);
	}
	main {
		max-width: 80rem;
		padding: var(--esp-4) var(--esp-5) var(--esp-8);
	}
	main:focus:not(:focus-visible) {
		outline: none;
	}
	section {
		margin-top: var(--esp-6);
	}
	h2 {
		font-size: 1.5rem;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.panel {
		background: var(--esmalte-alto);
		color: var(--texto);
		border: 1px solid var(--borde);
		border-radius: var(--radio-ventanilla);
		padding: var(--esp-4);
		min-width: 0;
	}
	.muestra + .muestra {
		margin-top: var(--esp-4);
	}
	.ficha-token {
		margin: 0;
		font-size: 0.875rem;
		line-height: 1.43;
		color: var(--texto-tenue);
	}
	.texto-muestra {
		margin: 0;
		max-width: none;
	}
	.cero {
		margin: 0 0 var(--esp-2);
		font-family: var(--fuente-codigo);
		background: var(--pizarra);
		border-radius: var(--radio-ficha);
		padding: var(--esp-2) var(--esp-3);
		width: fit-content;
	}
	.cero--16 {
		font-size: 1rem; /* 16 px al 100 % */
		line-height: 1.5;
	}
	.cero--16 span {
		margin-right: var(--esp-2);
	}
	.cero--64 {
		font-size: 4rem;
		line-height: 1.1;
	}
	.codigo {
		margin: 0;
		background: var(--pizarra);
		box-shadow: var(--grabado);
		border-radius: var(--radio-ventanilla);
		padding: var(--esp-4);
		overflow-x: auto;
		font-size: 1.125rem; /* t-codigo: 18 px */
		line-height: 1.5556;
	}
	.caracteres {
		margin: 0;
		font-size: 1.125rem;
		max-width: none;
	}
</style>

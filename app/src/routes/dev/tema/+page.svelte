<script lang="ts">
	// Muestrario del tema (spike S8). Solo existe en desarrollo (ver `+page.ts`).
	//
	// Enseña cada pieza con los tokens de `tokens.css`: superficies, texto, botones, campos, foco,
	// semánticos, estados de la memoria, código y materiales. Sirve para la revisión del usuario
	// (docs/plan/spikes/s8-revision.md) y para las pruebas de accesibilidad con axe en noche y día.
	import { tick } from 'svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';
	import '#lib/codigo/codigo.css';

	// Los nombres de todos los tokens de color, sacados de las reglas `:root` de las hojas de estilo
	// cargadas. Así el muestrario no se queda atrás cuando se añade un token a tokens.toml.
	function tokensDeColor(): string[] {
		const nombres = new Set<string>();
		for (const hoja of Array.from(document.styleSheets)) {
			let reglas: CSSRuleList;
			try {
				reglas = hoja.cssRules;
			} catch {
				continue; // hojas de otro origen: no se pueden leer
			}
			for (const regla of Array.from(reglas)) {
				if (!(regla instanceof CSSStyleRule) || regla.selectorText !== ':root') continue;
				for (const propiedad of Array.from(regla.style)) {
					const valor = regla.style.getPropertyValue(propiedad).trim();
					if (propiedad.startsWith('--') && /^(light-dark\(#|#)/i.test(valor)) {
						nombres.add(propiedad);
					}
				}
			}
		}
		return [...nombres];
	}

	const nombres = tokensDeColor();
	let valores = $state<Record<string, string>>({});
	let muestras: Record<string, HTMLElement> = {};

	// `rgb(22, 51, 44)` -> `#16332C`
	function hex(rgb: string): string {
		const n = rgb.match(/\d+(\.\d+)?/g)?.slice(0, 3).map(Number) ?? [];
		return '#' + n.map((c) => Math.round(c).toString(16).padStart(2, '0').toUpperCase()).join('');
	}

	// Cada vez que cambia lo que se ve (modo, esmalte, contraste), se leen los colores resueltos.
	$effect(() => {
		void ajustes.resuelto;
		tick().then(() => {
			const nuevos: Record<string, string> = {};
			for (const nombre of nombres) {
				const el = muestras[nombre];
				if (el) nuevos[nombre] = hex(getComputedStyle(el).backgroundColor);
			}
			valores = nuevos;
		});
	});

	let texto = $state('Gato');
</script>

<svelte:head>
	<title>Muestrario del tema. Revientacajas</title>
</svelte:head>

<a class="saltar" href="#contenido">Saltar al muestrario</a>

<header class="cabecera">
	<h1>Muestrario del tema</h1>
	<div class="herramientas">
		<a href="/">Volver a la portada</a>
		<a href="/ajustes/aspecto">Ajustes</a>
		<ConmutadorTema />
	</div>
</header>

<main id="contenido" tabindex="-1">
	<p class="tenue">
		Ahora: {ajustes.resuelto?.tema === 'dia' ? 'día' : 'noche'}, esmalte {ajustes.resuelto?.esmalte ??
			'serie'}, contraste {ajustes.resuelto?.contraste ?? 'normal'}, texto al {Math.round(
			(ajustes.resuelto?.escala ?? 1) * 100
		)} %.
	</p>

	<section aria-labelledby="t-superficies">
		<h2 id="t-superficies">Superficies y texto</h2>
		<div class="superficies">
			{#each [['esmalte', 'Esmalte: el fondo general'], ['esmalte-alto', 'Esmalte alto: paneles'], ['pizarra', 'Pizarra: código y láminas']] as [token, titulo] (token)}
				<div class="superficie" style:background="var(--{token})">
					<h3>{titulo}</h3>
					<p>Texto principal: «Mover es entregar la llave».</p>
					<p class="tenue">Texto tenue: la rueda 2 de 5.</p>
					<p><a href="#t-superficies">Un enlace de latón</a></p>
					<div class="borde-muestra">Borde de un campo</div>
				</div>
			{/each}
		</div>
	</section>

	<section aria-labelledby="t-controles">
		<h2 id="t-controles">Botones, campos y foco</h2>
		<p>Recorre esta parte con Tab: cada pieza enseña el anillo de latón de 3 px.</p>
		<div class="fila">
			<button type="button" class="boton boton--principal">Probar combinación</button>
			<button type="button" class="boton boton--secundario">No lo sé todavía</button>
			<button type="button" class="boton boton--texto">Pedir pista al Tuerto</button>
			<button type="button" class="boton boton--peligro">Borrar mi progreso</button>
			<button type="button" class="boton boton--principal" disabled>Siguiente rueda</button>
		</div>
		<div class="fila">
			<label class="campo-etiqueta"
				>Tu alias <input class="campo" type="text" bind:value={texto} maxlength="20" /></label
			>
			<label class="casilla"><input type="checkbox" checked /> Mostrar términos en inglés</label>
			<div class="teclas" role="radiogroup" aria-label="Dificultad (muestra)">
				<label
					><input type="radio" name="dificultad" value="aprendiz" /><span
						class="bola"
						aria-hidden="true"
					></span>Aprendiz</label
				>
				<label
					><input type="radio" name="dificultad" value="oficial" checked /><span
						class="bola"
						aria-hidden="true"
					></span>Oficial</label
				>
				<label
					><input type="radio" name="dificultad" value="maestro" /><span
						class="bola"
						aria-hidden="true"
					></span>Maestro</label
				>
			</div>
		</div>
	</section>

	<section aria-labelledby="t-semanticos">
		<h2 id="t-semanticos">Semánticos: forma, icono y palabra</h2>
		<ul class="semanticos">
			<li class="s-exito"><span class="icono" aria-hidden="true">✓</span> Conforme: la rueda encaja.</li>
			<li class="s-error"><span class="icono" aria-hidden="true">✕</span> No compila: E0382.</li>
			<li class="s-aviso"><span class="icono" aria-hidden="true">!</span> Nota al margen.</li>
			<li class="s-info"><span class="icono" aria-hidden="true">i</span> Telegrama del Jefe.</li>
		</ul>
		<p class="sobre-esmalte">
			<span class="t-exito">Éxito</span> · <span class="t-error">Error</span> ·
			<span class="t-aviso">Aviso</span> · <span class="t-info">Información</span> ·
			<span class="t-granate">Sello granate</span>
		</p>
	</section>

	<section aria-labelledby="t-memoria">
		<h2 id="t-memoria">Estados de la memoria (sobre pizarra)</h2>
		<ul class="memoria">
			<!-- El texto va en su propio <span>: así es una sola pieza de la fila y puede saltar de línea. -->
			<li>
				<span class="mem mem--dueno" aria-hidden="true"></span><span>Dueño: contorno sólido grueso</span>
			</li>
			<li>
				<span class="mem mem--compartido" aria-hidden="true"></span><span
					>Préstamo compartido <code>&amp;</code>: discontinuo</span
				>
			</li>
			<li>
				<span class="mem mem--mutable" aria-hidden="true"></span><span
					>Préstamo mutable <code>&amp;mut</code>: doble</span
				>
			</li>
			<li><span class="mem mem--movido" aria-hidden="true"></span><span>Movido: rayado</span></li>
		</ul>
	</section>

	<section aria-labelledby="t-codigo">
		<h2 id="t-codigo">Código sobrio</h2>
		<!--
			Si el código no cabe, la ventanilla se desplaza de lado. Para poder desplazarla con el
			teclado tiene que recibir el foco (WCAG 2.1.1; regla «scrollable-region-focusable» de axe).
		-->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<pre class="codigo" tabindex="0" aria-label="Ejemplo de código"><code
				><span class="l"><span class="cr-clave">fn</span> main() {'{'}</span>
<span class="l actual">    <span class="cr-clave">let</span> botin = <span class="cr-tipo">String</span>::from(<span
						class="cr-cadena">"oro"</span
					>); <span class="cr-comentario">// el dueño es botin</span></span>
<span class="l">    <span class="cr-clave">let</span> maleta = botin;</span>
<span class="l">    <span class="cr-macro">println!</span>(<span class="cr-cadena">"{'{}'}"</span>, maleta.len() + <span
						class="cr-numero">250</span
					>);</span>
<span class="l">{'}'}</span></code
			></pre>
	</section>

	<section aria-labelledby="t-materiales">
		<h2 id="t-materiales">Placa y materiales</h2>
		<div class="fila">
			<p class="placa">Ferrán y Cía.: placa de latón</p>
			<span class="material" style:background="var(--terciopelo)" aria-hidden="true"></span>
			<span class="material" style:background="var(--hierro)" aria-hidden="true"></span>
			<span class="material" style:background="var(--marfil-esfera)" aria-hidden="true"></span>
			<span class="material" style:background="var(--baquelita)" aria-hidden="true"></span>
			<span class="material" style:background="var(--pan-de-oro)" aria-hidden="true"></span>
			<span class="material" style:background="var(--herrumbre)" aria-hidden="true"></span>
			<span class="material" style:background="var(--cardenillo)" aria-hidden="true"></span>
			<span class="material" style:background="var(--luz-sodio)" aria-hidden="true"></span>
		</div>
	</section>

	<section aria-labelledby="t-colores">
		<h2 id="t-colores">Todos los colores, como se ven ahora</h2>
		<ul class="colores">
			{#each nombres as nombre (nombre)}
				<li>
					<span
						class="swatch"
						style:background="var({nombre})"
						bind:this={muestras[nombre]}
						aria-hidden="true"
					></span>
					<code>{nombre}</code>
					<span class="tenue">{valores[nombre] ?? ''}</span>
				</li>
			{/each}
		</ul>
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
		max-width: 72rem;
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
	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4);
		margin: var(--esp-3) 0;
	}

	.superficies {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
		gap: var(--esp-4);
	}
	.superficie {
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		box-shadow: var(--relieve-1);
	}
	.superficie h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	.superficie p {
		margin: var(--esp-1) 0;
	}
	.borde-muestra {
		margin-top: var(--esp-2);
		padding: var(--esp-2) var(--esp-3);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
	}

	.campo-etiqueta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2);
		font-weight: 600;
	}
	.campo-etiqueta {
		max-width: 100%;
		min-width: 0;
	}
	.campo-etiqueta .campo {
		width: 12em;
	}
	.casilla {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-2);
		min-height: var(--zona-pulsable);
	}
	.casilla input {
		width: 22px;
		height: 22px;
		accent-color: var(--laton);
	}

	.semanticos {
		display: grid;
		gap: var(--esp-2);
		padding: 0;
		list-style: none;
	}
	.semanticos li {
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ficha);
		font-weight: 600;
	}
	.icono {
		display: inline-block;
		width: 1.4em;
		text-align: center;
		font-weight: 800;
	}
	.s-exito {
		color: var(--exito);
		background: var(--exito-fondo);
	}
	.s-error {
		color: var(--error);
		background: var(--error-fondo);
	}
	.s-aviso {
		color: var(--aviso);
		background: var(--aviso-fondo);
	}
	.s-info {
		color: var(--info);
		background: var(--info-fondo);
	}
	.sobre-esmalte {
		font-weight: 600;
	}
	.t-exito {
		color: var(--exito);
	}
	.t-error {
		color: var(--error);
	}
	.t-aviso {
		color: var(--aviso);
	}
	.t-info {
		color: var(--info);
	}
	.t-granate {
		color: var(--granate-texto);
	}

	.memoria {
		display: grid;
		gap: var(--esp-3);
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		list-style: none;
	}
	.memoria li {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
	}
	.memoria li > span:last-child {
		min-width: 0;
	}
	.mem {
		width: 48px;
		height: 28px;
		flex: none;
		border-radius: var(--radio-ficha);
	}
	.mem--dueno {
		border: 4px solid var(--mem-dueno);
	}
	.mem--compartido {
		border: 3px dashed var(--mem-compartido);
	}
	.mem--mutable {
		border: 6px double var(--mem-mutable);
	}
	.mem--movido {
		border: 2px solid var(--mem-movido);
		background: repeating-linear-gradient(
			45deg,
			var(--mem-movido) 0 2px,
			transparent 2px 7px
		);
	}

	.codigo {
		margin: 0;
		padding: var(--esp-3) 0;
		overflow-x: auto;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-size: 1.125rem;
		line-height: 1.5556;
	}
	.codigo .l {
		display: inline-block;
		min-width: 100%;
		padding: 0 var(--esp-4);
	}
	.codigo .l.actual {
		background: var(--linea-actual);
	}

	.placa {
		margin: 0;
		padding: 8px 24px;
		border-radius: var(--radio-ficha);
		background: var(--placa);
		color: var(--sobre-placa);
		font-family: var(--fuente-titulos);
		font-weight: 700;
	}
	.material {
		width: 40px;
		height: 40px;
		border-radius: 50%;
		box-shadow: var(--relieve-1);
	}

	.colores {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr));
		gap: var(--esp-2) var(--esp-4);
		padding: 0;
		list-style: none;
		font-size: 1rem;
	}
	.colores li {
		display: grid;
		grid-template-columns: auto 1fr;
		column-gap: var(--esp-2);
		align-items: center;
	}
	.colores .swatch {
		grid-row: span 2;
		width: 36px;
		height: 36px;
		border-radius: var(--radio-ficha);
		box-shadow: inset 0 0 0 1px var(--borde);
	}
	.colores code {
		min-width: 0;
	}
</style>

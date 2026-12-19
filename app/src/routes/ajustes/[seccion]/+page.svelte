<script lang="ts">
	// Ajustes (P22), solo con lo que construye el spike S8: Aspecto, Lectura (tamaño del texto) y
	// Movimiento. La estructura sigue la maqueta `ajustes.html` y el canon d.14 y b.9:
	// - cada cambio se aplica y se guarda al momento, sin botón «Guardar»;
	// - cada ajuste tiene su etiqueta visible y una línea de ayuda;
	// - «Restablecer esta sección» no pide confirmación porque se puede deshacer.
	import {
		ajustes,
		HORAS_DIA,
		HORAS_NOCHE,
		PASOS_TEXTO,
		type Animaciones,
		type Aspecto,
		type Contraste,
		type Esmalte,
		type ModoColor,
		type Seccion
	} from '#lib/estado/ajustes.svelte.ts';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';
	// Las clases del código sobrio (K87) de la vista previa: las mismas que usa el editor.
	import '#lib/codigo/codigo.css';

	let { data }: { data: { seccion: Seccion } } = $props();

	const SECCIONES: { id: Seccion; nombre: string }[] = [
		{ id: 'aspecto', nombre: 'Aspecto' },
		{ id: 'lectura', nombre: 'Lectura' },
		{ id: 'movimiento', nombre: 'Movimiento' }
	];
	const nombre = $derived(SECCIONES.find((s) => s.id === data.seccion)?.nombre ?? '');

	// Las opciones de cada grupo, con el texto que se ve (canon d.14).
	const MODOS: { valor: ModoColor; texto: string }[] = [
		{ valor: 'sistema', texto: 'Como el sistema' },
		{ valor: 'hora', texto: 'Según la hora' },
		{ valor: 'noche', texto: 'Noche' },
		{ valor: 'dia', texto: 'Día' }
	];
	const ESMALTES: { valor: Esmalte; texto: string }[] = [
		{ valor: 'serie', texto: 'De serie' },
		{ valor: 'azul-telegrafo', texto: 'Azul telégrafo (noche)' },
		{ valor: 'gris-acero', texto: 'Gris acero (día)' }
	];
	const CONTRASTES: { valor: Contraste; texto: string }[] = [
		{ valor: 'sistema', texto: 'Como el sistema' },
		{ valor: 'si', texto: 'Sí' },
		{ valor: 'no', texto: 'No' }
	];
	const ANIMACIONES: { valor: Animaciones; texto: string }[] = [
		{ valor: 'sistema', texto: 'Como el sistema' },
		{ valor: 'completo', texto: 'Completas' },
		{ valor: 'reducido', texto: 'Reducidas' },
		{ valor: 'ninguno', texto: 'Mínimas' }
	];
	const QUE_HACE_EL_MOVIMIENTO = {
		completo:
			'El dial gira en saltos, la llave viaja por la lámina y la apertura dura unos 2,6 segundos.',
		reducido: 'Fundidos cortos. El dial salta a su sitio y nada se desplaza por la pantalla.',
		ninguno:
			'Cambios directos, sin fundidos. Lo que cambió en la lámina se sigue marcando con un halo fijo.'
	};

	const ahora = $derived(ajustes.resuelto);
	const temaAhora = $derived(ahora?.tema === 'dia' ? 'día' : 'noche');
	const ayudaModo = $derived(
		ajustes.modoColor === 'sistema'
			? `Como el sistema sigue a tu sistema. Ahora mismo te pide ${temaAhora}.`
			: ajustes.modoColor === 'hora'
				? `Según la hora: de día de ${ajustes.diaDesde} a ${ajustes.nocheDesde}. Ahora es de ${temaAhora}.`
				: 'Como el sistema sigue a tu sistema; según la hora, cambia a las horas que elijas.'
	);
	const ayudaContraste = $derived(
		ajustes.contraste === 'sistema'
			? `Colores más intensos, bordes del color del texto y sin superficies intermedias. Ahora: ${ahora?.contraste === 'alto' ? 'activado, como pide tu sistema' : 'desactivado, como pide tu sistema'}.`
			: 'Colores más intensos, bordes del color del texto y sin superficies intermedias.'
	);
	const nombreMovimiento = { completo: 'Completas', reducido: 'Reducidas', ninguno: 'Mínimas' };
	const ayudaMovimiento = $derived(
		ahora
			? (ajustes.animaciones === 'sistema'
					? `Ahora: ${nombreMovimiento[ahora.movimiento]} (como pide tu sistema). `
					: '') + QUE_HACE_EL_MOVIMIENTO[ahora.movimiento]
			: ''
	);

	// El regulador del tamaño del texto va de 0 a 6 (los 7 pasos) y enseña el porcentaje.
	const pasoTexto = $derived(Math.max(0, PASOS_TEXTO.indexOf(ajustes.tamano as never)));
	const porcentaje = (paso: number) => `${Math.round((PASOS_TEXTO[paso] ?? 1) * 100)} %`;

	// El aviso de abajo: «Cambio guardado», o lo de restablecer con su «Deshacer».
	let aviso = $state('');
	let paraDeshacer = $state<Aspecto | undefined>();

	function cambiar<K extends keyof Aspecto>(clave: K, valor: Aspecto[K]) {
		ajustes.cambiar(clave, valor);
		paraDeshacer = undefined;
		aviso = ajustes.sinGuardar
			? 'No podemos guardar tus ajustes en este navegador. Se aplicarán hasta que cierres la pestaña.'
			: 'Cambio guardado en este equipo.';
	}

	function restablecer() {
		paraDeshacer = ajustes.restablecer(data.seccion);
		aviso = `Sección ${nombre.toLowerCase()} restablecida.`;
	}

	function deshacer() {
		if (paraDeshacer) ajustes.deshacer(paraDeshacer);
		paraDeshacer = undefined;
		aviso = 'Se ha deshecho el cambio.';
	}
</script>

<svelte:head>
	<title>Ajustes: {nombre.toLowerCase()}. Revientacajas</title>
</svelte:head>

<a class="saltar" href="#seccion">Saltar a los ajustes</a>

<header class="cabecera">
	<div class="placa">
		<h1>Ajustes</h1>
		<p>Se aplican y se guardan al momento</p>
	</div>
	<div class="herramientas">
		<a href="/">Volver a la portada</a>
		<ConmutadorTema />
	</div>
</header>

<div class="pantalla">
	<nav class="indice" aria-label="Secciones de ajustes">
		<ul>
			{#each SECCIONES as s (s.id)}
				<li>
					<a href="/ajustes/{s.id}" aria-current={s.id === data.seccion ? 'page' : undefined}
						>{s.nombre}</a
					>
				</li>
			{/each}
		</ul>
	</nav>

	<main id="seccion" class="seccion" aria-labelledby="titulo-seccion" tabindex="-1">
		<h2 id="titulo-seccion">{nombre}</h2>

		{#if data.seccion === 'aspecto'}
			<p class="intro">
				La misma caja con otra luz: de noche, esmalte verde bajo la farola; de día, esmalte de
				oficina.
			</p>

			<div class="fila">
				<div class="fila__texto">
					<span class="etiqueta" id="l-modo">Modo de color</span>
					<span class="ayuda" id="a-modo">{ayudaModo}</span>
				</div>
				<div class="teclas" role="radiogroup" aria-labelledby="l-modo" aria-describedby="a-modo">
					{#each MODOS as m (m.valor)}
						<label>
							<input
								type="radio"
								name="modo"
								value={m.valor}
								checked={ajustes.modoColor === m.valor}
								onchange={() => cambiar('modoColor', m.valor)}
							/>
							<span class="bola" aria-hidden="true"></span>{m.texto}
						</label>
					{/each}
				</div>
			</div>

			{#if ajustes.modoColor === 'hora'}
				<div class="fila">
					<div class="fila__texto">
						<label class="etiqueta" for="dia-desde">El día empieza a las</label>
					</div>
					<select
						id="dia-desde"
						class="campo"
						value={ajustes.diaDesde}
						onchange={(e) => cambiar('diaDesde', e.currentTarget.value)}
					>
						{#each HORAS_DIA as h (h)}<option value={h}>{h}</option>{/each}
					</select>
				</div>
				<div class="fila">
					<div class="fila__texto">
						<label class="etiqueta" for="noche-desde">La noche empieza a las</label>
					</div>
					<select
						id="noche-desde"
						class="campo"
						value={ajustes.nocheDesde}
						onchange={(e) => cambiar('nocheDesde', e.currentTarget.value)}
					>
						{#each HORAS_NOCHE as h (h)}<option value={h}>{h}</option>{/each}
					</select>
				</div>
			{/if}

			<div class="fila">
				<div class="fila__texto">
					<span class="etiqueta" id="l-esmalte">Esmalte de la interfaz</span>
					<span class="ayuda" id="a-esmalte"
						>Azul telégrafo cambia la noche y gris acero, el día. En el juego solo salen los que hayas
						comprado al Tuerto; en esta prueba están todos.</span
					>
				</div>
				<div
					class="teclas"
					role="radiogroup"
					aria-labelledby="l-esmalte"
					aria-describedby="a-esmalte"
				>
					{#each ESMALTES as m (m.valor)}
						<label>
							<input
								type="radio"
								name="esmalte"
								value={m.valor}
								checked={ajustes.esmalte === m.valor}
								onchange={() => cambiar('esmalte', m.valor)}
							/>
							<span class="bola" aria-hidden="true"></span>{m.texto}
						</label>
					{/each}
				</div>
			</div>

			<div class="fila">
				<div class="fila__texto">
					<span class="etiqueta" id="l-contraste">Contraste alto</span>
					<span class="ayuda" id="a-contraste">{ayudaContraste}</span>
				</div>
				<div
					class="teclas"
					role="radiogroup"
					aria-labelledby="l-contraste"
					aria-describedby="a-contraste"
				>
					{#each CONTRASTES as m (m.valor)}
						<label>
							<input
								type="radio"
								name="contraste"
								value={m.valor}
								checked={ajustes.contraste === m.valor}
								onchange={() => cambiar('contraste', m.valor)}
							/>
							<span class="bola" aria-hidden="true"></span>{m.texto}
						</label>
					{/each}
				</div>
			</div>

			<section class="muestra" aria-labelledby="t-muestra">
				<h3 id="t-muestra">Vista previa</h3>
				<pre class="codigo"><code
						><span class="n" aria-hidden="true">6</span>    <span class="cr-macro">println!</span>(<span
							class="cr-cadena">"{'{}'}"</span
						>, botin.len()); <span class="cr-comentario">// 8 bytes</span></code
					></pre>
				<ul class="estados">
					<li class="e-ok"><span aria-hidden="true">✓</span> Conforme</li>
					<li class="e-mal"><span aria-hidden="true">✕</span> No compila</li>
					<li class="e-aviso"><span aria-hidden="true">!</span> Nota al margen</li>
				</ul>
				<p class="botones">
					<button type="button" class="boton boton--principal">Probar combinación</button>
					<button type="button" class="boton boton--secundario">No lo sé todavía</button>
				</p>
			</section>
		{:else if data.seccion === 'lectura'}
			<div class="fila">
				<div class="fila__texto">
					<label class="etiqueta" for="tamano">Tamaño del texto</label>
					<span class="ayuda" id="a-tamano"
						>Afecta a todo el texto y al código, hasta el doble. El zoom del navegador sigue
						funcionando.</span
					>
				</div>
				<div class="regulador-caja">
					<input
						id="tamano"
						class="regulador"
						type="range"
						min="0"
						max={PASOS_TEXTO.length - 1}
						step="1"
						value={pasoTexto}
						aria-valuetext={porcentaje(pasoTexto)}
						aria-describedby="a-tamano"
						oninput={(e) => cambiar('tamano', PASOS_TEXTO[Number(e.currentTarget.value)] ?? 1)}
					/>
					<output for="tamano" class="valor">{porcentaje(pasoTexto)}</output>
				</div>
			</div>
			<p class="muestra-texto">
				Mover es entregar la llave: después de <code>let maleta = botin;</code>, la taquilla es de
				<code>maleta</code>. Il1 O0 rn m.
			</p>
		{:else}
			<div class="fila">
				<div class="fila__texto">
					<span class="etiqueta" id="l-anim">Animaciones</span>
					<span class="ayuda" id="a-anim">{ayudaMovimiento}</span>
				</div>
				<div class="teclas" role="radiogroup" aria-labelledby="l-anim" aria-describedby="a-anim">
					{#each ANIMACIONES as m (m.valor)}
						<label>
							<input
								type="radio"
								name="animaciones"
								value={m.valor}
								checked={ajustes.animaciones === m.valor}
								onchange={() => cambiar('animaciones', m.valor)}
							/>
							<span class="bola" aria-hidden="true"></span>{m.texto}
						</label>
					{/each}
				</div>
			</div>
		{/if}

		<div class="pie">
			<button type="button" class="boton boton--secundario" onclick={restablecer}
				>Restablecer esta sección</button
			>
			<p class="aviso" role="status">
				{aviso}
				{#if paraDeshacer}
					<button type="button" class="boton boton--texto" onclick={deshacer}>Deshacer</button>
				{/if}
			</p>
		</div>
	</main>
</div>

<style>
	.cabecera {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-5);
		padding: var(--esp-5) var(--esp-5) 0;
	}
	/* La placa de latón atornillada: es un encabezado real (dirección §4.9), en versión sencilla. */
	.placa {
		padding: 10px 32px 12px;
		border-radius: var(--radio-ficha);
		background: var(--placa);
		color: var(--sobre-placa);
		box-shadow: var(--relieve-1);
	}
	.placa h1 {
		margin: 0;
		font-size: 1.5rem;
	}
	.placa p {
		margin: 0;
		font-size: 1rem;
		font-weight: 500;
	}
	.herramientas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4);
	}
	.herramientas a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}

	.pantalla {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-start;
		gap: var(--esp-5);
		padding: var(--esp-5);
		max-width: 80rem;
	}
	.indice {
		flex: 1 1 12rem;
	}
	.indice ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.indice a {
		display: flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		padding: 6px 12px;
		border-radius: var(--radio-boton);
		color: var(--texto);
		font-weight: 600;
		text-decoration: none;
	}
	.indice a:hover {
		background: var(--esmalte-alto);
	}
	.indice a[aria-current='page'] {
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
	}

	.seccion {
		flex: 999 1 30rem;
		min-width: 0;
		max-width: 60rem;
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta);
	}
	.seccion:focus:not(:focus-visible) {
		outline: none;
	}
	.seccion h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.75rem;
	}
	.intro {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}

	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-6);
		padding: var(--esp-4) 0;
	}
	.fila + .fila {
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	.fila__texto {
		display: grid;
		gap: 2px;
		flex: 1 1 16rem;
		min-width: 0;
	}
	.etiqueta {
		font-weight: 600;
		font-size: 1.125rem;
	}
	.ayuda {
		font-size: 1rem;
		color: var(--texto-tenue);
		max-width: 56ch;
	}

	.regulador-caja {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		flex: 1 1 14rem;
		/* Sin esto, Firefox no deja encoger el regulador por debajo de su ancho natural. */
		min-width: 0;
		max-width: 24rem;
	}
	.regulador {
		flex: 1;
		min-width: 0;
		min-height: var(--zona-pulsable);
		accent-color: var(--laton);
	}
	.valor {
		min-width: 4.5ch;
		text-align: right;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.muestra {
		display: grid;
		gap: var(--esp-3);
		margin-top: var(--esp-2);
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	.muestra h3 {
		margin: 0;
		font-size: 1.125rem;
	}
	.codigo {
		margin: 0;
		padding: var(--esp-2) 0;
		overflow-x: auto;
		background: var(--linea-actual);
		font-size: 1rem;
		white-space: pre;
	}
	.codigo .n {
		display: inline-block;
		width: 3ch;
		text-align: right;
		color: var(--laton);
		font-weight: 700;
	}
	.estados {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: 1rem;
		font-weight: 600;
	}
	.estados li {
		padding: 4px 12px;
		border-radius: var(--radio-ficha);
	}
	.e-ok {
		color: var(--exito);
		background: var(--exito-fondo);
	}
	.e-mal {
		color: var(--error);
		background: var(--error-fondo);
	}
	.e-aviso {
		color: var(--aviso);
		background: var(--aviso-fondo);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin: 0;
	}
	.muestra-texto {
		margin: var(--esp-2) 0;
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		line-height: 1.6;
	}

	.pie {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4);
		margin-top: var(--esp-5);
	}
	.aviso {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>

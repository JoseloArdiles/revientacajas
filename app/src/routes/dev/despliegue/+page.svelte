<script lang="ts">
	// Diagnóstico del despliegue (spike S7). Solo existe en desarrollo (ver `+page.ts`).
	//
	// Sirve para dos cosas:
	// - Las pruebas de `test/despliegue/` leen aquí qué audio ha elegido el navegador, si el AVIF de
	//   10 bits se descodifica y en qué estado está el service worker.
	// - La prueba de Safari de 6.5.7 (guía: docs/plan/spikes/s7-prueba-safari.md): guardar una
	//   «partida de prueba» en IndexedDB y en localStorage, pedir `navigator.storage.persist()` y,
	//   7 días de uso de Safari después, volver a abrir esta página para ver si sigue ahí. También
	//   desde la pantalla de inicio (de ahí el manifiesto y el icono de esta página).
	//
	// Todo se queda en este navegador: la página no envía nada a ningún sitio.
	import { onMount } from 'svelte';
	import { conServiceWorker, retirar } from '#lib/sin-conexion.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import avif10 from './avif10_noche.avif';
	import icono from './icono-256.png';

	// Las muestras de audio de docs/plan/arte/audio-prueba/, con el hash en el nombre como el arte.
	const AUDIO_OPUS = '/audio/prueba/tic_dial.1cfcd121.webm';
	const AUDIO_AAC = '/audio/prueba/tic_dial.a71bf137.m4a';
	const TIPO_OPUS = 'audio/webm; codecs="opus"';
	const TIPO_AAC = 'audio/mp4; codecs="mp4a.40.2"';

	const BASE = 'rc-prueba-s7';
	const CLAVE_LOCAL = 'rc.prueba-s7.partida';

	type Marca = { creada: string; id: string };
	type Lectura = Marca | null | 'error';

	let direccion = $state('');
	let seguro = $state(false);
	let estadoSw = $state('…');
	let caches_ = $state<{ nombre: string; entradas: number }[]>([]);
	let persistente = $state<boolean | null>(null);
	let respuestaPersist = $state('');
	let estimacion = $state('');
	let pantallaDeInicio = $state(false);
	let navegador = $state('');
	let enIndexedDb = $state<Lectura>(null);
	let enLocal = $state<Lectura>(null);
	let puedeOpus = $state('');
	let puedeAac = $state('');
	let audioElegido = $state('');
	let fuenteAudio = $state('');
	let reproduccion = $state('sin probar');
	let estadoAvif = $state('cargando');
	let audio: HTMLAudioElement | undefined = $state();

	// --- IndexedDB, sin bibliotecas: una base con un almacén y una clave ---------------------------

	function abrirBase(): Promise<IDBDatabase> {
		return new Promise((resolver, rechazar) => {
			const peticion = indexedDB.open(BASE, 1);
			peticion.onupgradeneeded = () => peticion.result.createObjectStore('marcas');
			peticion.onsuccess = () => resolver(peticion.result);
			peticion.onerror = () => rechazar(peticion.error);
		});
	}

	async function leerIndexedDb(): Promise<Lectura> {
		try {
			const base = await abrirBase();
			return await new Promise((resolver, rechazar) => {
				const peticion = base.transaction('marcas').objectStore('marcas').get('partida');
				peticion.onsuccess = () => resolver((peticion.result as Marca | undefined) ?? null);
				peticion.onerror = () => rechazar(peticion.error);
			});
		} catch {
			return 'error';
		}
	}

	async function escribirIndexedDb(marca: Marca): Promise<void> {
		const base = await abrirBase();
		await new Promise<void>((resolver, rechazar) => {
			const tx = base.transaction('marcas', 'readwrite');
			tx.objectStore('marcas').put(marca, 'partida');
			tx.oncomplete = () => resolver();
			tx.onerror = () => rechazar(tx.error);
		});
	}

	function leerLocal(): Lectura {
		try {
			return JSON.parse(localStorage.getItem(CLAVE_LOCAL) ?? 'null') as Marca | null;
		} catch {
			return 'error';
		}
	}

	// --- Lo que se enseña ---------------------------------------------------------------------------

	function describir(lectura: Lectura): string {
		if (lectura === 'error') return 'no se pudo leer';
		if (!lectura) return 'no hay partida de prueba';
		const dias = (Date.now() - Date.parse(lectura.creada)) / 86_400_000;
		const fecha = new Date(lectura.creada).toLocaleString('es-ES');
		return `guardada el ${fecha} (hace ${dias.toFixed(1)} días), id ${lectura.id}`;
	}

	const resumen = $derived(
		[
			`Fecha: ${new Date().toLocaleString('es-ES')}`,
			`Dirección: ${direccion} (contexto seguro: ${seguro ? 'sí' : 'no'})`,
			`Navegador: ${navegador}`,
			`Abierta desde la pantalla de inicio: ${pantallaDeInicio ? 'sí' : 'no'}`,
			`Service worker: ${estadoSw}`,
			`Almacenamiento persistente: ${persistente === null ? 'sin soporte' : persistente ? 'sí' : 'no'}${respuestaPersist ? ` (persist() respondió ${respuestaPersist})` : ''}`,
			`Espacio: ${estimacion}`,
			`Partida de prueba en IndexedDB: ${describir(enIndexedDb)}`,
			`Partida de prueba en localStorage: ${describir(enLocal)}`,
			`Audio: Opus en WebM «${puedeOpus}», AAC «${puedeAac}»; elegido: ${audioElegido}; reproducción: ${reproduccion}`,
			`AVIF de 10 bits: ${estadoAvif}`
		].join('\n')
	);

	async function actualizar() {
		direccion = location.origin;
		seguro = window.isSecureContext;
		navegador = navigator.userAgent;
		pantallaDeInicio =
			matchMedia('(display-mode: standalone)').matches ||
			(navigator as Navigator & { standalone?: boolean }).standalone === true;

		if (esEscritorio()) estadoSw = 'no se usa en el escritorio';
		else if (!('serviceWorker' in navigator)) estadoSw = 'sin soporte (¿no es HTTPS?)';
		else {
			const registro = await navigator.serviceWorker.getRegistration();
			const bandera = conServiceWorker ? 'compilación con service worker' : 'compilación sin service worker';
			if (navigator.serviceWorker.controller) estadoSw = `controla esta página (${bandera})`;
			else if (registro) estadoSw = `registrado, todavía no controla esta página (${bandera})`;
			else estadoSw = `sin registrar (${bandera})`;
		}

		if ('caches' in globalThis) {
			const nombres = await caches.keys();
			caches_ = await Promise.all(
				nombres.map(async (nombre) => ({ nombre, entradas: (await (await caches.open(nombre)).keys()).length }))
			);
		}

		if (navigator.storage?.persisted) persistente = await navigator.storage.persisted();
		if (navigator.storage?.estimate) {
			const { usage, quota } = await navigator.storage.estimate();
			estimacion = `${((usage ?? 0) / 1024).toFixed(0)} KB usados de ${((quota ?? 0) / 1048576).toFixed(0)} MB`;
		}

		enIndexedDb = await leerIndexedDb();
		enLocal = leerLocal();
	}

	async function guardarPartida() {
		const marca: Marca = { creada: new Date().toISOString(), id: crypto.randomUUID().slice(0, 8) };
		localStorage.setItem(CLAVE_LOCAL, JSON.stringify(marca));
		await escribirIndexedDb(marca);
		await actualizar();
	}

	async function pedirPersistencia() {
		if (!navigator.storage?.persist) {
			respuestaPersist = 'sin soporte';
			return;
		}
		respuestaPersist = String(await navigator.storage.persist());
		await actualizar();
	}

	async function reproducir() {
		if (!audio) return;
		reproduccion = 'sonando';
		audio.currentTime = 0;
		try {
			await new Promise<void>((resolver, rechazar) => {
				audio!.addEventListener('ended', () => resolver(), { once: true });
				audio!.addEventListener('error', () => rechazar(audio!.error), { once: true });
				audio!.play().catch(rechazar);
			});
			reproduccion = 'sonó entero';
		} catch (e) {
			reproduccion =
				e instanceof MediaError
					? `error del audio ${e.code}: ${e.message || 'sin mensaje'}`
					: `error: ${e instanceof Error ? e.message : String(e)}`;
		}
	}

	async function retirarServiceWorker() {
		await retirar();
		await actualizar();
	}

	function audioListo() {
		if (!audio) return;
		const src = audio.currentSrc;
		audioElegido = src.endsWith('.webm') ? 'Opus en WebM' : src.endsWith('.m4a') ? 'AAC en MP4' : `ninguno (${src || 'vacío'})`;
	}

	onMount(() => {
		const prueba = document.createElement('audio');
		puedeOpus = prueba.canPlayType(TIPO_OPUS);
		puedeAac = prueba.canPlayType(TIPO_AAC);
		// La fuente se elige aquí y va en `src`, no con varios `<source>`: así, si el audio falla (por
		// ejemplo, Firefox sin ninguna salida de sonido da «OnMediaSinkAudioError»), el error llega al
		// elemento y se ve; con `<source>`, Firefox se quedaba «sonando» sin avisar (S7). Si no sabe
		// reproducir ninguno de los dos, `loadedmetadata` no llega nunca.
		fuenteAudio = puedeOpus ? AUDIO_OPUS : puedeAac ? AUDIO_AAC : '';
		if (!fuenteAudio) audioElegido = 'ninguno';
		void actualizar();
	});
</script>

<svelte:head>
	<title>Despliegue · Revientacajas (desarrollo)</title>
	<!-- Para la prueba «añadida a la pantalla de inicio» (6.5.7): solo en esta página. -->
	<link rel="manifest" href="/dev/s7.webmanifest" />
	<link rel="apple-touch-icon" href={icono} />
	<meta name="apple-mobile-web-app-capable" content="yes" />
</svelte:head>

<main id="contenido">
	<h1>Despliegue (S7)</h1>
	<p class="tenue">
		Diagnóstico de la web desplegada y prueba de Safari. Nada de esta página sale de este
		navegador.
	</p>

	<section aria-labelledby="t-resumen">
		<h2 id="t-resumen">Resumen para copiar</h2>
		<pre class="panel" data-testid="resumen" aria-live="polite">{resumen}</pre>
		<p><button class="boton boton--secundario" onclick={actualizar}>Volver a mirar</button></p>
	</section>

	<section aria-labelledby="t-partida">
		<h2 id="t-partida">Partida de prueba</h2>
		<p>
			En IndexedDB: <strong data-testid="partida-indexeddb">{describir(enIndexedDb)}</strong>.<br />
			En localStorage: <strong data-testid="partida-local">{describir(enLocal)}</strong>.
		</p>
		<p class="botones">
			<button class="boton boton--principal" onclick={guardarPartida}>Guardar una partida de prueba</button>
			<button class="boton boton--secundario" onclick={pedirPersistencia}>
				Pedir almacenamiento persistente
			</button>
		</p>
		<p data-testid="persistente">
			Almacenamiento persistente: {persistente === null ? 'sin soporte' : persistente ? 'sí' : 'no'}{respuestaPersist
				? ` (persist() respondió ${respuestaPersist})`
				: ''}.
		</p>
	</section>

	<section aria-labelledby="t-sw">
		<h2 id="t-sw">Sin conexión</h2>
		<p>Service worker: <strong data-testid="estado-sw">{estadoSw}</strong>.</p>
		{#if caches_.length > 0}
			<ul data-testid="caches">
				{#each caches_ as c (c.nombre)}
					<li><code>{c.nombre}</code>: {c.entradas} archivos</li>
				{/each}
			</ul>
		{/if}
		<p><button class="boton boton--peligro" onclick={retirarServiceWorker}>Retirar el service worker</button></p>
	</section>

	<section aria-labelledby="t-audio">
		<h2 id="t-audio">Audio: Opus en WebM, con AAC de respaldo</h2>
		<p>
			¿Opus en WebM? «<span data-testid="puede-opus">{puedeOpus}</span>». ¿AAC en MP4?
			«<span data-testid="puede-aac">{puedeAac}</span>». Elegido:
			<strong data-testid="audio-elegido">{audioElegido || '…'}</strong>.
		</p>
		<!-- Opus si el navegador lo sabe reproducir y si no AAC: lo elige `onMount` con `canPlayType`. -->
		<audio
			bind:this={audio}
			src={fuenteAudio || undefined}
			preload="metadata"
			onloadedmetadata={audioListo}
			onerror={() => (audioElegido = `ninguno (no pudo cargar ${fuenteAudio})`)}
		></audio>
		<p>
			<button class="boton boton--secundario" onclick={reproducir}>Reproducir el tic del dial</button>
			<span data-testid="reproduccion" aria-live="polite">{reproduccion}</span>
		</p>
	</section>

	<section aria-labelledby="t-avif">
		<h2 id="t-avif">AVIF de 10 bits</h2>
		<p>Estado: <strong data-testid="estado-avif">{estadoAvif}</strong>.</p>
		<img
			src={avif10}
			alt="Prueba de AVIF de 10 bits: la caja fuerte de noche"
			width="320"
			height="200"
			onload={(e) => {
				const img = e.currentTarget as HTMLImageElement;
				estadoAvif = `se ve (${img.naturalWidth} × ${img.naturalHeight})`;
			}}
			onerror={() => (estadoAvif = 'no se pudo descodificar')}
		/>
	</section>
</main>

<style>
	main {
		max-width: 60rem;
		padding: var(--esp-5);
	}
	section {
		margin-top: var(--esp-6);
	}
	h1 {
		font-size: 2.25rem;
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
		white-space: pre-wrap;
		overflow-wrap: anywhere;
		font-family: var(--fuente-codigo);
		font-size: 0.875rem;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	img {
		max-width: 100%;
		height: auto;
		border-radius: var(--radio-ficha);
	}
</style>

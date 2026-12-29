<script lang="ts">
	// Banco de pruebas del sonido (plan 5.13). Solo existe en desarrollo (ver `+page.ts`).
	//
	// Los sonidos son de mentira (`generar.ts`), menos el tic del dial, los lugares del juego y los de `DelJuego.svelte`, que
	// están para oírlos sin tener que llegar a ellos. Nada suena hasta el primer clic.
	// Las pruebas de extremo a extremo usan el motor desde `window.sonido`.
	import { onMount } from 'svelte';
	import { SONIDO_POR_DEFECTO, type Volumenes } from '#lib/audio/ajustes-sonido.ts';
	import type { MomentoDelJuego } from '#lib/audio/musica.ts';
	import type { MotorDeSonido } from '#lib/audio/motor.ts';
	import { comoSeLee, type Linea } from '#lib/audio/subtitulos.ts';
	import { SONIDOS } from '#lib/audio/sonidos.ts';
	import { EFECTOS } from '#lib/audio/tipos.ts';
	import DelJuego from './DelJuego.svelte';
	import { manifiesto } from './generar.ts';

	const VOLUMENES: [keyof Volumenes, string][] = [
		['general', 'General'],
		['musica', 'Música'],
		['ambiente', 'Ambiente'],
		['efectos', 'Efectos'],
		['interfaz', 'Interfaz']
	];
	const INTERRUPTORES = [
		['subtitulos', 'Subtítulos'],
		['musicaCapas', 'Música que crece con las ruedas'],
		['bajarAlLeer', 'Bajar la música al leer'],
		['mono', 'Audio en mono'],
		['calma', 'Modo calma'],
		['sinFoco', 'Silenciar al cambiar de ventana']
	] as const;
	const MOMENTOS: [string, MomentoDelJuego][] = [
		['Plano', { tipo: 'plano' }],
		['Caja, 0 de 4', { tipo: 'caja', alineadas: 0, total: 4 }],
		['Caja, 2 de 4', { tipo: 'caja', alineadas: 2, total: 4 }],
		['Apertura', { tipo: 'apertura' }]
	];
	const LUGARES: [string, string][] = [
		['', 'Ninguno'],
		['puerto', 'El Puerto (por capas)'],
		['estacion', 'La Estación (una pista)'],
		['patio', 'Un patio (solo ambiente, y una gota de vez en cuando)'],
		['perdido', 'Uno sin archivos'],
		['plano', 'Del juego: la portada y el despacho'],
		['p00', 'Del juego: la Estación del Norte'],
		['p01', 'Del juego: el Barrio de los Casilleros'],
		['p02', 'Del juego: el Mercado de Pesos y Medidas'],
		['p03', 'Del juego: la Calle de los Oficios'],
		['p04', 'Del juego: las Cocheras del Tranvía'],
		['p05', 'Del juego: el Puerto'],
		['p06', 'Del juego: el Archivo Municipal'],
		['p07', 'Del juego: la Jefatura'],
		['p08', 'Del juego: el Casino Oriente'],
		['p09', 'Del juego: el Ayuntamiento'],
		['p10', 'Del juego: el Gran Hotel Continental'],
		['p11', 'Del juego: Correos y Telégrafos'],
		['p12', 'Del juego: el Barrio de los Gremios'],
		['p13', 'Del juego: la Torre del Reloj'],
		['p14', 'Del juego: La Maqueta'],
		['p15', 'Del juego: La Conservera del Muelle'],
		['banco', 'Del juego: el Banco Central'],
		['banco-camara', 'Del juego: el Banco Central, en la escena de la cámara']
	];

	let motor = $state.raw<MotorDeSonido | undefined>();
	const ajustes = $state({ ...SONIDO_POR_DEFECTO });
	let lineas = $state.raw<readonly Linea[]>([]);
	let lugar = $state('');
	let leyendo = $state(false);
	let silenciado = $state(false);
	let pararBucle = $state.raw<(() => void) | undefined>();

	$effect(() => motor?.ajustar({ ...ajustes }));
	$effect(() => motor?.lugar(lugar || null));
	$effect(() => motor?.leyendo(leyendo));
	$effect(() => motor?.silenciar(silenciado));

	function alternarBucle() {
		if (pararBucle) pararBucle();
		pararBucle = pararBucle ? undefined : motor?.bucle('escribano_lee');
	}

	onMount(() => {
		let dejar = () => {};
		let fuera = false;
		void (async () => {
			const [{ MotorDeSonido }, { Grafo }, { Musica }, { mezclar }, { capasDe }, { MANIFIESTO }, datos] =
				await Promise.all([
					import('#lib/audio/motor.ts'),
					import('#lib/audio/grafo.ts'),
					import('#lib/audio/lugar.ts'),
					import('#lib/audio/mezcla.ts'),
					import('#lib/audio/musica.ts'),
					import('#lib/audio/manifiesto.ts'),
					manifiesto()
				]);
			if (fuera) return;
			const nuevo = new MotorDeSonido({
				tabla: SONIDOS,
				manifiesto: { ...datos, dial: MANIFIESTO.dial, lugares: { ...MANIFIESTO.lugares, ...datos.lugares } },
				ajustes: { ...ajustes },
				alEscribir: (nuevas) => (lineas = nuevas),
				memoria: Number(new URLSearchParams(location.search).get('memoria')) || undefined
			});
			const dejarDeEscuchar = nuevo.escuchar();
			dejar = () => {
				dejarDeEscuchar();
				nuevo.cerrar();
			};
			motor = nuevo;
			Object.assign(window, { sonido: { motor, Grafo, Musica, mezclar, capasDe } });
		})();
		return () => {
			fuera = true;
			dejar();
		};
	});
</script>

<main id="contenido" data-listo={motor ? '' : undefined}>
	<h1>Banco de pruebas del sonido</h1>
	<p>Nada suena hasta el primer clic o la primera tecla.</p>

	<section>
		<h2>Efectos</h2>
		{#each EFECTOS as id (id)}
			<button class="boton boton--secundario" onclick={() => motor?.tocar(id)}>{id}</button>
		{/each}
		<button class="boton boton--secundario" aria-pressed={!!pararBucle} onclick={alternarBucle}>
			Bucle: el Escribano lee
		</button>
	</section>

	<section>
		<h2>Lugar y música</h2>
		<label>
			Lugar
			<select bind:value={lugar}>
				{#each LUGARES as [valor, nombre] (valor)}
					<option value={valor}>{nombre}</option>
				{/each}
			</select>
		</label>
		{#each MOMENTOS as [nombre, momento] (nombre)}
			<button class="boton boton--secundario" onclick={() => motor?.momento(momento)}>
				{nombre}
			</button>
		{/each}
		<button class="boton boton--secundario" onclick={() => motor?.fallo()}>Fallo</button>
	</section>

	<section>
		<h2>Ajustes</h2>
		{#each VOLUMENES as [clave, nombre] (clave)}
			<label>
				{nombre}
				<input type="range" min="0" max="100" bind:value={ajustes[clave]} />
				{ajustes[clave]}
			</label>
		{/each}
		{#each INTERRUPTORES as [clave, nombre] (clave)}
			<label><input type="checkbox" bind:checked={ajustes[clave]} /> {nombre}</label>
		{/each}
		<label><input type="checkbox" bind:checked={leyendo} /> Estoy leyendo</label>
		<label><input type="checkbox" bind:checked={silenciado} /> Silenciado (tecla M)</label>
	</section>

	<DelJuego lugares={Object.fromEntries(LUGARES.map(([id, nombre]) => [id, nombre.replace('Del juego: ', '')]))} />

	<!-- Quien usa lector de pantalla recibe cada evento con su propio texto (plan 5.13.7). -->
	<ul class="subtitulos" aria-hidden="true" data-testid="subtitulos">
		{#each lineas as linea (linea.texto)}
			<li>{comoSeLee(linea)}</li>
		{/each}
	</ul>
</main>

<style>
	main {
		padding: 1rem 1rem 8rem;
	}
	section > * {
		margin: 0 0.5rem 0.5rem 0;
	}
	label {
		display: block;
	}
	/* Los nombres largos no ensanchan la página en una pantalla estrecha. */
	select {
		max-width: 100%;
	}
	.subtitulos {
		position: fixed;
		left: 1rem;
		bottom: 1rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.subtitulos li {
		padding: 0.25rem 0.5rem;
		background: var(--pizarra);
		color: var(--texto);
	}
</style>

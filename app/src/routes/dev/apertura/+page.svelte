<script lang="ts">
	// Banco de pruebas de la apertura: las cajas que se ven abrirse y sus dos versiones. Solo existe en
	// desarrollo (ver `+page.ts`).
	//
	// Sirve para que el usuario apruebe el aspecto en su pantalla, de noche y de día
	// (docs/plan/spikes/s6-revision.md), y para las pruebas de Playwright
	// (app/test/e2e/apertura.spec.ts). Parámetros de la dirección (todos opcionales):
	// - `?caja=hucha`, `caja-fuerte`, `distrito` o `camara`;
	// - `?movimiento=completo`, `reducido` o `ninguno` (por defecto, el del ajuste, que sigue al sistema);
	// - `?version=corta` o `completa`; cuántos fotogramas tiene cada una lo dice `partituraDe`;
	// - `?escala=1x` o `2x` (por defecto, la regla de 5.7.4); `?formato=avif` o `webp`;
	// - `?mandada=si`: se abre como en una partida, desde fuera del componente.
	import { page } from '$app/state';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';
	import Apertura, { type Grabado, type MedidaPreparar } from '#lib/caja/Apertura.svelte';
	import {
		cargarManifiesto,
		NOMBRES_DE_CAJA,
		partituraDe,
		RENDERS,
		type Manifiesto,
		type Reproduccion,
		type TipoDeCaja,
		type Version
	} from '#lib/caja/apertura.ts';
	import { leerIndice } from '#lib/nucleo/indice.ts';

	type Movimiento = 'sistema' | 'completo' | 'reducido' | 'ninguno';
	const parametro = (nombre: string) => page.url.searchParams.get(nombre) ?? '';
	const uno = <T extends string>(v: string, permitidos: readonly T[], defecto: T): T =>
		(permitidos as readonly string[]).includes(v) ? (v as T) : defecto;

	/** Los del juego. */
	let grabados = $state.raw<Grabado[]>([]);
	void leerIndice().then(({ distritos }) => {
		grabados = distritos.flatMap(({ pestillo, nombre }) => (pestillo ? { texto: pestillo, distrito: nombre } : []));
	}, console.error);

	const CAJAS = Object.keys(NOMBRES_DE_CAJA) as TipoDeCaja[];
	let caja = $state<TipoDeCaja>(uno(parametro('caja'), CAJAS, 'caja-fuerte'));
	let movimiento = $state<Movimiento>(
		uno(parametro('movimiento'), ['sistema', 'completo', 'reducido', 'ninguno'], 'sistema')
	);
	let version = $state<Version>(uno(parametro('version'), ['completa', 'corta'], 'completa'));
	let escala = $state(uno(parametro('escala'), ['auto', '1x', '2x'], 'auto'));
	let formato = $state(uno(parametro('formato'), ['auto', 'avif', 'webp'], 'auto'));
	let compararDial = $state(false);
	const mandada = parametro('mandada') === 'si';
	let abriendo = $state(false);

	const modo = $derived(ajustes.resuelto?.tema ?? 'noche');
	const movimientoUsado = $derived(
		movimiento === 'sistema' ? (ajustes.resuelto?.movimiento ?? 'completo') : movimiento
	);

	let preparada = $state<MedidaPreparar | null>(null);
	let reproduccion = $state<Reproduccion | null>(null);
	/** Los de todas las cajas que tienen render, para la tabla de pesos. */
	let manifiestos = $state.raw<Manifiesto[]>([]);
	void Promise.all(Object.values(RENDERS).map(({ base }) => cargarManifiesto(base))).then(
		(todos) => (manifiestos = todos)
	);
	const recursos = $derived(manifiestos.flatMap(({ recursos }) => Object.entries(recursos)));
	const cuantos = (cual: Version) => {
		const { fotogramas } = partituraDe(caja, cual);
		return RENDERS[caja] ? ` (${fotogramas} fotogramas)` : '';
	};

	const kb = (b: number) => `${(b / 1024).toLocaleString('es-ES', { maximumFractionDigits: 1 })} KB`;
	const ms = (n: number) => `${Math.round(n).toLocaleString('es-ES')} ms`;
	const NOMBRES: Record<string, string> = {
		'comun_caja-fuerte-frontal': 'Caja fuerte, sin dial (ART-T02)',
		'comun_caja-fuerte-apertura': 'Su apertura, 24 fotogramas (ART-S01)',
		'comun_caja-fuerte-apertura-corta': 'La corta, 12 fotogramas (ART-S01b)',
		'comun_hucha-frontal': 'Hucha, sin dial (ART-T03)',
		'comun_hucha-apertura': 'Su apertura, 16 fotogramas (ART-S02)',
		'comun_caja-distrito-frontal': 'Caja del distrito, sin dial (ART-T03)',
		'comun_caja-distrito-apertura': 'Su apertura, 24 fotogramas; la corta son 12 de ellos'
	};
</script>

<svelte:head>
	<title>La apertura de las cajas. Revientacajas</title>
</svelte:head>

<header class="cabecera">
	<h1>La apertura de las cajas</h1>
	<div class="herramientas">
		<a href="/dev/mecanismos">Los mecanismos</a>
		<a href="/dev/tema">Muestrario del tema</a>
		<ConmutadorTema />
	</div>
</header>

<main id="contenido">
	<form class="mandos" onsubmit={(e) => e.preventDefault()}>
		<label>
			Caja
			<select bind:value={caja}>
				{#each CAJAS as cual (cual)}<option value={cual}>{NOMBRES_DE_CAJA[cual]}</option>{/each}
			</select>
		</label>
		<label>
			Movimiento
			<select bind:value={movimiento}>
				<option value="sistema">Como el ajuste ({ajustes.resuelto?.movimiento ?? 'completo'})</option>
				<option value="completo">Completas</option>
				<option value="reducido">Reducidas</option>
				<option value="ninguno">Mínimas</option>
			</select>
		</label>
		<label>
			Versión
			<select bind:value={version}>
				<option value="completa">Completa{cuantos('completa')}</option>
				<option value="corta">Corta{cuantos('corta')}</option>
			</select>
		</label>
		<label>
			Escala
			<select bind:value={escala}>
				<option value="auto">La de esta pantalla</option>
				<option value="1x">1x</option>
				<option value="2x">2x</option>
			</select>
		</label>
		<label>
			Formato
			<select bind:value={formato}>
				<option value="auto">AVIF y, si no, WebP</option>
				<option value="avif">Solo AVIF</option>
				<option value="webp">Solo WebP</option>
			</select>
		</label>
		<label class="casilla">
			<input type="checkbox" bind:checked={compararDial} />
			Ver el fotograma 01 (dial 3D) en lugar del dial SVG
		</label>
	</form>

	<div class={['escena', { camara: caja === 'camara' }]}>
		<div class="hueco">
			<Apertura
				{modo}
				movimiento={movimientoUsado}
				{version}
				tipo={caja}
				ruedas={caja === 'hucha' ? 3 : caja === 'distrito' ? 7 : 5}
				{grabados}
				conceptos={['Entregar la llave', 'La fotocopia', 'Se mira y no se toca']}
				botin={{
					monedas: 480,
					pestillo: caja === 'distrito' ? { parada: 5, dorado: false } : undefined,
					insignias: caja === 'distrito' ? ['Manos de seda'] : []
				}}
				escala={escala as 'auto' | '1x' | '2x'}
				formato={formato as 'auto' | 'avif' | 'webp'}
				{compararDial}
				abriendo={mandada ? abriendo : undefined}
				alPreparar={(m) => {
					preparada = m;
					reproduccion = null;
				}}
				alReproducir={(r) => (reproduccion = r)}
			/>
			{#if mandada}
				<button type="button" class="boton boton--principal" onclick={() => (abriendo = true)}>Abrir desde fuera</button>
			{/if}
		</div>

		<section class="medidas" aria-labelledby="t-medidas">
			<h2 id="t-medidas">Medidas en este navegador</h2>
			{#if !RENDERS[caja]}
				<p>Esta caja está dibujada: no tiene fotogramas que preparar.</p>
			{:else if preparada}
				<dl>
					<dt>Fotogramas listos</dt>
					<dd id="medida-listos" data-valor={preparada.msListos}>
						{preparada.fotogramas} en {ms(preparada.msListos)}
						<span class="tenue">(descargados en {ms(preparada.msDescarga)}; el límite es 1300 ms)</span>
					</dd>
					<dt>Archivos</dt>
					<dd id="medida-archivos" data-formato={preparada.formato} data-escala={preparada.escala}>
						{preparada.formato.toUpperCase()} a {preparada.escala}, {preparada.modo === 'dia' ? 'día' : 'noche'}:
						{kb(preparada.bytes)}
					</dd>
				</dl>
			{:else}
				<p>Preparando los fotogramas…</p>
			{/if}
			{#if reproduccion}
				<dl>
					<dt>Reproducción</dt>
					<dd
						id="medida-reproduccion"
						data-pintados={reproduccion.pintados.length}
						data-saltados={reproduccion.saltados}
						data-peor={reproduccion.peorHuecoMs}
						data-saltada={reproduccion.saltada}
						data-huecos={reproduccion.huecosMs.join(' ')}
					>
						{reproduccion.pintados.length} fotogramas pintados, {reproduccion.saltados} saltados;
						{ms(reproduccion.duracionMs)} (se esperaban {ms(reproduccion.esperadoMs)}); peor hueco entre
						fotogramas de pantalla, {ms(reproduccion.peorHuecoMs)}{reproduccion.saltada ? '; saltada' : ''}
					</dd>
				</dl>
			{/if}

			{#if recursos.length > 0}
				<h2>Pesos (6.12.1)</h2>
				<table>
					<thead>
						<tr><th scope="col">Recurso</th><th scope="col">Modo</th><th scope="col">AVIF 2x</th><th scope="col">WebP 2x</th><th scope="col">AVIF 1x</th></tr>
					</thead>
					<tbody>
						{#each recursos as [nombre, r] (nombre)}
							{#each Object.entries(r.modos) as [m, e] (m)}
								<tr>
									<th scope="row">{NOMBRES[nombre] ?? nombre}</th>
									<td>{m === 'dia' ? 'Día' : 'Noche'}</td>
									<td>{kb(e['2x'].avif.bytes)}</td>
									<td>{kb(e['2x'].webp.bytes)}</td>
									<td>{kb(e['1x'].avif.bytes)}</td>
								</tr>
							{/each}
						{/each}
					</tbody>
				</table>
				<p class="tenue">
					Presupuesto, a 2x y en AVIF, por modo: capa frontal ≤ 25 KB (30 en la hucha y en la del distrito), apertura ≤
					500 KB, corta ≤ 260 KB y la de la hucha, ≤ 220 KB.
				</p>
			{/if}
		</section>
	</div>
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
		/* La luz sobresale de la caja: en un móvil, que no ensanche la página. */
		overflow-x: clip;
	}
	.mandos {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: var(--esp-4);
		margin-bottom: var(--esp-5);
	}
	.mandos label {
		display: grid;
		gap: var(--esp-1);
	}
	.mandos .casilla {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		min-height: var(--zona-pulsable);
	}
	select {
		min-height: var(--zona-pulsable);
		font: inherit;
		color: var(--texto);
		background: var(--esmalte-alto);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		padding: 0 var(--esp-2);
	}
	.escena {
		display: grid;
		grid-template-columns: minmax(0, 480px) minmax(0, 1fr);
		gap: var(--esp-6);
		align-items: start;
	}
	.hueco {
		container: apertura / inline-size;
	}
	/* La cámara lleva sus quince pestillos al lado: las medidas, debajo. */
	.escena.camara {
		grid-template-columns: minmax(0, 1fr);
		--ancho-de-la-caja: 36rem;
	}
	@media (max-width: 900px) {
		.escena {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.medidas h2 {
		font-size: 1.25rem;
		margin: var(--esp-4) 0 var(--esp-2);
	}
	dl {
		margin: 0 0 var(--esp-3);
	}
	dt {
		font-weight: 700;
	}
	dd {
		margin: 0 0 var(--esp-2);
	}
	.tenue {
		color: var(--texto-tenue);
	}
	table {
		border-collapse: collapse;
	}
	th,
	td {
		text-align: left;
		padding: var(--esp-1) var(--esp-3) var(--esp-1) 0;
		border-bottom: 1px solid var(--borde);
		font-variant-numeric: tabular-nums;
	}
	td {
		white-space: nowrap;
	}
	/* En un móvil no caben las cinco: se queda sin el WebP a 2x, que es el que menos se descarga. */
	@media (max-width: 30rem) {
		:is(th, td):nth-child(4) {
			display: none;
		}
	}
</style>

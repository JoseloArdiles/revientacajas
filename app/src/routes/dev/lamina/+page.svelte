<script lang="ts">
	// Banco de pruebas de la lámina (spike S3). Solo existe en desarrollo (ver `+page.ts`).
	//
	// Sirve para la prueba manual con NVDA (docs/plan/spikes/s3-prueba-nvda.md) y para las pruebas
	// de Playwright (app/test/e2e/lamina.spec.ts). Parámetros de la dirección:
	// - `?guion=G06-dos-pases-de-obra`: qué guion se abre (por defecto, el primero);
	// - `?movimiento=completo`, `reducido` o `ninguno`: el nivel de movimiento (`data-movimiento`);
	//   sin él, el que ha puesto `tema-inicial.js` (Reducidas si el sistema pide menos movimiento);
	// - `?tema=dia` o `noche`.
	import { page } from '$app/state';
	import Lamina from '#lib/visual/Lamina.svelte';
	import { anchoDeLamina } from '#lib/visual/lamina.ts';
	import { guionResuelto, guionesDisponibles, type GuionResuelto } from '#lib/nucleo/motor.ts';
	import './tokens-lamina.css';

	let ids = $state<string[]>([]);
	let guion = $state<GuionResuelto | null>(null);
	let error = $state('');
	let anchoPx = $state(0);

	const elegido = $derived(page.url.searchParams.get('guion') ?? ids[0] ?? '');
	// Desde 900 px, la lámina ocupa media pantalla; por debajo, todo el ancho (ver `Lamina.svelte`).
	const ancho = $derived(anchoDeLamina(anchoPx >= 900 ? anchoPx / 2 : anchoPx));
	let movimiento = $state(
		page.url.searchParams.get('movimiento') ??
			document.documentElement.dataset.movimiento ??
			'completo'
	);
	let tema = $state(page.url.searchParams.get('tema') ?? 'noche');

	$effect(() => {
		guionesDisponibles().then(
			(lista) => (ids = lista),
			(e) => (error = String(e))
		);
	});

	$effect(() => {
		if (!elegido || anchoPx === 0) return;
		const id = elegido;
		const a = ancho;
		guionResuelto(id, a).then(
			(g) => (guion = g),
			(e) => (error = String(e))
		);
	});

	$effect(() => {
		const raiz = document.documentElement;
		raiz.dataset.movimiento = movimiento;
		raiz.dataset.tema = tema;
	});
</script>

<svelte:head>
	<title>Banco de pruebas de la lámina (S3)</title>
</svelte:head>

<main bind:clientWidth={anchoPx}>
	<h1>Banco de pruebas de la lámina</h1>
	<form class="mandos" onsubmit={(e) => e.preventDefault()}>
		<label>
			Guion
			<select
				value={elegido}
				onchange={(e) => {
					const url = new URL(location.href);
					url.searchParams.set('guion', e.currentTarget.value);
					location.assign(url);
				}}
			>
				{#each ids as id (id)}
					<option value={id}>{id}</option>
				{/each}
			</select>
		</label>
		<label>
			Movimiento
			<select bind:value={movimiento}>
				<option value="completo">Completas</option>
				<option value="reducido">Reducidas</option>
				<option value="ninguno">Mínimas</option>
			</select>
		</label>
		<label>
			Modo de color
			<select bind:value={tema}>
				<option value="noche">Noche</option>
				<option value="dia">Día</option>
			</select>
		</label>
		<span class="ancho">Disposición a {ancho} unidades</span>
	</form>

	{#if error}
		<p role="alert">La lámina no se ha podido dibujar: {error}</p>
	{:else if guion}
		{#key guion.id}
			<Lamina {guion} />
		{/key}
	{:else}
		<p>Cargando el motor de memoria…</p>
	{/if}
</main>

<style>
	:global(body) {
		margin: 0;
		background: var(--esmalte);
		color: var(--texto);
		font-family: var(--fuente-texto);
	}
	main {
		max-width: 1200px;
		margin: 0 auto;
		padding: 16px 24px 48px;
		display: grid;
		gap: 16px;
	}
	h1 {
		margin: 0;
		font-size: 1.5rem;
	}
	.mandos {
		display: flex;
		flex-wrap: wrap;
		gap: 12px 24px;
		align-items: end;
	}
	label {
		display: grid;
		gap: 4px;
		font-weight: 600;
	}
	select {
		min-height: 40px;
		font: inherit;
	}
	.ancho {
		color: var(--texto-tenue);
	}
</style>

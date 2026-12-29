<script lang="ts" module>
	// Fuera del componente: mientras baja se puede salir de Ajustes y seguir jugando, y al volver se ve por dónde va.
	const copia = $state({
		estado: 'mirando' as 'mirando' | 'sin-preparar' | 'roto' | 'falta' | 'bajando' | 'entero',
		/** En bytes: lo que ocupa todo y lo que ya está. */
		total: 0,
		guardado: 0,
		/** Lo último que ha pasado. */
		dicho: ''
	});
	let control: AbortController | undefined;
	/** Solo se mira una vez a la vez, aunque se salga y se vuelva a entrar deprisa. */
	let mirando: Promise<void> | undefined;
</script>

<script lang="ts">
	// «Guardar el juego en este equipo» (plan 5.14.2 y 6.11.1): cuánto falta por bajar, el botón, la barra y cómo ha
	// acabado. Nunca empieza solo. Qué se baja y cómo está en `lib/guardar-el-juego.ts`.
	import { onMount, tick } from 'svelte';
	import { RECURSOS } from '#lib/cache-de-recursos.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import Rail from '#lib/expediente/Rail.svelte';
	import {
		archivosDelJuego,
		bajar,
		esteEquipo,
		hueco,
		losQueFaltan,
		megas,
		peso,
		preparado,
		type Archivo,
		type Final
	} from '#lib/guardar-el-juego.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { pedirPermanencia, type Permanencia } from '#lib/partidas/navegador.ts';
	import * as textos from '#lib/textos.ts';

	/** Al empezar se le pide al navegador que no borre nada: también cuenta para las partidas. */
	let { permanencia = $bindable() }: { permanencia?: Permanencia } = $props();

	let aviso: HTMLElement | undefined = $state();
	const bajando = $derived(copia.estado === 'bajando');
	const cifras = $derived(`${megas(copia.guardado)} de ${megas(copia.total)} MB`);
	const ahorra = !!(navigator as Navigator & { connection?: { saveData?: boolean } }).connection?.saveData;

	const LO_QUE_LA_HA_CORTADO: Partial<Record<Final, string>> = {
		parado: 'Parado. Lo que ya está guardado se queda, y se sigue desde ahí.',
		'sin-red': 'Se ha cortado la conexión. Lo que ya está guardado se queda: sigue cuando vuelvas a tener red.',
		'sin-espacio': 'Este navegador se ha quedado sin sitio. Libera espacio en el equipo y sigue desde ahí.'
	};
	const noHanLlegado = (n: number) =>
		n === 1
			? 'No ha llegado 1 archivo. Vuelve a intentarlo: solo se pide ese.'
			: `No han llegado ${textos.numero(n)} archivos. Vuelve a intentarlo: solo se piden esos.`;

	/** Mira en la caché lo que hay de verdad: es lo que se dice, no lo que se cree haber bajado. */
	async function contar(): Promise<Archivo[]> {
		const archivos = await archivosDelJuego(await esteEquipo($state.snapshot(ajustes.sonido)));
		const faltan = await losQueFaltan(archivos);
		copia.total = peso(archivos);
		copia.guardado = copia.total - peso(faltan);
		return faltan;
	}

	/** Cuenta y deja la pantalla como toque. Devuelve los que faltan. */
	async function mirar(): Promise<number> {
		const faltan = await contar();
		copia.estado = faltan.length > 0 ? 'falta' : 'entero';
		return faltan.length;
	}

	function romper(e: unknown) {
		console.error(e);
		copia.estado = 'roto';
		copia.dicho =
			e instanceof DOMException
				? 'Este navegador no deja guardar el juego en esta ventana (pasa en modo incógnito).'
				: 'No se ha podido mirar lo que falta. Recarga la página para volver a intentarlo.';
	}

	async function alEntrar() {
		if (bajando) return;
		copia.estado = 'mirando';
		copia.dicho = '';
		try {
			if (await preparado()) await mirar();
			else copia.estado = 'sin-preparar';
		} catch (e) {
			romper(e);
		}
	}
	onMount(() => {
		mirando ??= alEntrar().finally(() => (mirando = undefined));
	});

	async function guardar() {
		copia.estado = 'bajando';
		copia.dicho = 'Guardando el juego.';
		const { signal } = (control = new AbortController());
		// Sin esperar: puede preguntar, y mientras tanto se va bajando.
		void pedirPermanencia().then((p) => (permanencia = p));
		try {
			const faltan = await contar();
			const libres = await hueco();
			if (libres < peso(faltan)) {
				copia.estado = 'falta';
				copia.dicho = `No cabe: faltan ${megas(peso(faltan))} MB, y a este navegador le quedan ${megas(libres)}. Libera espacio en el equipo y vuelve a intentarlo.`;
				return;
			}
			const final = await bajar(faltan, signal, ({ bytes }) => (copia.guardado += bytes));
			const quedan = await mirar();
			copia.dicho =
				quedan === 0
					? 'El juego está guardado en este equipo.'
					: (LO_QUE_LA_HA_CORTADO[final] ?? noHanLlegado(quedan));
		} catch (e) {
			romper(e);
		}
	}

	async function borrar() {
		try {
			await caches.delete(RECURSOS);
			await mirar();
			copia.dicho = 'Copia borrada. Tus partidas siguen como estaban.';
		} catch (e) {
			romper(e);
		}
	}

	/** Si el botón que se ha pulsado ya no está, el foco va a lo que ha pasado. */
	async function yElFoco(trabajo: Promise<void>) {
		await trabajo;
		await tick();
		if (document.activeElement === document.body) aviso?.focus();
	}

	function pulsar(e: MouseEvent) {
		// El segundo clic de un doble clic la pararía nada más empezar.
		if (e.detail > 1) return;
		if (bajando) control?.abort();
		else void yElFoco(guardar());
	}
</script>

{#if copia.estado !== 'entero'}
	<p>
		El arte y el sonido se bajan la primera vez que hacen falta. Si los guardas ahora, podrás jugar sin conexión a
		cualquier parada.
	</p>
{/if}

{#if copia.estado === 'mirando'}
	<p class="tenue">Mirando lo que falta…</p>
{:else if copia.estado === 'sin-preparar'}
	<p>
		El juego todavía no está preparado para abrirse sin conexión en este navegador. Recarga la página para volver a
		intentarlo.
	</p>
{:else if copia.estado === 'entero'}
	<p>Está todo guardado: {megas(copia.total)} MB. Ya puedes jugar sin conexión a cualquier parada.</p>
	<p class="tenue" id="borrar-la-copia">
		Borrar la copia quita solo el arte y el sonido, no tus partidas. Para jugar sin conexión habrá que bajarlos otra vez.
	</p>
	<p>
		<button
			class="boton boton--texto"
			aria-describedby="borrar-la-copia"
			onclick={() => void yElFoco(borrar())}
		>
			<Icono nombre="papelera" />Borrar la copia del juego
		</button>
	</p>
{:else if copia.estado !== 'roto'}
	{#if bajando}
		<div class="barra">
			<Rail nombre="Lo que ya está guardado" parte={copia.guardado / (copia.total || 1)} texto={cifras} />
			<span>{cifras}</span>
		</div>
		<p class="tenue">
			Puedes seguir jugando mientras tanto. Si cierras o recargas el juego se para, y otro día sigue desde ahí.
		</p>
	{:else}
		<p>
			{#if copia.guardado > 0}
				Faltan unos {megas(copia.total - copia.guardado)} MB, de {megas(copia.total)}.
			{:else}
				Son unos {megas(copia.total)} MB.
			{/if}
			{#if ahorra}<strong>Tienes puesto el ahorro de datos: mejor espera a tener wifi.</strong>{/if}
		</p>
	{/if}
	<p>
		<!-- Es el mismo botón: así, al pulsarlo, el foco no se pierde. -->
		<button class="boton boton--secundario" onclick={pulsar}>
			{#if bajando}
				Parar
			{:else}
				<Icono nombre="descargar" />{copia.guardado > 0 ? 'Guardar lo que falta' : 'Guardar el juego'}
			{/if}
		</button>
	</p>
{/if}
<p class="dicho" role="status" tabindex="-1" bind:this={aviso}>{copia.dicho}</p>

<style>
	p {
		max-width: 60ch;
		margin: 0;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.barra {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
	}
	.barra > :global(.rail) {
		flex: 1 1 12rem;
		max-width: 32rem;
	}
	.barra span {
		font-variant-numeric: tabular-nums;
	}
	/* Vacío también está: si apareciera a la vez que su texto, un lector de pantalla podría no decirlo. */
	.dicho {
		font-weight: 600;
	}
</style>

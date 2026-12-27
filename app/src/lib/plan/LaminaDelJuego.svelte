<script lang="ts">
	// Una lámina dentro de otra pantalla. Su motor se descarga la primera vez que hace falta una: mientras
	// llega, el resto de la página ya se puede leer.
	//
	// «Ampliar la lámina» la pone delante, a pantalla completa (P12, plan 4.7.4), sin salir de donde se está: lo que
	// haya a medio contestar sigue ahí al volver. La dirección cambia, así que el botón de atrás del navegador la
	// cierra y, al recargar, se ve la misma en su propia página.
	import { tick, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { laminaEnElDiario, type DesdeDonde } from '#lib/diario/pantallas.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { leido } from '#lib/estado/lecturas.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { abrirLaminas, type MotorLaminas } from '#lib/nucleo/laminas.ts';
	import { rutaDeLamina } from '#lib/rutas.ts';
	import Lamina from '#lib/visual/Lamina.svelte';
	import { anchoDeLamina } from '#lib/visual/lamina.ts';

	interface Props {
		id: string;
		/** Se vuelve a mirar, y eso se cuenta aparte. */
		desdeCuaderno?: boolean;
		/** Mientras se piensa la respuesta, el último paso que se enseña (ver `Lamina`). */
		hasta?: number;
		empezar?: number;
		/** Está en su propia página: ya es la grande. */
		sola?: boolean;
		/** Desde dónde se ha abierto, para el diario. */
		desde?: DesdeDonde;
	}

	let { id, desdeCuaderno = false, hasta, empezar = 1, sola = false, desde }: Props = $props();

	let motor = $state.raw<MotorLaminas>();
	let fallo = $state(false);
	let ancho = $state(0);
	let anchoAmpliada = $state(0);

	const ampliada = $derived(!sola && page.state.lamina === id);
	/** Con una dirección escrita a mano puede no existir. */
	const guionDe = (px: number) => {
		if (!motor || px === 0) return undefined;
		try {
			return motor.guion(id, anchoDeLamina(px));
		} catch (e) {
			console.error(e);
			return null;
		}
	};
	const guion = $derived(guionDe(ancho));
	const guionAmpliado = $derived(ampliada ? guionDe(anchoAmpliada) : undefined);

	async function cargar() {
		fallo = false;
		try {
			motor = await abrirLaminas();
		} catch (e) {
			console.error(e);
			fallo = true;
		}
	}
	$effect(() => void cargar());

	// Mirar una lámina entera cuenta, y volver atrás para fijarse mejor, también. Se apunta al ver el último paso
	// que faltaba y, lo que venga después, al irse.
	let vistos = new Set<number>();
	let pasosAtras = 0;
	let entera = false;
	/** Por dónde va: al ampliarla y al volver se sigue en el mismo paso. */
	let paso = $state(untrack(() => empezar));

	function apuntar(guion: string, entera: boolean) {
		leido({ tipo: 'Lamina', guion, entera, pasos_atras: pasosAtras, desde_cuaderno: desdeCuaderno });
		pasosAtras = 0;
	}
	function alIr(a: number, haciaAtras: boolean) {
		paso = a;
		vistos.add(a);
		if (haciaAtras) pasosAtras++;
		if (entera || vistos.size < (guion?.pasos.length ?? Infinity)) return;
		entera = true;
		apuntar(id, true);
	}
	/** Apuntar algo cambia la partida, y con ella lo que nos pasan: lo que cuenta es si la lámina es otra. */
	const cual = $derived(id);
	$effect(() => {
		const esta = cual;
		const primero = untrack(() => empezar);
		paso = primero;
		vistos = new Set([primero]);
		entera = false;
		return () => {
			if (pasosAtras > 0 || (desdeCuaderno && !entera)) apuntar(esta, false);
		};
	});

	laminaEnElDiario(() => ({
		guion: cual,
		pasos: Math.min(hasta ?? Infinity, guion?.pasos.length ?? 0),
		vistos,
		desde: desde ?? (desdeCuaderno || !hasta ? 'cuaderno' : 'reto'),
		sitio
	}));

	// --- Ampliada ---------------------------------------------------------------------------------------

	let sitio: HTMLElement;
	let enlace = $state<HTMLElement>();
	/** Lo que ocupaba, para que la página de detrás no se encoja ni se mueva. */
	let alto = $state(0);

	const volver = $derived.by(() => {
		const donde = page.route.id ?? '';
		if (donde.endsWith('/plan')) return 'Volver al plan';
		return donde.includes('/cuaderno') || desdeCuaderno ? 'Volver al Cuaderno' : 'Volver a la rueda';
	});

	function ampliar(e: MouseEvent) {
		// Con Ctrl o con el botón del medio se abre en otra pestaña, como cualquier enlace.
		if (e.ctrlKey || e.metaKey || e.shiftKey || e.button !== 0) return;
		e.preventDefault();
		alto = sitio.offsetHeight;
		void goto(rutaDeLamina(juego.indice, id, hasta), { shallow: true, state: { lamina: id } });
	}

	function delante(dialogo: HTMLDialogElement) {
		dialogo.showModal();
		return () => void tick().then(() => enlace?.focus());
	}
	/** Se abre para verla: con el foco en ella, las flechas ya mueven la manivela, sin tener que entrar con Tab. */
	function alaLamina(donde: HTMLElement) {
		donde.querySelector<HTMLElement>('.lamina')?.focus({ preventScroll: true });
	}
</script>

<div class="sitio" bind:this={sitio} bind:clientWidth={ancho} style:min-height={ampliada ? `${alto}px` : undefined}>
	{#if guion && ampliada}
		<p>La lámina está ampliada.</p>
	{:else if guion}
		<Lamina {guion} {hasta} empezar={paso} {alIr} amplia={sola} />
		{#if !sola}
			<a
				bind:this={enlace}
				class="boton boton--texto ampliar"
				href={rutaDeLamina(juego.indice, id, hasta)}
				onclick={ampliar}
			>
				<Icono nombre="lupa" tam={20} />Ampliar la lámina
			</a>
		{/if}
	{:else if guion === null}
		<p role="alert">Esta lámina no existe en Herrumbre.</p>
	{:else if fallo}
		<p role="alert">
			La lámina no se ha podido cargar. El texto de la página dice lo mismo.
			<button class="boton boton--secundario" onclick={() => void cargar()}>Volver a intentarlo</button>
		</p>
	{:else}
		<p>Cargando la lámina…</p>
	{/if}
</div>

{#if ampliada}
	<!-- Escape cierra el diálogo: es lo mismo que volver atrás. -->
	<dialog
		{@attach delante}
		aria-label="Lámina a pantalla completa"
		oncancel={(e) => {
			e.preventDefault();
			history.back();
		}}
	>
		<header>
			<!-- svelte-ignore a11y_autofocus -->
			<button class="boton boton--secundario" autofocus onclick={() => history.back()}>
				<Icono nombre="atras" tam={20} />{volver}
			</button>
		</header>
		<div class="hoja" bind:clientWidth={anchoAmpliada}>
			{#if guionAmpliado}
				<div {@attach alaLamina}><Lamina guion={guionAmpliado} {hasta} empezar={paso} {alIr} amplia /></div>
			{/if}
		</div>
	</dialog>
{/if}

<style>
	.sitio {
		min-width: 0;
	}
	.ampliar {
		margin-top: var(--esp-2);
	}
	dialog {
		width: 100vw;
		max-width: none;
		height: 100dvh;
		max-height: none;
		margin: 0;
		padding: 0;
		overflow: auto;
		border: 0;
		background: var(--esmalte);
		color: var(--texto);
	}
	dialog[open] {
		animation: aparecer var(--dur-base) var(--curva-salida);
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	header,
	.hoja {
		max-width: 100rem;
		margin-inline: auto;
		padding: var(--esp-4) var(--esp-5) 0;
	}
	.hoja {
		padding-bottom: var(--esp-5);
	}
	@media (max-width: 599px) {
		header,
		.hoja {
			padding-inline: var(--esp-3);
		}
		.hoja {
			padding-bottom: 0;
		}
	}
</style>

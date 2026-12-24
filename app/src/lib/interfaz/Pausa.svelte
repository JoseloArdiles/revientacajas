<script lang="ts">
	// La pausa (P23, plan 4.4.5): seguir, ajustar lo urgente o salir. Salir no cuesta nada y no pregunta: la caja
	// espera como está.
	import { tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import BotonDeSonido from './BotonDeSonido.svelte';
	import ComoSeVe from './ComoSeVe.svelte';
	import Dialogo from './Dialogo.svelte';
	import Icono from './Icono.svelte';
	import { paneles } from './paneles.svelte.ts';

	interface Props {
		abierta: boolean;
		/** Dónde se está: «El Puerto» y «Caja fuerte 2 de 4. Rueda 3 de 5.». */
		titulo: string;
		donde: string;
		/** El botón de cerrar la pausa. */
		seguir?: string;
		/** Hay una combinación elegida que se perdería al salir. */
		avisoSinProbar?: boolean;
		/** Justo antes de irse a otra pantalla. */
		alSalir?: () => void;
	}

	let {
		abierta = $bindable(),
		titulo,
		donde,
		seguir = 'Seguir en la caja',
		avisoSinProbar = false,
		alSalir
	}: Props = $props();

	const id = $props.id();

	/** «hace 3 segundos»: se mira al abrir la pausa. */
	const guardado = $derived.by(() => {
		if (!abierta) return '';
		if (juego.sinGuardar) return `No se ha podido guardar tu progreso. ${juego.sinGuardar}`;
		if (juego.guardadaEl === undefined) return '';
		const segundos = Math.max(1, Math.round((Date.now() - juego.guardadaEl) / 1000));
		const cuando = new Intl.RelativeTimeFormat('es-ES');
		return segundos < 60
			? `Guardado ${cuando.format(-segundos, 'second')}.`
			: `Guardado ${cuando.format(-Math.round(segundos / 60), 'minute')}.`;
	});

	function ir(ruta: '/' | '/plano' | '/ajustes/aspecto') {
		alSalir?.();
		abierta = false;
		void goto(ruta);
	}

	/** Un panel del marco, en lugar de la pausa. Primero se cierra ella: así, al cerrar el panel, el foco vuelve a su botón. */
	async function abrir(panel: NonNullable<typeof paneles.abierto>) {
		abierta = false;
		await tick();
		paneles.abierto = panel;
	}
</script>

<Dialogo bind:abierto={abierta} titulo="Pausa" ancho="medio">
	<p class="donde"><strong>{titulo}.</strong> {donde}</p>
	<p class="tenue">Tu progreso se guarda solo al terminar cada rueda. {guardado}</p>
	{#if avisoSinProbar}<p>Tu combinación sin probar no se guarda.</p>{/if}
	<p>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (abierta = false)}>
			{seguir}
		</button>
	</p>

	<section class="rapidos" aria-labelledby={id}>
		<h3 {id}>Ajustes rápidos</h3>
		<ComoSeVe />
		<p class="sonido"><BotonDeSonido conTexto /></p>
	</section>

	<p class="salidas">
		<button class="boton boton--secundario" onclick={() => ir('/plano')}>
			<Icono nombre="plano" tam={20} />Volver al plano
		</button>
		<button class="boton boton--secundario" onclick={() => ir('/')}>
			<Icono nombre="casa" tam={20} />Volver a la portada
		</button>
		<button class="boton boton--texto" onclick={() => ir('/ajustes/aspecto')}>
			<Icono nombre="engranaje" tam={20} />Todos los ajustes
		</button>
		<button class="boton boton--texto" onclick={() => void abrir('atajos')}>Atajos de teclado</button>
		<button class="boton boton--texto" onclick={() => void abrir('recientes')}>Avisos recientes</button>
	</p>
</Dialogo>

<style>
	p {
		margin: 0 0 var(--esp-3);
	}
	.tenue {
		color: var(--texto-tenue);
	}
	/* Los mandos, en su panel hundido. */
	.rapidos {
		margin-top: var(--esp-5);
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--esmalte);
		box-shadow: var(--grabado);
	}
	h3 {
		margin: 0 0 var(--esp-3);
		font-size: 1.125rem;
	}
	.sonido {
		margin: var(--esp-4) 0 0;
	}
	.salidas {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin: var(--esp-5) 0 0;
	}
</style>

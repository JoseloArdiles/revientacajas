<script lang="ts">
	// Una ronda de principio a fin: la empieza (o la sigue donde se dejó), la juega en la cerradura de siempre y
	// enseña su resumen. Cada ruta solo dice qué ronda es.
	import { untrack, type Snippet } from 'svelte';
	import Cerradura from '#lib/cerradura/Cerradura.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import { Rechazo, type Asunto } from '#lib/nucleo/motor.ts';
	import ResumenDeRonda, { type Hecha } from './ResumenDeRonda.svelte';
	import * as rondas from './rondas.ts';

	interface Props {
		asunto: Asunto;
		/** Por qué no se puede empezar ahora. Si está, ni se intenta: se enseña esto. */
		cerrada?: Snippet;
		detalle?: string;
		nota?: string;
	}
	let { asunto, cerrada, detalle, nota }: Props = $props();

	let lista = $state(false);
	let error = $state('');
	let hecha = $state.raw<Hecha>();

	const clave = $derived(rondas.rutaDeRonda(asunto));
	const enJuego = $derived(juego.vista?.en_juego);
	const suya = $derived(rondas.esElMismo(asunto, enJuego?.ronda));

	async function empezar() {
		lista = false;
		error = '';
		hecha = undefined;
		// Ya se terminó y se ha recargado la página: el golpe del día no se puede repetir, pero sí volver a ver.
		if (suya && enJuego?.abierta && cerrada) {
			resumir();
			return;
		}
		if (cerrada) return;
		try {
			await juego.jugar({ tipo: 'EmpezarRonda', asunto });
			lista = true;
		} catch (e) {
			// Una prueba o un examen ya terminado hoy no se repite, pero al recargar se puede volver a ver.
			const deAcceso = asunto.tipo === 'PruebaDeAcceso' || asunto.tipo === 'ExamenDeAcceso';
			if (deAcceso && suya && enJuego?.abierta) return resumir();
			if (!(e instanceof Rechazo)) console.error(e);
			error = e instanceof Error ? e.message : String(e);
		}
	}
	// Se entra una vez por ronda: lo que pase después en la partida no la empieza otra vez.
	$effect(() => {
		void clave;
		untrack(() => void empezar());
	});

	/** La ronda ha terminado: su resumen lo tiene el núcleo hasta que se empiece otra cosa. */
	function resumir() {
		const cerradura = juego.vista?.en_juego?.cerradura;
		if (cerradura?.tipo !== 'Ruedas' || !cerradura.resumen) return;
		const { resumen, ruedas } = cerradura;
		hecha = { resumen, total: ruedas.length, sello: juego.motor.expediente().sellos.at(-1) };
	}

	/** «Dejar la mesa»: la práctica se acaba cuando quien practica quiere. Sus ruedas las cuenta el evento: el resumen del
	 *  núcleo solo tiene las de la última vuelta. */
	async function dejar() {
		const { eventos, vista } = await juego.jugar({ tipo: 'Dejar' });
		const fin = eventos.find((e) => e.tipo === 'RondaTerminada');
		const cerradura = vista.en_juego?.cerradura;
		const resumen = cerradura?.tipo === 'Ruedas' ? (cerradura.resumen ?? undefined) : undefined;
		hecha = { resumen, total: fin?.total ?? 0, aciertos: fin?.aciertos ?? 0 };
	}
</script>

<svelte:head>
	{#if hecha || !lista}<title>{rondas.NOMBRES[asunto.tipo]}. Revientacajas</title>{/if}
</svelte:head>

{#if hecha}
	<ResumenDeRonda {asunto} {hecha} />
{:else if lista && suya && enJuego?.cerradura.tipo === 'Ruedas'}
	<!-- Va antes que `cerrada`: al terminar el golpe del día ya no se puede empezar otro, pero falta verlo abrirse. -->
	{#key clave}
		<Cerradura
			alAbrirse={resumir}
			{detalle}
			nota={nota ?? rondas.REGLAS[asunto.tipo]}
			alDejar={rondas.enLaMesa(asunto) ? () => void dejar() : undefined}
		/>
	{/key}
{:else if error || cerrada}
	<Barra titulo={rondas.NOMBRES[asunto.tipo]} monedas={juego.vista?.monedas}>
		<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
	</Barra>
	<main id="contenido">
		{#if cerrada}
			{@render cerrada()}
		{:else}
			<Problema titulo="Ahora no se puede empezar">
				<p>{error}</p>
				{#snippet botones()}
					<a class="boton boton--principal" href="/plano">Volver al plano</a>
				{/snippet}
			</Problema>
		{/if}
	</main>
{/if}

<style>
	main {
		max-width: 46rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>

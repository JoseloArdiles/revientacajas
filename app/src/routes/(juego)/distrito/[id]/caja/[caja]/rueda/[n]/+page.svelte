<script lang="ts">
	// La cerradura (P08). La rueda de la dirección es solo informativa: la que toca la dice el núcleo.
	import { untrack } from 'svelte';
	import { beforeNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import Cerradura from '#lib/cerradura/Cerradura.svelte';
	import Taquilla from '#lib/cerradura/Taquilla.svelte';
	import Escenas from '#lib/escena/Escenas.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import {
		cajaDeLaRuta,
		rutaDelResumen,
		rutaDeParada,
		rutaDeRueda,
		rutaParaEscribir
	} from '#lib/rutas.ts';
	import { taller } from '#lib/taller/estado.svelte.ts';

	interface Props {
		data: { parada: Parada };
		params: { id: string; caja: string; n: string };
	}
	let { data, params }: Props = $props();

	const caja = $derived(juego.vista && cajaDeLaRuta(juego.vista, data.parada, params.caja));

	let lista = $state(false);
	let error = $state('');

	async function entrar() {
		lista = false;
		error = '';
		const puesta = juego.vista?.en_juego;
		// Una caja que no existe (una dirección mal copiada) lleva a la parada sin decir que se abre después.
		if (!caja || caja.acceso === 'Bloqueada') {
			await goto(`${rutaDeParada(data.parada)}${caja ? '?aviso=bloqueada' : ''}`, { replace: true });
			return;
		}
		// Ya se abrió: entrar otra vez la empezaría de nuevo, y eso se pide con el botón de su resumen (`repetir.ts`).
		if (puesta?.caja?.id === caja.id ? puesta.abierta : caja.acceso === 'Abierta') {
			await goto(rutaDelResumen(caja), { replace: true });
			return;
		}
		// Con el taller listo, la caja del distrito se escribe (canon K98). También se puede pedir el montaje.
		const sinEmpezar = caja.reto_de_escribir && caja.acceso === 'Disponible';
		if (sinEmpezar && !page.url.searchParams.has('montaje') && (await taller.preparado())) {
			await goto(rutaParaEscribir(caja), { replace: true });
			return;
		}
		try {
			// Si estaba a medias, sigue por donde iba.
			await juego.jugar({ tipo: 'EmpezarCaja', parada: data.parada, caja: caja.id });
			lista = true;
		} catch (e) {
			console.error(e);
			error = e instanceof Error ? e.message : String(e);
		}
	}
	// Se entra una vez por caja: ni lo que pase después en la partida ni pasar de rueda, que cambia la dirección, la
	// empiezan otra vez.
	const cual = $derived(`${data.parada}/${params.caja}`);
	$effect(() => {
		void cual;
		untrack(() => void entrar());
	});

	function ponerLaRueda(rueda: number) {
		if (!caja || String(rueda) === params.n) return;
		void goto(rutaDeRueda(caja, rueda), { replace: true, reset: false });
	}

	function alAbrirse() {
		if (caja) void goto(rutaDelResumen(caja), { replace: true });
	}

	// «Confirmar al salir de una caja» (Ajustes, Juego). De serie no se pregunta, porque no se pierde nada.
	let adonde = $state.raw<URL>();
	let seguro = false;
	beforeNavigate(({ to, cancel, willUnload, shallow }) => {
		if (seguro || willUnload || shallow || !to || !ajustes.valores.confirmarSalida) return;
		if (!lista || !juego.vista?.en_juego || juego.vista.en_juego.abierta) return;
		if (to.route.id?.includes('/rueda/') && to.params?.caja === params.caja) return;
		cancel();
		adonde = to.url;
	});
	function salir() {
		seguro = true;
		if (adonde) void goto(adonde);
	}

	const cerradura = $derived(juego.vista?.en_juego?.cerradura);
	const escena = $derived(juego.escenaPendiente(data.parada));
</script>

{#if error}
	<main id="contenido">
		<Problema solo titulo="No se ha podido abrir esta caja">
			<p>{error}</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={() => void entrar()}>Volver a intentarlo</button>
				<a class="boton boton--secundario" href="/plano">Volver al plano</a>
			{/snippet}
		</Problema>
	</main>
{:else if lista && caja && cerradura}
	{#key caja.id}
		{#if escena && !juego.vista?.en_juego?.abierta}
			<!-- Lo que se cuenta antes de esta caja, si no se ha visto ya. -->
			<Escenas parada={data.parada} />
		{:else if cerradura.tipo === 'Ruedas'}
			<Cerradura alCambiarDeRueda={ponerLaRueda} {alAbrirse} />
		{:else}
			<Taquilla {caja} taquilla={cerradura} {alAbrirse} />
		{/if}
	{/key}
{/if}

<Dialogo bind:abierto={() => adonde !== undefined, () => (adonde = undefined)} titulo="¿Salir de la caja?">
	<p>Se queda como está, para seguir cuando quieras. Lo que tengas a medias en esta rueda no se guarda.</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={salir}>Salir</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (adonde = undefined)}>Seguir en la caja</button>
	{/snippet}
</Dialogo>

<style>
	main {
		padding: var(--esp-5);
	}
</style>

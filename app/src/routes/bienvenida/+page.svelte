<script lang="ts">
	// Antes de subir al tren (P03, plan 4.4.3), solo la primera vez. Ya está todo elegido: se puede cambiar o
	// subir sin mirar nada. Lo de «¿Has programado alguna vez?» no se guarda ni se envía: solo recomienda.
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { juego, ultimaPartida } from '#lib/estado/juego.svelte.ts';
	import ComoSeVe from '#lib/interfaz/ComoSeVe.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { AjustesDeJuego } from '#lib/nucleo/motor.ts';
	import Importar from '#lib/partidas/Importar.svelte';
	import Figura from '#lib/perfil/Figura.svelte';
	import Nombre from '#lib/perfil/Nombre.svelte';
	import { DIFICULTADES, POR_DEFECTO, SIN_NOMBRE } from '#lib/perfil/perfil.ts';
	import { rutaDeParada } from '#lib/rutas.ts';

	/** Se llega desde «¿Quién juega?», con otra partida ya empezada. */
	const otra = $derived(page.url.searchParams.has('nueva'));

	let perfil = $state({ ...POR_DEFECTO });
	let programado = $state<'nunca' | 'un poco' | 'si'>();
	let dificultad = $state<AjustesDeJuego['dificultad']>('oficial');
	let subiendo = $state(false);
	let error = $state('');

	onMount(async () => {
		// Con una partida empezada, esto ya se eligió. Se vuelve a preguntar solo para «Nueva partida».
		if (otra) return;
		if ((await ultimaPartida()) !== undefined) await goto('/', { replace: true });
	});

	async function subir(e: SubmitEvent) {
		e.preventDefault();
		if (subiendo) return;
		subiendo = true;
		error = '';
		try {
			await juego.nueva();
			await juego.jugar({
				tipo: 'CambiarPerfil',
				perfil: { ...perfil, alias: perfil.alias.trim() || SIN_NOMBRE }
			});
			const ajustes = juego.vista?.ajustes;
			if (ajustes && ajustes.dificultad !== dificultad) {
				await juego.jugar({ tipo: 'CambiarAjustesDeJuego', ajustes: { ...ajustes, dificultad } });
			}
			await goto(rutaDeParada(0));
		} catch (problema) {
			console.error(problema);
			error = problema instanceof Error ? problema.message : String(problema);
			subiendo = false;
		}
	}
</script>

<svelte:head><title>Antes de subir al tren. Revientacajas</title></svelte:head>

<header>
	<Placa titulo="Antes de subir al tren" />
	{#if otra}<a href="/partidas">Volver a las partidas</a>{/if}
</header>

<main id="contenido">
	<p>Ya está todo elegido. Cámbialo si quieres; también podrás hacerlo después en Ajustes.</p>

	<form onsubmit={subir}>
		<div class="columnas">
			<div class="columna">
				<Nombre bind:perfil />

				<fieldset>
					<legend class="pregunta">¿Has programado alguna vez?</legend>
					<div class="en-fila">
						{#each [['nunca', 'Nunca'], ['un poco', 'Un poco'], ['si', 'Sí']] as const as [valor, nombre] (valor)}
							<label class="opcion">
								<input type="radio" name="programado" value={valor} bind:group={programado} />{nombre}
							</label>
						{/each}
					</div>
					<p class="ayuda">
						Solo sirve para recomendarte una dificultad; no cambia nada por su cuenta.
					</p>
					<!-- La región está siempre: así un lector de pantalla dice lo que aparezca en ella. -->
					<div role="status">
						{#if programado === 'si'}
							<p class="consejo">
								<strong>Si ya sabes Rust, no hace falta empezar de cero.</strong> En la ficha de cada distrito tienes
								su prueba de acceso: 8 ruedas sin pistas ni alarmas. Con 7 aciertos queda convalidado y se abre
								el siguiente.
							</p>
						{/if}
					</div>
				</fieldset>

				<fieldset>
					<legend class="pregunta">¿Cómo de exigentes quieres las cerraduras?</legend>
					{#each DIFICULTADES as [valor, nombre, que] (valor)}
						<label class="opcion">
							<input type="radio" name="dificultad" value={valor} bind:group={dificultad} />
							<span><strong>{nombre}:</strong> {que}</span>
						</label>
					{/each}
					<p class="ayuda" role="status">
						{programado === 'nunca'
							? 'Si es tu primera vez, Aprendiz te deja equivocarte sin coste.'
							: 'Puedes cambiarlo cuando quieras sin perder nada.'}
					</p>
				</fieldset>
			</div>

			<div class="columna">
				<Figura bind:perfil />
				<section aria-labelledby="titulo-leer">
					<h2 id="titulo-leer" class="pregunta">¿Cómo lees mejor?</h2>
					<ComoSeVe />
					<details>
						<summary>Consejos si usas lector de pantalla</summary>
						<p>
							Para leer código, sube el nivel de puntuación de tu lector a «Todo»: así dice las llaves,
							los puntos y coma y las exclamaciones.
						</p>
					</details>
				</section>
			</div>
		</div>

		{#if error}<p class="error" role="alert">{error}</p>{/if}
		<div class="final">
			<button class="boton boton--principal" aria-disabled={subiendo}>
				{subiendo ? 'Subiendo…' : 'Subir al tren'}
			</button>
			<span>
				¿Ya tienes una partida guardada?
				<Importar alImportar={() => void goto('/')} />
			</span>
		</div>
	</form>
</main>

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-5);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	header a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	main {
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.columnas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 27rem), 1fr));
		gap: var(--esp-6);
	}
	.columna {
		display: grid;
		align-content: start;
		gap: var(--esp-5);
	}
	.pregunta {
		display: block;
		margin: 0 0 var(--esp-2);
		padding: 0;
		font-family: var(--fuente-titulos);
		font-size: 1.1875rem;
		font-weight: 600;
		line-height: 1.3;
	}
	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}
	.ayuda {
		margin: var(--esp-1) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.consejo {
		margin: var(--esp-3) 0 0;
		padding: var(--esp-3) var(--esp-4);
		border-left: 4px solid var(--laton);
		border-radius: 0 var(--radio-ficha) var(--radio-ficha) 0;
		background: var(--esmalte-alto);
	}
	.opcion {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
	}
	.opcion input {
		flex: none;
		width: 1.25rem;
		height: 1.25rem;
		accent-color: var(--laton);
	}
	.en-fila {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--esp-5);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		cursor: pointer;
	}
	details p {
		margin: 0;
	}
	.final {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-6);
		margin-top: var(--esp-6);
	}
	.error {
		color: var(--error);
		font-weight: 600;
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>

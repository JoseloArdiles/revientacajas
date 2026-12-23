<script lang="ts">
	// Antes de subir al tren (P03, plan 4.4.3), solo la primera vez. Ya está todo elegido: se puede cambiar o
	// subir sin mirar nada. Lo de «¿Has programado alguna vez?» no se guarda ni se envía: solo recomienda.
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { juego, ultimaPartida } from '#lib/estado/juego.svelte.ts';
	import ComoSeVe from '#lib/interfaz/ComoSeVe.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { AjustesDeJuego, Perfil } from '#lib/nucleo/motor.ts';
	import Importar from '#lib/partidas/Importar.svelte';
	import { rutaDeParada } from '#lib/rutas.ts';

	const LETRAS = 20;
	const SIN_NOMBRE = 'Gato';

	const TRATOS: [Perfil['trato'], string, string][] = [
		['neutro', 'Sin género', 'Te esperan en el Puerto'],
		['femenino', 'En femenino', 'Bienvenida'],
		['masculino', 'En masculino', 'Bienvenido']
	];
	const DIFICULTADES: [AjustesDeJuego['dificultad'], string, string][] = [
		['aprendiz', 'Aprendiz', 'pistas más baratas y alarmas que avisan sin costar nada.'],
		['oficial', 'Oficial', 'el equilibrio con el que está pensado el juego.'],
		['maestro', 'Maestro', 'pistas más caras, sin lámina durante el reto y más botín.']
	];
	const PANUELOS: [Perfil['panuelo'], string, string][] = [
		['panuelo_laton', 'Latón', 'var(--laton)'],
		['panuelo_granate', 'Granate', 'var(--granate)'],
		['panuelo_azul_telegrafo', 'Azul telégrafo', '#3b6ea5'],
		['panuelo_cardenillo', 'Cardenillo', 'var(--cardenillo)']
	];
	const SILUETAS: [Perfil['silueta'], string][] = [
		['a', 'M8 60C9 46 18 42 32 42s23 4 24 18ZM32 14a12 12 0 1 1 0 24 12 12 0 0 1 0-24Z'],
		['b', 'M6 60C8 47 16 41 32 41s24 6 26 19ZM20 30c0-20 24-20 24 0 0 14-24 14-24 0ZM18 20h28v4H18Z'],
		['c', 'M12 60c0-13 8-18 20-18s20 5 20 18ZM21 27c0-18 22-18 22 0 5 8 1 15-3 13-4 3-12 3-16 0-4 2-8-5-3-13Z']
	];

	let alias = $state(SIN_NOMBRE);
	let trato = $state<Perfil['trato']>('neutro');
	let programado = $state<'nunca' | 'un poco' | 'si'>();
	let dificultad = $state<AjustesDeJuego['dificultad']>('oficial');
	let silueta = $state<Perfil['silueta']>('a');
	let panuelo = $state<Perfil['panuelo']>('panuelo_laton');
	let subiendo = $state(false);
	let error = $state('');

	const quedan = $derived(LETRAS - alias.length);

	onMount(async () => {
		// Con una partida empezada, esto ya se eligió.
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
				perfil: { alias: alias.trim() || SIN_NOMBRE, trato, silueta, panuelo }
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

<header><Placa titulo="Antes de subir al tren" /></header>

<main>
	<p>Ya está todo elegido. Cámbialo si quieres; también podrás hacerlo después en Ajustes.</p>

	<form onsubmit={subir}>
		<div class="columnas">
			<div class="columna">
				<div>
					<label class="pregunta" for="alias">¿Cómo te llaman en Herrumbre?</label>
					<input
						id="alias"
						class="campo"
						type="text"
						bind:value={alias}
						maxlength={LETRAS}
						autocomplete="nickname"
						aria-describedby="ayuda-alias"
					/>
					<p id="ayuda-alias" class="ayuda">Hasta {LETRAS} letras. Se guarda solo en este equipo.</p>
					<p class="ayuda" role="status">
						{quedan <= 5 ? (quedan === 1 ? 'Queda 1 letra.' : `Quedan ${quedan} letras.`) : ''}
					</p>
				</div>

				<fieldset>
					<legend class="pregunta">¿Cómo te hablamos?</legend>
					{#each TRATOS as [valor, nombre, saludo] (valor)}
						<label class="opcion">
							<input type="radio" name="trato" value={valor} bind:group={trato} />
							<span>
								{nombre}: «{saludo}{valor === 'neutro' ? '' : `, ${alias.trim() || SIN_NOMBRE}`}»
							</span>
						</label>
					{/each}
				</fieldset>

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
				<fieldset>
					<legend class="pregunta">Tu silueta</legend>
					<div class="en-fila">
						{#each SILUETAS as [valor, dibujo] (valor)}
							<label class="silueta">
								<input type="radio" name="silueta" value={valor} bind:group={silueta} />
								<svg viewBox="0 0 64 64" aria-hidden="true"><path d={dibujo} /></svg>
								{valor.toUpperCase()}
							</label>
						{/each}
					</div>
				</fieldset>
				<fieldset>
					<legend class="pregunta">Tu pañuelo</legend>
					<div class="en-fila">
						{#each PANUELOS as [valor, nombre, color] (valor)}
							<label class="opcion">
								<input type="radio" name="panuelo" value={valor} bind:group={panuelo} />
								<span class="color" style:background={color} aria-hidden="true"></span>{nombre}
							</label>
						{/each}
					</div>
				</fieldset>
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
		padding: var(--esp-4) var(--esp-5) 0;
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
	#alias {
		width: min(100%, 22rem);
	}
	.ayuda {
		margin: var(--esp-1) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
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
	.silueta {
		position: relative;
		display: grid;
		justify-items: center;
		width: 5.5rem;
		padding: var(--esp-2);
		border-radius: var(--radio-ficha);
		cursor: pointer;
	}
	.silueta input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
	.silueta svg {
		width: 4rem;
		height: 4rem;
		fill: var(--texto-tenue);
	}
	.silueta:has(input:checked) {
		background: var(--esmalte-alto);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	.silueta:has(input:checked) svg {
		fill: var(--laton);
	}
	.silueta:has(input:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	.color {
		width: 1.25rem;
		height: 1.25rem;
		border-radius: 50%;
		box-shadow: inset 0 0 0 1px var(--borde);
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

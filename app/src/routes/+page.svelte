<script lang="ts">
	// Esqueleto del spike S1: un reto «¿Compila?» pintado desde el núcleo en Rust.
	import { onMount } from 'svelte';
	import {
		cargarMotor,
		minutosAhora,
		type Evento,
		type Motor,
		type Respuesta,
		type VistaPartida
	} from '#lib/nucleo/motor.ts';
	import { avisarListo, esEscritorio } from '#lib/plataforma.ts';

	let motor: Motor | undefined;
	let version = $state('');
	let vista = $state<VistaPartida | undefined>();
	let elegida = $state<Respuesta | undefined>();
	let eventos = $state<Evento[]>([]);
	let error = $state('');

	const explicacion = $derived(
		eventos.find((e) => e.tipo === 'ExplicacionLista')
	);

	onMount(async () => {
		try {
			const cargado = await cargarMotor();
			motor = cargado.motor;
			version = cargado.version;
			vista = motor.vista();
			// Marca para medir el arranque (criterios del spike S1).
			performance.mark('nucleo-listo');
			await avisarListo(version);
		} catch (e) {
			error = String(e);
		}
	});

	function responder(accion: 'probar' | 'no-lo-se') {
		if (!motor || !vista?.reto) return;
		try {
			const resultado =
				accion === 'probar' && elegida
					? motor.despachar(
							{ tipo: 'Responder', reto: vista.reto.id, respuesta: elegida, tiempo_ms: 0 },
							minutosAhora()
						)
					: motor.despachar({ tipo: 'NoLoSe', reto: vista.reto.id }, minutosAhora());
			eventos = resultado.eventos;
		} catch (e) {
			error = String(e);
		}
	}

	function siguienteRueda() {
		if (!motor) return;
		eventos = [];
		elegida = undefined;
		vista = motor.vista();
	}

	const nombreRespuesta: Record<Respuesta, string> = {
		Compila: 'Compila',
		NoCompila: 'No compila'
	};
</script>

<main>
	<header>
		<h1>Revientacajas</h1>
		<p class="placa">
			Esqueleto S1 · núcleo {version || '…'} · {esEscritorio() ? 'escritorio' : 'web'}
			{#if esEscritorio()}· <a href="/taller">Ir al taller</a>{/if}
			<!-- Solo en desarrollo: en la app de escritorio no hay barra de direcciones para llegar. -->
			{#if import.meta.env.DEV}· <a href="/dev/editor">Banco del editor</a>{/if}
		</p>
	</header>

	{#if error}
		<p class="error" role="alert">{error}</p>
	{:else if !vista?.reto}
		<p>Cargando el núcleo…</p>
	{:else}
		<section aria-labelledby="titulo-reto">
			<p class="contador">
				Rueda {vista.rueda} de {vista.total_ruedas} · alineadas: {vista.ruedas_alineadas} · pilotos:
				{vista.pilotos}
			</p>
			<h2 id="titulo-reto">{vista.reto.titulo}</h2>
			<p>{vista.reto.enunciado}</p>
			<pre class="codigo"><code
					>{#each vista.reto.fichas as ficha, i (i)}<span class={ficha.clase}>{ficha.texto}</span
						>{/each}</code
				></pre>

			{#if explicacion?.tipo === 'ExplicacionLista'}
				<div class="veredicto" role="status">
					<p class="titular">{explicacion.correcta ? '¡Clac! Rueda alineada' : 'Esta vez no'}</p>
					<p>
						La respuesta era: <strong>{nombreRespuesta[explicacion.respuesta_correcta]}</strong>.
					</p>
					<p>{explicacion.explicacion}</p>
					<button type="button" onclick={siguienteRueda}>Siguiente rueda</button>
				</div>
			{:else}
				<fieldset>
					<legend>Tu combinación</legend>
					{#each ['Compila', 'NoCompila'] as const as opcion (opcion)}
						<label>
							<input type="radio" name="respuesta" value={opcion} bind:group={elegida} />
							{nombreRespuesta[opcion]}
						</label>
					{/each}
				</fieldset>
				<div class="acciones">
					<button type="button" disabled={!elegida} onclick={() => responder('probar')}>
						Probar combinación
					</button>
					<button type="button" class="secundario" onclick={() => responder('no-lo-se')}>
						No lo sé todavía
					</button>
				</div>
			{/if}
		</section>
	{/if}
</main>

<style>
	:global(body) {
		margin: 0;
		background: #12241f;
		color: #f1ead8;
		font-family: system-ui, sans-serif;
		line-height: 1.5;
	}
	main {
		max-width: 46rem;
		margin: 0 auto;
		padding: 2rem 1.25rem;
	}
	h1 {
		font-family: Georgia, serif;
		color: #e8c35a;
		margin: 0;
	}
	.placa a {
		color: #e8c35a;
	}
	.placa,
	.contador {
		color: #b9b29e;
		font-size: 0.9rem;
	}
	.codigo {
		background: #0b1714;
		border: 1px solid #3c4f47;
		border-radius: 6px;
		padding: 1rem;
		overflow-x: auto;
		font-size: 0.95rem;
	}
	/* Código sobrio (canon K87): sin azul, naranja, latón ni rojo. */
	.PalabraClave {
		font-weight: 700;
	}
	.Macro {
		font-style: italic;
	}
	.Texto {
		color: #cfe3c8;
	}
	.Comentario {
		color: #8e9a90;
	}
	fieldset {
		border: 1px solid #3c4f47;
		border-radius: 6px;
		display: flex;
		gap: 1.5rem;
	}
	.acciones {
		display: flex;
		gap: 0.75rem;
		margin-top: 1rem;
	}
	button {
		font: inherit;
		padding: 0.6rem 1rem;
		border-radius: 6px;
		border: 1px solid #e8c35a;
		background: #e8c35a;
		color: #12241f;
		cursor: pointer;
	}
	button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}
	button.secundario {
		background: transparent;
		color: #f1ead8;
	}
	button:focus-visible {
		outline: 3px solid #f1ead8;
		outline-offset: 2px;
	}
	.veredicto {
		border-left: 4px solid #e8c35a;
		padding: 0.25rem 1rem;
		margin-top: 1rem;
	}
	.titular {
		font-weight: 700;
		font-size: 1.1rem;
	}
	.error {
		color: #ffd0c4;
	}
</style>

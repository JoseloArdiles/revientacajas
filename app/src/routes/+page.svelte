<script lang="ts">
	// Portada provisional: la caja de ejemplo del núcleo, con dos retos «¿Compila?» (los dos pasos de
	// T03). Las pantallas del prólogo (P01, P08...) la sustituirán en H1a.
	import { onMount } from 'svelte';
	import {
		cargarMotor,
		minutosAhora,
		type Evento,
		type Motor,
		type Respuesta,
		type Salida,
		type Veredicto,
		type VistaPartida
	} from '#lib/nucleo/motor.ts';
	import { avisarListo, esEscritorio } from '#lib/plataforma.ts';

	type Lado = 'Compila' | 'NoCompila';

	let motor: Motor | undefined;
	let version = $state('');
	let vista = $state<VistaPartida | undefined>();
	// Primero «Compila» o «No compila»; después, qué opción del segundo paso.
	let lado = $state<Lado | undefined>();
	let segundo = $state<number | undefined>();
	let eventos = $state<Evento[]>([]);
	let error = $state('');

	// La portada solo sabe pintar cajas con ruedas; la taquilla tendrá su propia pantalla.
	const cerradura = $derived.by(() => {
		const actual = vista?.en_juego?.cerradura;
		return actual?.tipo === 'Ruedas' ? actual : undefined;
	});
	const cuerpo = $derived.by(() => {
		const actual = cerradura?.reto?.cuerpo;
		return actual?.tipo === 'Compila' ? actual : undefined;
	});
	const segundoPaso = $derived.by(() => {
		if (!cuerpo || !lado) return undefined;
		return lado === 'Compila'
			? { pregunta: '¿Qué imprime?', opciones: cuerpo.salidas.map(leerSalida) }
			: { pregunta: '¿Por qué no compila?', opciones: cuerpo.motivos };
	});
	const elegida = $derived.by((): Respuesta | undefined => {
		if (!lado || segundo === undefined) return undefined;
		return lado === 'Compila'
			? { tipo: 'Compila', salida: segundo }
			: { tipo: 'NoCompila', motivo: segundo, linea: null };
	});
	const explicacion = $derived(
		eventos.find((e) => e.tipo === 'ExplicacionLista')?.explicacion
	);
	const comentarios = $derived(
		explicacion?.partes.flatMap((p) => (p.comentario ? [p.comentario] : [])) ?? []
	);

	onMount(async () => {
		try {
			const cargado = await cargarMotor();
			motor = cargado.motor;
			version = cargado.version;
			// Abrir el juego también es una acción: el núcleo no tiene reloj y así sabe qué día es.
			motor.despachar({ tipo: 'Entrar' }, minutosAhora());
			empezarCaja();
			// Marca para medir el arranque (criterios del spike S1).
			performance.mark('nucleo-listo');
			await avisarListo(version);
		} catch (e) {
			error = String(e);
		}
	});

	function empezarCaja() {
		const primera = motor?.vista().cajas[0];
		if (!motor || !primera) return;
		const { id: caja, parada } = primera;
		olvidarRespuesta();
		vista = motor.despachar({ tipo: 'EmpezarCaja', parada, caja }, minutosAhora()).vista;
	}

	function responder(accion: 'probar' | 'no-lo-se') {
		const reto = cerradura?.reto;
		if (!motor || !reto) return;
		try {
			const resultado =
				accion === 'probar' && elegida
					? motor.despachar(
							{
								tipo: 'Responder',
								reto: reto.id,
								respuesta: elegida,
								seguridad: null,
								tiempo_ms: 0
							},
							minutosAhora()
						)
					: motor.despachar({ tipo: 'NoLoSe', reto: reto.id }, minutosAhora());
			eventos = resultado.eventos;
		} catch (e) {
			error = String(e);
		}
	}

	function siguienteRueda() {
		if (!motor) return;
		olvidarRespuesta();
		vista = motor.vista();
	}

	function olvidarRespuesta() {
		eventos = [];
		lado = undefined;
		segundo = undefined;
	}

	function leerSalida({ texto, panico }: Salida): string {
		return panico ? `${texto.trimEnd()}\ny se detiene con un error` : texto.trimEnd();
	}

	/** Una respuesta de «¿Compila?» en palabras: el lado y lo elegido en el segundo paso. */
	function leerRespuesta(respuesta: Respuesta): { lado: Lado; detalle: string } | undefined {
		const salida = respuesta.tipo === 'Compila' ? cuerpo?.salidas[respuesta.salida] : undefined;
		if (salida) return { lado: 'Compila', detalle: leerSalida(salida) };
		const motivo = respuesta.tipo === 'NoCompila' ? cuerpo?.motivos[respuesta.motivo] : undefined;
		return motivo ? { lado: 'NoCompila', detalle: motivo } : undefined;
	}

	const nombreLado: Record<Lado, string> = { Compila: 'Compila', NoCompila: 'No compila' };
	const titulares: Record<Veredicto, string> = {
		Abierta: '¡Clac! Rueda alineada',
		AbiertaConNota: '¡Clac! Rueda alineada',
		Casi: 'Casi',
		Alarma: 'Esta vez no',
		Desconocida: 'No tengo esa respuesta en mis planos',
		NoLoSe: 'Vamos a mirarlo'
	};
	/** Lo que se dice al acertar solo el primer paso. */
	const casi: Record<Lado, string> = {
		Compila: 'Has visto que compila, pero no imprime eso.',
		NoCompila: 'Has visto que no compila, pero el motivo es otro.'
	};
</script>

<main>
	<header>
		<h1>Revientacajas</h1>
		<p class="placa">
			Esqueleto S1 · núcleo {version || '…'} · {esEscritorio() ? 'escritorio' : 'web'}
			{#if esEscritorio()}· <a href="/taller">Ir al taller</a>{/if}
			· <a href="/ajustes/aspecto">Ajustes</a>
			<!-- En el escritorio se abre en el navegador del sistema, no en esta ventana (S9). -->
			· <a href="https://book.rustlang-es.org/" rel="external">El Libro</a>
			<!-- Solo en desarrollo: en la app de escritorio no hay barra de direcciones para llegar. -->
			{#if import.meta.env.DEV}
				· <a href="/dev/editor">Banco del editor</a> · <a href="/dev/tema">Muestrario del tema</a>
			{/if}
		</p>
	</header>

	{#if error}
		<p class="error" role="alert">{error}</p>
	{:else if !cerradura}
		<p>Cargando el núcleo…</p>
	{:else if !cerradura.reto}
		<section aria-labelledby="titulo-abierta">
			<h2 id="titulo-abierta">Caja abierta</h2>
			<p>Has alineado las {cerradura.alineadas} ruedas.</p>
			<button type="button" class="boton boton--principal" onclick={empezarCaja}
				>Empezar otra vez</button
			>
		</section>
	{:else}
		<section aria-labelledby="titulo-reto">
			<p class="contador">
				Rueda {cerradura.rueda} de {cerradura.ruedas.length} · alineadas: {cerradura.alineadas} · pilotos:
				{cerradura.pilotos ?? 0}
			</p>
			<h2 id="titulo-reto">{cerradura.reto.titulo}</h2>
			<p>{cerradura.reto.enunciado}</p>
			<pre class="codigo"><code
					>{#each cerradura.reto.fichas as ficha, i (i)}<span class={ficha.clase}>{ficha.texto}</span
						>{/each}</code
				></pre>

			{#if explicacion}
				<div class="veredicto" role="status">
					<p class="titular">{titulares[explicacion.veredicto]}</p>
					{#if explicacion.veredicto === 'Casi' && lado}
						<p>{casi[lado]}</p>
					{/if}
					{#each comentarios as comentario, i (i)}
						<p>{comentario}</p>
					{/each}
					{#each explicacion.soluciones as solucion, i (i)}
						{@const buena = leerRespuesta(solucion.respuesta)}
						{#if buena}
							<p>La respuesta era: <strong>{nombreLado[buena.lado]}</strong>.</p>
							<p class="detalle">{buena.detalle}</p>
						{/if}
					{/each}
					<p>{explicacion.explicacion}</p>
					<button type="button" class="boton boton--principal" onclick={siguienteRueda}
						>Siguiente rueda</button
					>
				</div>
			{:else}
				<fieldset>
					<legend>Tu combinación</legend>
					{#each ['Compila', 'NoCompila'] as const as opcion (opcion)}
						<label>
							<input
								type="radio"
								name="lado"
								value={opcion}
								bind:group={lado}
								onchange={() => (segundo = undefined)}
							/>
							{nombreLado[opcion]}
						</label>
					{/each}
				</fieldset>
				{#if segundoPaso}
					<fieldset class="segundo-paso">
						<legend>{segundoPaso.pregunta}</legend>
						{#each segundoPaso.opciones as opcion, i (i)}
							<label>
								<input type="radio" name="segundo-paso" value={i} bind:group={segundo} />
								<span class="detalle">{opcion}</span>
							</label>
						{/each}
					</fieldset>
				{/if}
				<div class="acciones">
					<button
						type="button"
						class="boton boton--principal"
						disabled={!elegida}
						onclick={() => responder('probar')}
					>
						Probar combinación
					</button>
					<button
						type="button"
						class="boton boton--secundario"
						onclick={() => responder('no-lo-se')}
					>
						No lo sé todavía
					</button>
				</div>
			{/if}
		</section>
	{/if}
</main>

<style>
	/* Los colores salen de los tokens del tema (spike S8): nada escrito a mano. */
	main {
		max-width: 46rem;
		margin: 0 auto;
		padding: 2rem 1.25rem;
	}
	h1 {
		color: var(--laton);
		margin: 0;
	}
	.placa,
	.contador {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.codigo {
		background: var(--pizarra);
		box-shadow: var(--grabado);
		border-radius: var(--radio-ventanilla);
		padding: 1rem;
		overflow-x: auto;
		font-size: 1rem;
	}
	/* Código sobrio (canon K87): todo en el color del texto, con peso y cursiva. */
	.PalabraClave {
		font-weight: 600;
	}
	.Macro {
		font-weight: 500;
	}
	.Texto {
		font-style: italic;
	}
	.Comentario {
		color: var(--codigo-comentario);
	}
	fieldset {
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem 1.5rem;
	}
	fieldset label {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-height: var(--zona-pulsable);
	}
	fieldset input {
		width: 20px;
		height: 20px;
		accent-color: var(--laton);
	}
	.segundo-paso {
		flex-direction: column;
		margin-top: 1rem;
	}
	/* Las salidas ocupan varias líneas y sus saltos cuentan. */
	.detalle {
		white-space: pre-wrap;
	}
	.acciones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.75rem;
		margin-top: 1rem;
	}
	.veredicto {
		border-left: 4px solid var(--laton);
		padding: 0.25rem 1rem;
		margin-top: 1rem;
	}
	.titular {
		font-weight: 700;
		font-size: 1.25rem;
	}
	.error {
		color: var(--error);
	}
</style>

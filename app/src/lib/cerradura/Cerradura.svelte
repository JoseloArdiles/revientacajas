<script lang="ts">
	// La cerradura (P08, plan 4.6): una caja con ruedas, de principio a fin. Junta la barra, la mesa de trabajo,
	// las pistas, el resultado y la apertura. Sirve también para las rondas (4.6.5): el repaso, el golpe del día o
	// la práctica son la misma pantalla con otra placa y otras reglas. Lo que va pasando lo lleva
	// `ControlDeCerradura`; aquí se pinta y se atienden las teclas.
	import { onDestroy, tick } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { beforeNavigate, goto } from '$app/navigation';
	import Panel from '#lib/cuaderno/Panel.svelte';
	import { cerraduraEnElDiario } from '#lib/diario/pantallas.svelte.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { cambiarSeccion, seccion } from '#lib/estado/documento.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Papel from '#lib/interfaz/Papel.svelte';
	import Pausa from '#lib/interfaz/Pausa.svelte';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import type { Personaje, Seguridad, VistaPista } from '#lib/nucleo/motor.ts';
	import * as rondas from '#lib/ronda/rondas.ts';
	import TiraDeLlaves from '#lib/ronda/TiraDeLlaves.svelte';
	import { nombreEnLaRuta } from '#lib/rutas.ts';
	import Tecla from '#lib/interfaz/Tecla.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import AlAbrirla from './AlAbrirla.svelte';
	import { ControlDeCerradura, pistaGratis } from './cerradura.svelte.ts';
	import { ponEnsayo } from './ensayo.ts';
	import Mesa from './Mesa.svelte';
	import Pistas from './Pistas.svelte';
	import { relato } from './relato.ts';
	import Resultado from './Resultado.svelte';
	import Ruedas from './Ruedas.svelte';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import { atajoDe, esAtajo, teclaDe } from './teclas.ts';
	import type { Borrador, Resuelto, VerLamina } from './tipos.ts';

	interface Props {
		/** La rueda que se está viendo: para la dirección de la página. */
		alCambiarDeRueda?: (rueda: number) => void;
		/** La caja ya está abierta y se ha visto abrirse. En una ronda, se ha terminado. */
		alAbrirse: () => void;
		/** Lo que dice la placa bajo el nombre de la ronda, si no es «Rueda 2 de 5». */
		detalle?: string;
		/** Una línea sobre las reglas de esta ronda. */
		nota?: string;
		/** «Dejar la mesa»: solo en la práctica, que no se acaba sola. */
		alDejar?: () => void;
	}

	let { alCambiarDeRueda, alAbrirse, detalle, nota, alDejar }: Props = $props();

	const control = new ControlDeCerradura({
		alAbrirse: () => {
			salirSinPreguntar = true;
			alAbrirse();
		},
		alCambiarDeRueda: () => {
			if (control.foto.rueda) alCambiarDeRueda?.(control.foto.rueda);
			void tick().then(() => mesa?.enfocarEnunciado());
		}
	});
	onDestroy(() => control.cerrar());

	const SIN_EMPEZAR: Borrador = { falta: '', empezada: false };
	const SEGURIDADES: [Seguridad, string][] = [
		['lo_se', 'Lo sé'],
		['creo_que_si', 'Creo que sí'],
		['lo_dudo', 'Lo dudo']
	];

	let mesa = $state<Mesa>();
	let borrador = $state.raw<Borrador>(SIN_EMPEZAR);
	let seguridad = $state<Seguridad | null>(null);
	/** Con «Lectura fácil» hay menos que decidir, y sin marcarla cuenta lo mismo. */
	const conSeguridad = $derived(control.foto.turno.seguridad && !ajustes.valores.lecturaFacil);
	let aviso = $state('');
	let conPistas = $state(false);
	cerraduraEnElDiario(control, () => conPistas);
	let enPausa = $state(false);
	let yaHayIdea = $state(false);
	let botonDePistas = $state<HTMLButtonElement>();

	const foto = $derived(control.foto);
	ponEnsayo(() => !!foto.reto?.ensayo);
	const caja = $derived(control.caja.caja);
	const ronda = $derived(control.caja.ronda);
	const parada = $derived(juego.vista?.paradas.find((p) => p.parada === caja?.parada));
	const titulo = $derived(ronda ? rondas.NOMBRES[ronda.tipo] : (parada?.nombre ?? ''));
	const origen = $derived(rondas.origenDeLaRueda(ronda, foto, juego.indice));
	const total = $derived(foto.ruedas.length);
	const cualRueda = $derived(foto.rueda ? textos.rueda(foto.rueda, total) : null);
	const donde = $derived(textos.frases(caja && textos.nombreDeCaja(caja), detalle ?? cualRueda));
	/** En el prólogo aún no ha aparecido el Tuerto: las pistas las da el Jefe. Y su revisión es cosa suya. */
	const quien = $derived<Personaje>(
		caja?.parada === 0 || ronda?.tipo === 'Revision' ? 'Jefe' : 'Tuerto'
	);
	const pideA = $derived(quien === 'Jefe' ? 'Pedir pista al Jefe' : 'Pedir pista al Tuerto');

	const golpe = $derived(control.golpe);
	const resuelto = $derived<Resuelto | undefined>(
		golpe && { respuesta: golpe.respuesta, explicacion: golpe.explicacion }
	);
	const relatado = $derived(
		golpe &&
			relato({
				...golpe,
				valia: control.valia,
				quienVende: quien === 'Jefe' ? 'El Jefe' : 'El Tuerto'
			})
	);
	/** Tras un fallo, el botón principal es el de su lámina. */
	const primeroLaLamina = $derived(relatado?.tono !== 'bien' && !!golpe?.explicacion.guion);
	const abiertas = $derived(foto.tuerto?.abiertas ?? []);
	const chuleta = $derived(abiertas.find((p) => p.ejemplo));
	const contestando = $derived(control.fase === 'pregunta');
	/** «Primero, tu corazonada»: Reme pide pensar antes de ver las opciones. */
	const corazonada = $derived(contestando && foto.turno.corazonada && !yaHayIdea);
	const sinProbar = $derived(contestando && borrador.empezada);

	// Con cada pregunta se empieza en limpio.
	let vista = 0;
	$effect.pre(() => {
		if (vista === control.vez) return;
		vista = control.vez;
		borrador = SIN_EMPEZAR;
		seguridad = null;
		aviso = '';
		conPistas = false;
		yaHayIdea = false;
	});

	$effect(() => control.pausar(enPausa));

	async function probar() {
		if (!contestando || corazonada || control.ocupado) return;
		if (!borrador.respuesta) {
			aviso = `${borrador.falta} antes de probar. Si no sabes por dónde empezar, pide una pista o pulsa «No lo sé todavía».`;
			await mesa?.enfocarLoQueFalta();
			return;
		}
		aviso = '';
		conPistas = false;
		if (ensenaElAtajo) yaSabeElAtajo();
		await control.probar(borrador.respuesta, conSeguridad ? seguridad : null);
	}

	// --- «Atajo: Intro» -------------------------------------------------------------------------------

	const YA_SABE = 'atajo_de_probar';
	/** Solo se enseña la primera vez: después de probar una combinación no vuelve a salir. */
	let ensenaElAtajo = $state(!!ajustes.activa && !seccion(ajustes.activa, 'juego')[YA_SABE]);
	function yaSabeElAtajo() {
		ensenaElAtajo = false;
		if (ajustes.activa) cambiarSeccion(ajustes.activa, 'juego', { [YA_SABE]: true });
	}
	/** Donde se escribe, Intro es otra línea u otro campo. */
	const seEscribe = $derived.by(() => {
		const cuerpo = foto.reto?.cuerpo;
		if (!cuerpo) return false;
		return ['Escribir', 'Traza'].includes(cuerpo.tipo) || ('modo' in cuerpo && cuerpo.modo === 'Escribir');
	});

	function noLoSe() {
		if (control.ocupado) return;
		aviso = '';
		conPistas = false;
		void control.noLoSe();
	}

	async function cerrarPistas() {
		conPistas = false;
		await tick();
		botonDePistas?.focus();
	}

	/** En el repaso y en las pruebas de acceso está cerrado: se trata de recordar. */
	const conCuadernoAbierto = $derived(!(ronda && rondas.conCuadernoCerrado(ronda)));
	let conCuaderno = $state(false);

	function tecla(e: KeyboardEvent) {
		if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && contestando && !enPausa) {
			e.preventDefault();
			void probar();
			return;
		}
		if (e.repeat) return;
		const fija = esAtajo(e) ? e.key : undefined;
		const atajo = atajoDe(e);
		if (fija === 'Escape' && conCuaderno) conCuaderno = false;
		else if (fija === 'Escape' && conPistas) void cerrarPistas();
		else if (fija === 'Escape') enPausa = true;
		else if (atajo === 'cuaderno' && conCuadernoAbierto) conCuaderno = !conCuaderno;
		// Durante la corazonada, ni las opciones ni los botones se ven todavía.
		else if (!contestando || corazonada) return;
		// En un botón o un enlace, Intro es pulsarlo.
		else if (fija === 'Enter' && !(e.target as Element).closest('button, a, summary')) void probar();
		else if (atajo === 'noLoSe') noLoSe();
		else if (atajo === 'pista' && foto.tuerto) conPistas = !conPistas;
		else if (atajo === 'seguridad' && conSeguridad) {
			const cual = SEGURIDADES.findIndex(([id]) => id === seguridad);
			seguridad = SEGURIDADES[(cual + 1) % SEGURIDADES.length]?.[0] ?? null;
		} else return;
		e.preventDefault();
	}

	// --- Salir con la combinación a medias (P27-2) ----------------------------------------------------

	let preguntaAlSalir = $state(false);
	let adonde: URL | undefined;
	let salirSinPreguntar = false;

	beforeNavigate(({ to, cancel, willUnload, shallow }) => {
		// Al cerrar la pestaña no se puede preguntar en español, y lo que se pierde es muy poco.
		if (willUnload || salirSinPreguntar || !sinProbar || !to) return;
		// Ampliar una lámina no es irse: la mesa sigue detrás.
		if (shallow) return;
		// Con el ajuste de confirmar siempre, pregunta la página, y solo una vez.
		if (caja && ajustes.valores.confirmarSalida) return;
		// Pasar de una rueda a la siguiente solo cambia la dirección.
		if (to.route.id?.includes('/rueda/') && to.params?.caja === (caja && nombreEnLaRuta(caja.id))) return;
		cancel();
		adonde = to.url;
		preguntaAlSalir = true;
	});

	/** Dejar la mesa es la forma de acabar la práctica: no hay nada que perder ni que preguntar. */
	function dejar() {
		salirSinPreguntar = true;
		alDejar?.();
	}

	function salir() {
		salirSinPreguntar = true;
		preguntaAlSalir = false;
		if (adonde) void goto(adonde);
	}

	// --- El mensaje de `rustc` ------------------------------------------------------------------------

	/** Las primeras veces se está aprendiendo a leerlo: sale desplegado (canon K61). */
	const FICHAS_DESPLEGADAS = 10;
	const desplegado = $derived(
		golpe?.explicacion.dictamen?.tipo === 'NoCompila' &&
			juego.motor.expediente().fichas_leidas < FICHAS_DESPLEGADAS
	);

	const leidas = new SvelteSet<string>();
	$effect(() => {
		// Haber visto la ficha del Escribano cuenta para el Cuaderno y para una insignia.
		const reto = foto.reto?.id;
		const dictamen = golpe?.explicacion.dictamen;
		if (!reto || dictamen?.tipo !== 'NoCompila' || leidas.has(reto)) return;
		leidas.add(reto);
		void juego.jugar({ tipo: 'RegistrarLectura', lectura: { tipo: 'Ficha', reto } }).catch(console.error);
	});
</script>

<svelte:window onkeydown={tecla} />

<svelte:head>
	<title>{textos.frases(titulo, caja && textos.cualCaja(caja), detalle ?? cualRueda)} Revientacajas</title>
</svelte:head>

{#if foto.reto && foto.reto.fichas.length > 0}
	<a
		class="saltar"
		href="#titulo-reto"
		onclick={(e) => {
			e.preventDefault();
			mesa?.enfocarCodigo();
		}}>Saltar al código</a
	>
{/if}
<a
	class="saltar"
	href="#titulo-reto"
	onclick={(e) => {
		e.preventDefault();
		document.getElementById('titulo-reto')?.focus();
	}}>Saltar a tu respuesta</a
>
<Barra
	{titulo}
	detalle={donde}
	bolsa={rondas.enLaMesa(ronda) ? undefined : control.visto.bolsa}
	monedas={control.visto.monedas}
	pilotos={control.visto.pilotos}
	late={control.visto.late}
>
	{#if conCuadernoAbierto}
		<button
			class="boton boton--secundario"
			aria-expanded={conCuaderno}
			aria-keyshortcuts={teclaDe('cuaderno')}
			onclick={() => (conCuaderno = !conCuaderno)}
		>
			<Icono nombre="cuaderno" />Cuaderno
		</button>
	{/if}
	<button class="boton boton--secundario" onclick={() => (enPausa = true)}>
		<Icono nombre="pausa" />Pausa
	</button>
	{#if alDejar}
		<button class="boton boton--secundario" onclick={dejar}>Dejar la mesa</button>
	{/if}
</Barra>

{#snippet laPista(pista: VistaPista)}
	<div class="pista">
		<Bocadillo {quien} texto={pista.texto} pequeno />
	</div>
{/snippet}

<main id="contenido">
	{#if nota}
		<p class="nota">{nota}</p>
	{/if}
	{#if control.lista && (!ronda || rondas.acabaEnApertura(ronda))}
		<AlAbrirla
			abriendo={control.fase === 'abriendo'}
			eventos={golpe?.eventos}
			espera={control.esperaALeerla}
			alSaltar={() => control.saltarLaApertura()}
		/>
	{/if}
	{#if control.fase !== 'abriendo' && foto.reto}
		{@const reto = foto.reto}
		{#key control.vez}
			<Mesa
				bind:this={mesa}
				bind:borrador
				{reto}
				{resuelto}
				{corazonada}
				quieta={control.fase === 'porque'}
				dada={control.respuesta}
				paraPensar={contestando ? foto.turno.lamina : undefined}
				{origen}
				pistas={abiertas}
				resultado={golpe || control.fase === 'porque' || conPistas || chuleta ? lado : undefined}
			>
				{#snippet ayuda()}
					{#each abiertas as pista (pista.nivel)}{@render laPista(pista)}{/each}
				{/snippet}

				{#snippet mecanismo()}
					{#if ronda && rondas.conTiraDeLlaves(ronda)}
						<TiraDeLlaves ruedas={control.visto.ruedas} llaves={foto.llaves} />
					{:else if rondas.enLaMesa(ronda)}
						<!-- Aquí no hay un total de ruedas que enseñar. -->
						<div class="practicadas">
							<p><strong>Ruedas practicadas: {control.encajadas}.</strong></p>
							{#if control.sinOficio}<p>Por hoy, la mesa ya no da más oficio. Puedes seguir practicando.</p>{/if}
						</div>
					{:else}
						<Ruedas ruedas={control.visto.ruedas} />
					{/if}
				{/snippet}

				{#snippet acciones()}
					{#if contestando}
						{#if corazonada}
							<Bocadillo
								quien="Reme"
								gesto="pensativo"
								texto="Primero, tu corazonada: piensa qué hace este código antes de mirar las opciones."
								pequeno
							/>
							<p class="botones">
								<button class="boton boton--principal" onclick={() => (yaHayIdea = true)}>
									Ya tengo una idea
								</button>
							</p>
						{:else}
							{#if conSeguridad}
								<fieldset class="seguridad">
									<legend>Tu seguridad (opcional)</legend>
									<div class="teclas">
										{#each SEGURIDADES as [id, nombre] (id)}
											<label>
												<input type="radio" name="seguridad" value={id} bind:group={seguridad} />
												<span class="bola"></span>{nombre}
											</label>
										{/each}
									</div>
								</fieldset>
							{/if}
							{#if control.ofrecePista && !conPistas}
								<div class="oferta">
									<p>
										{pistaGratis(foto)
											? '¿Te ayudo a escuchar la cerradura? Esta vez no cuesta nada.'
											: '¿Te vendría bien una pista?'}
									</p>
									<button class="boton boton--secundario" onclick={() => (conPistas = true)}>
										Ver las pistas
									</button>
									<button class="boton boton--texto" onclick={() => (control.ofrecePista = false)}>
										Ahora no
									</button>
								</div>
							{/if}
							<p class="falta" role="alert">{aviso}</p>
							<div class="botones" {@attach foto.tuerto && consejo('pista')}>
								<button
									class="boton boton--principal"
									aria-disabled={control.ocupado}
									onclick={() => void probar()}
								>
									{control.ocupado ? 'Lo estoy probando…' : 'Probar combinación'}
								</button>
								<button
									class="boton boton--secundario"
									aria-disabled={control.ocupado}
									aria-keyshortcuts={teclaDe('noLoSe')}
									onclick={noLoSe}
								>
									No lo sé todavía
								</button>
								{#if foto.tuerto}
									<button
										bind:this={botonDePistas}
										class="boton boton--secundario"
										aria-expanded={conPistas}
										aria-keyshortcuts={teclaDe('pista')}
										onclick={() => (conPistas = !conPistas)}
									>
										<Icono nombre="estetoscopio" />{pideA}
									</button>
								{/if}
							</div>
							{#if ensenaElAtajo}
								<p class="tenue atajo">
									Atajo: <Tecla partes={seEscribe ? ['Ctrl', 'Intro'] : ['Intro']} />
								</p>
							{/if}
							{#if foto.silenciador === 'puesto'}
								<p class="tenue">
									Silenciador puesto: si esta combinación falla, no se enciende el piloto. Se gasta al
									probar.
								</p>
							{/if}
						{/if}
					{/if}
					{#if control.error}
						<div class="problema" role="alert">
							<p><strong>No se ha podido comprobar tu combinación.</strong> {control.error}</p>
							<p>
								Tu combinación sigue elegida: vuelve a intentarlo. Si se repite, recarga la página: no
								pierdes nada de lo guardado.
							</p>
						</div>
					{/if}
				{/snippet}
			</Mesa>
		{/key}
	{/if}
</main>

{#snippet lado(verLamina: VerLamina)}
	{#if control.fase === 'porque'}
		<section class="porque" aria-labelledby="titulo-porque">
			<!-- svelte-ignore a11y_autofocus -->
			<h2 id="titulo-porque" tabindex="-1" autofocus>Dígame por qué</h2>
			<Bocadillo quien="Escribano" texto="Conforme. Dígame por qué." pequeno />
			<div class="razones">
				{#each control.razones as razon, i (i)}
					<button
						class="boton boton--secundario"
						disabled={control.ocupado}
						onclick={() => void control.responderPorque(i)}
					>
						<span><Texto texto={razon} /></span>
					</button>
				{/each}
			</div>
			<p class="tenue">Si la razón no es esa, la rueda encaja igual, pero da la mitad.</p>
		</section>
	{:else if golpe && relatado && foto.reto}
		<Resultado
			reto={foto.reto}
			explicacion={golpe.explicacion}
			respuesta={golpe.respuesta}
			relato={relatado}
			eventos={golpe.eventos}
			motor={juego.motor}
			{desplegado}
			{verLamina}
		>
			{#if control.ofreceMarcha}
				<div class="marcha">
					<Bocadillo
						quien="Reme"
						gesto="contento"
						texto="¿Bajamos una marcha? El resto de la caja, sin alarmas y con ruedas más guiadas."
						pequeno
					/>
					<button class="boton boton--secundario" onclick={() => void control.bajarMarcha(true)}>
						Bajar una marcha
					</button>
					<button class="boton boton--secundario" onclick={() => void control.bajarMarcha(false)}>
						Seguir así
					</button>
				</div>
			{/if}
			{#if control.lista && ronda && !rondas.acabaEnApertura(ronda)}
				<button class="boton boton--principal" onclick={() => control.terminar()}>Ver el resumen</button>
			{:else if control.lista}
				<button class="boton boton--principal" onclick={() => control.girar()}>
					<Icono nombre="manivela" />Girar la manivela
				</button>
			{:else}
				<button
					class={['boton', primeroLaLamina ? 'boton--secundario' : 'boton--principal']}
					onclick={() => void control.siguiente()}
				>
					{relatado.vuelve?.includes('ahora') ? 'Volver a intentarlo' : 'Siguiente rueda'}
				</button>
			{/if}
		</Resultado>
	{:else if conPistas}
		<Pistas
			{foto}
			{quien}
			ocupado={control.ocupado}
			alPedir={() => void control.pedirPista()}
			alComprarSilenciador={() => control.comprarSilenciador()}
			alPonerSilenciador={() => control.ponerSilenciador()}
			alCerrar={() => void cerrarPistas()}
			alVerLamina={(id) => void verLamina(id)}
		/>
	{:else if chuleta?.ejemplo}
		<Papel tipo="chuleta" etiqueta="Chuleta: un caso parecido">
			<h2 class="caso">Un caso parecido</h2>
			<CodigoLeible codigo={chuleta.ejemplo.codigo} etiqueta="Código de la chuleta" />
			<p>Y esto es lo que {foto.reto?.ensayo ? 'dice cargo test' : 'imprime'}:</p>
			<SalidaTerminal salida={{ texto: chuleta.ejemplo.salida, panico: false }} />
		</Papel>
	{/if}
{/snippet}

{#if conCuaderno}<Panel alCerrar={() => (conCuaderno = false)} />{/if}

<Pausa
	bind:abierta={enPausa}
	{donde}
	{titulo}
	seguir={ronda ? 'Seguir con las ruedas' : undefined}
	avisoSinProbar={sinProbar}
	alSalir={() => (salirSinPreguntar = true)}
	alDejar={alDejar && dejar}
/>

<Dialogo bind:abierto={preguntaAlSalir} titulo="¿Salir sin probar tu combinación?">
	<p>Tu combinación no se guardará. Las ruedas que ya alineaste se quedan como están.</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={salir}>Salir sin probar</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (preguntaAlSalir = false)}>
			{ronda ? 'Seguir con las ruedas' : 'Seguir en la caja'}
		</button>
	{/snippet}
</Dialogo>

<style>
	main {
		max-width: 96rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.practicadas {
		text-align: center;
	}
	.practicadas p {
		margin: 0;
	}
	.nota {
		margin: 0 0 var(--esp-4);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin: var(--esp-4) 0 0;
	}
	.pista {
		margin-bottom: var(--esp-4);
	}
	.seguridad {
		margin: var(--esp-5) 0 0;
		padding: 0;
		border: 0;
	}
	legend {
		margin-bottom: var(--esp-1);
		padding: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.falta {
		margin: var(--esp-3) 0 0;
		color: var(--error);
		font-weight: 600;
	}
	.falta:empty {
		margin: 0;
	}
	.oferta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-3);
		margin-top: var(--esp-4);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
	}
	.oferta p {
		margin: 0;
	}
	.tenue {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	/* Sin teclado no hay atajo que enseñar. */
	@media (hover: none) and (pointer: coarse) {
		.atajo {
			display: none;
		}
	}
	.problema {
		margin-top: var(--esp-4);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--error-fondo);
	}
	.problema p {
		margin: 0;
	}
	.porque {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.porque h2,
	.caso {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	.razones {
		display: grid;
		gap: var(--esp-2);
		margin-top: var(--esp-4);
	}
	.razones .boton {
		justify-content: flex-start;
		background: var(--esmalte);
		text-align: left;
	}
	.marcha {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		width: 100%;
	}
	.marcha :global(.bocadillo) {
		flex-basis: 100%;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		/* En el móvil, lo que más se usa queda siempre a mano, al alcance del pulgar. */
		.botones {
			position: sticky;
			z-index: 10;
			bottom: 0;
			margin-inline: calc(var(--esp-3) * -1);
			padding: var(--esp-3) var(--esp-3)
				calc(max(var(--esp-3), var(--banda-sonido, 0px)) + env(safe-area-inset-bottom));
			background: var(--esmalte);
			box-shadow: 0 -8px 16px -8px var(--sombra-caida);
		}
		.botones .boton {
			flex: 1 1 40%;
			padding-inline: var(--esp-3);
		}
	}
</style>

<script lang="ts">
	// La máquina del Tuerto (P36, plan 4.10.3): una noche del juego de terminal, con sus reglas de siempre. Cinco cajas,
	// 60 monedas y dos alarmas. Tiene su propio monedero: lo que se gana aquí no pasa a la partida.
	//
	// Las reglas son del núcleo (`maquina.rs`). Aquí están los mandos y la pantalla.
	import { onDestroy, tick, untrack } from 'svelte';
	import Combinacion from '#lib/cerradura/Combinacion.svelte';
	import Respuestas from '#lib/cerradura/Respuestas.svelte';
	import '#lib/coleccion/madera.css';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { Director } from '#lib/director/director.ts';
	import { momentoDe, puesta } from '#lib/director/puesta.ts';
	import { MODO_CLASICO } from '#lib/enlaces.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { avisarInsignias } from '#lib/estado/lecturas.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pilotos from '#lib/interfaz/Pilotos.svelte';
	import type { Golpe, JugadaMaquina } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import * as textos from '#lib/textos.ts';

	/** Las cajas de la noche, en orden: las de `NOCHE`, en `maquina.rs`. */
	const NOCHE = [
		{ nombre: 'Hucha', cifras: 3 },
		{ nombre: 'Hucha', cifras: 3 },
		{ nombre: 'Caja fuerte', cifras: 4 },
		{ nombre: 'Caja fuerte', cifras: 4 },
		{ nombre: 'Cámara del banco', cifras: 5 }
	];
	const ALARMAS = 2;
	const PRECIOS = { estetoscopio: 40, silenciador: 30 };
	const COMO_ACABO: Record<Golpe, { icono: 'exito' | 'error' | 'adelante'; texto: string }> = {
		abierta: { icono: 'exito', texto: 'abierta' },
		huida: { icono: 'adelante', texto: 'la dejaste' },
		alarma: { icono: 'error', texto: 'saltó la alarma' }
	};
	const ORDEN = 'cargo run';

	const maquina = $derived(puesto.trastienda?.maquina);
	const caja = $derived(maquina?.caja ?? undefined);
	const golpes = $derived(maquina?.golpes ?? []);
	const terminada = $derived(maquina?.rango != null);
	const jugando = $derived(!!maquina && !maquina.en_el_mercado && !terminada);
	/** La caja en la que se está o la que toca después, desde 0. */
	const cual = $derived(Math.min(golpes.length, NOCHE.length - 1));
	const alarmas = $derived(golpes.filter((g) => g === 'alarma').length);
	const reveladas = $derived(caja?.reveladas ?? []);
	const trato = $derived(juego.vista?.perfil.trato);

	let cifras = $state<(number | undefined)[]>([]);
	let aviso = $state('');
	let ocupado = $state(false);
	let copiada = $state('');
	let combinacion = $state<Combinacion>();
	let titular = $state<HTMLElement>();

	// Las cifras que ya ha dicho el estetoscopio se ponen solas al llegar a la caja y al oírlas.
	$effect(() => {
		const cuantas = jugando ? (caja?.cifras ?? 0) : 0;
		const oidas = reveladas;
		untrack(() => {
			if (cifras.length !== cuantas) cifras = Array.from({ length: cuantas });
			cifras = cifras.map((c, i) => c ?? oidas[i] ?? undefined);
		});
	});

	const lote = sonido.deUnaCaja();
	const director = new Director({ anunciador: anunciador(), sonido: lote, alPaso: () => {}, alAcabar: () => {} });
	onDestroy(() => {
		director.cerrar();
		lote.soltar();
	});
	if (juego.vista) director.cambiarDeSitio(momentoDe(juego.vista));

	const quedan = $derived(
		caja && `${caja.quedan === 1 ? 'Queda' : 'Quedan'} ${textos.intentos(caja.quedan)}`
	);
	/** Lo último que ha pasado, para el titular de la pantalla entre caja y caja. */
	const ultimo = $derived(golpes.at(-1));
	const titularDeAhora = $derived.by(() => {
		if (terminada) return maquina?.detenido ? 'Te han pillado' : 'Se hace de día';
		if (jugando) return `${NOCHE[cual]?.nombre}: ${NOCHE[cual]?.cifras} cifras distintas`;
		if (ultimo === 'abierta') return 'Caja abierta';
		if (ultimo === 'huida') return 'Has dejado la caja';
		if (ultimo === 'alarma') return 'Ha saltado la alarma';
		return 'Una noche en Herrumbre';
	});
	const dice = $derived.by(() => {
		if (terminada) {
			if (maquina?.detenido) return 'Dos alarmas y te pillan. La policía se ha quedado con la mitad. Mis precios no han cambiado.';
			return maquina?.rango === 4 ? 'De esta noche se va a hablar. Yo diré que te enseñé yo.' : 'No está mal. La máquina no se cansa: otra noche, cuando quieras.';
		}
		if (jugando) {
			if (caja && caja.quedan <= 2) return 'Dejar una caja a tiempo no es una alarma. Yo solo lo digo.';
			return caja?.intentos.length
				? undefined
				: 'Cifras distintas, del 0 al 9. La cerradura contesta a cada intento, como la taquilla de la estación.';
		}
		if (golpes.length === 0) return 'Con esta máquina empezó todo. Se juega con sus monedas y con sus reglas, y lo que ganes se queda dentro.';
		return 'Entre caja y caja se compra. Entre caja y caja, gano yo.';
	});

	async function hacer(jugada: JugadaMaquina): Promise<boolean> {
		const antes = juego.vista;
		if (ocupado || !antes) return false;
		ocupado = true;
		aviso = '';
		try {
			const { eventos, vista: despues } = await juego.jugar({ tipo: 'Maquina', jugada });
			const rechazada = eventos.find((e) => e.tipo === 'CombinacionRechazada');
			if (rechazada) aviso = rechazada.motivo;
			director.encolar(
				puesta({
					// El motivo ya se dice solo al aparecer junto a las ruedas.
					eventos: eventos.filter((e) => e !== rechazada),
					antes,
					despues,
					movimiento: ajustes.resuelto?.movimiento ?? 'completo',
					ajusteApertura: ajustes.valores.apertura,
					sonido: ajustes.sonido,
					insignias: () => juego.motor.estuche()
				})
			);
			avisarInsignias(eventos);
			await tick();
			return !rechazada;
		} catch (e) {
			console.error(e);
			aviso = e instanceof Error ? e.message : String(e);
			return false;
		} finally {
			ocupado = false;
		}
	}

	async function probar() {
		if (!jugando) return;
		const vacia = cifras.findIndex((c) => c === undefined);
		if (vacia !== -1) {
			aviso = `Falta la cifra de la rueda ${vacia + 1}.`;
			combinacion?.enfocar(vacia);
			return;
		}
		await hacer({ tipo: 'Probar', combinacion: cifras.join('') });
		volver();
	}
	/** El foco: a las ruedas si la caja sigue ahí y, si no, a lo que ha pasado. */
	function volver() {
		if (jugando) combinacion?.volver();
		else titular?.focus();
	}
	async function ir(jugada: JugadaMaquina) {
		if (!(await hacer(jugada))) return;
		if (jugando) combinacion?.enfocar(0);
		else titular?.focus();
	}
	async function comprar(que: 'estetoscopio' | 'silenciador') {
		const hecho = await hacer({ tipo: que === 'estetoscopio' ? 'ComprarEstetoscopio' : 'ComprarSilenciador' });
		if (hecho) {
			sonido.tocar('monedas');
			anunciador().decir(`Comprado. Te quedan ${textos.monedas(maquina?.monedas ?? 0)}.`);
		}
	}
	async function escuchar() {
		const antes = reveladas;
		if (!(await hacer({ tipo: 'UsarEstetoscopio' }))) return;
		sonido.tocar('estetoscopio');
		const nueva = reveladas.findIndex((c, i) => c !== null && antes[i] === null);
		if (nueva === -1) return;
		cifras[nueva] = reveladas[nueva] ?? undefined;
		anunciador().decir(`La rueda ${nueva + 1} es un ${reveladas[nueva]}.`);
	}
	async function silenciar() {
		if (await hacer({ tipo: 'UsarSilenciador' })) anunciador().decir(`Silenciador puesto. ${quedan}.`);
	}
	async function copiar() {
		try {
			await navigator.clipboard.writeText(ORDEN);
			copiada = 'Orden copiada.';
		} catch {
			copiada = 'No se ha podido copiar. Puedes seleccionarla y copiarla a mano.';
		}
	}
</script>

<svelte:head><title>La máquina del Tuerto. Revientacajas</title></svelte:head>

<Barra titulo="La máquina del Tuerto" detalle={terminada ? 'Fin de la noche' : `Caja ${cual + 1} de ${NOCHE.length}`}>
	{#if maquina}<Pilotos encendidos={alarmas} de={ALARMAS} />{/if}
	<a class="boton boton--secundario" href="/trastienda"><Icono nombre="atras" />Volver a la trastienda</a>
</Barra>

<main id="contenido">
	{#if !maquina}
		<p role="status">Enchufando la máquina…</p>
	{:else}
		<div class="mueble">
			<div class="pantalla">
				<div class="arriba">
					<h2 bind:this={titular} tabindex="-1">{titularDeAhora}</h2>
					<p class="monedero"><Icono nombre="moneda" tam={20} />Monedas de la máquina: {textos.numero(maquina.monedas)}</p>
				</div>

				<ol class="noche" aria-label="Las cajas de esta noche">
					{#each NOCHE as { nombre }, i (i)}
						{@const golpe = golpes[i]}
						<li class={[golpe, i === cual && jugando && 'ahora']} aria-current={i === cual && jugando ? 'step' : undefined}>
							<Icono nombre={golpe ? COMO_ACABO[golpe].icono : i === cual && jugando ? 'ojo' : 'candado'} tam={20} />
							<span>
								{nombre}<span class="solo-lector">: </span>
								<small>{golpe ? COMO_ACABO[golpe].texto : i === cual && jugando ? 'delante' : 'cerrada'}</small>
							</span>
						</li>
					{/each}
				</ol>

				{#if terminada && maquina.rango}
					<p class="rango">{textos.rangoClasico(maquina.rango, trato)}</p>
					<p>
						Acabas la noche con {textos.monedas(maquina.monedas)}{maquina.detenido
							? ', después de que la policía se quede la mitad'
							: ''}. Se quedan en la máquina.
					</p>
				{:else if !jugando && golpes.length === 0}
					<p>
						Cinco cajas en una noche: dos huchas, dos cajas fuertes y la cámara del banco. Si te quedas sin intentos,
						salta la alarma. Con dos alarmas, te pillan.
					</p>
				{/if}

				{#if ultimo === 'alarma' && !jugando && caja?.combinacion}
					<p>La combinación era <strong class="era">{textos.combinacion(caja.combinacion)}</strong>.</p>
				{/if}

				{#if caja && caja.intentos.length > 0}
					<Respuestas intentos={caja.intentos} conSignos />
				{:else if jugando}
					<p class="tenue">Aquí sale lo que contesta la cerradura a cada intento.</p>
				{/if}
				{#if jugando}<p class="quedan">{quedan}.</p>{/if}
			</div>

			<div class={['mandos', { terminada }]}>
				{#if jugando}
					<Combinacion
						bind:this={combinacion}
						bind:cifras
						enJuego
						alCambiar={() => (aviso = '')}
						alProbar={() => void probar()}
					/>
					{#if reveladas.some((c) => c !== null)}
						<p class="oidas">
							El estetoscopio ha oído:
							{#each reveladas as c, i (i)}{#if c !== null}<span>rueda {i + 1}, un {c}</span>{/if}{/each}
						</p>
					{/if}
				{/if}
				<p class="aviso" role="alert">{aviso}</p>

				{#if jugando}
					<div class="botones">
						<button class="boton boton--principal" aria-disabled={ocupado} onclick={() => void probar()}>
							Probar combinación
						</button>
						{#if maquina.estetoscopios > 0}
							<button class="boton boton--secundario" onclick={() => void escuchar()}>
								<Icono nombre="estetoscopio" />Usar el estetoscopio (tienes {maquina.estetoscopios})
							</button>
						{/if}
						{#if maquina.silenciadores > 0}
							<button class="boton boton--secundario" onclick={() => void silenciar()}>
								<Icono nombre="silenciador" />Poner el silenciador (tienes {maquina.silenciadores}): 3 intentos más
							</button>
						{/if}
						<button class="boton boton--texto" onclick={() => void ir({ tipo: 'Huir' })}>Dejar esta caja</button>
					</div>
				{:else if terminada}
					<div class="botones">
						<button class="boton boton--principal" onclick={() => void ir({ tipo: 'NocheNueva' })}>Otra noche</button>
					</div>
				{:else}
					<h3>Lo que se vende aquí</h3>
					<ul class="genero">
						<li>
							<Icono nombre="estetoscopio" tam={32} />
							<p><strong>Estetoscopio.</strong> Dice una cifra. Tienes {maquina.estetoscopios}.</p>
							<button
								class="boton boton--secundario"
								disabled={maquina.monedas < PRECIOS.estetoscopio}
								onclick={() => void comprar('estetoscopio')}
							>
								Comprar por {PRECIOS.estetoscopio}<span class="solo-lector"> monedas el estetoscopio</span>
							</button>
						</li>
						<li>
							<Icono nombre="silenciador" tam={32} />
							<p><strong>Silenciador.</strong> Da 3 intentos más. Tienes {maquina.silenciadores}.</p>
							<button
								class="boton boton--secundario"
								disabled={maquina.monedas < PRECIOS.silenciador}
								onclick={() => void comprar('silenciador')}
							>
								Comprar por {PRECIOS.silenciador}<span class="solo-lector"> monedas el silenciador</span>
							</button>
						</li>
					</ul>
					<div class="botones">
						<button class="boton boton--principal" onclick={() => void ir({ tipo: 'IrALaCaja' })}>
							Ir a la caja {cual + 1}: {textos.minuscula(NOCHE[cual]?.nombre ?? '')}
						</button>
					</div>
				{/if}
			</div>
		</div>

		<div class="al-lado">
			{#if dice}<Bocadillo quien="Tuerto" texto={dice} />{/if}
			<section aria-labelledby="titulo-terminal">
				<h2 id="titulo-terminal">El clásico en la terminal</h2>
				{#if esEscritorio()}
					<p>El juego del que sale esta máquina se juega con el teclado, en la carpeta del repositorio:</p>
					<p class="orden">
						<code translate="no">{ORDEN}</code>
						<button class="boton boton--secundario" onclick={() => void copiar()}><Icono nombre="copiar" />Copiar orden</button>
					</p>
					<p role="status">{copiada}</p>
				{:else}
					<p>
						El juego del que sale esta máquina se juega con el teclado.
						<a href={MODO_CLASICO} rel="external" target="_blank">Jugar al modo clásico (terminal)</a>. Se abre en otra
						pestaña.
					</p>
				{/if}
			</section>
		</div>
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		max-width: 76rem;
		margin-inline: auto;
		padding: var(--esp-4) var(--esp-5) var(--esp-7);
	}
	h2,
	h3,
	p {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
		line-height: 1.25;
	}
	h3 {
		font-size: 1.125rem;
	}
	/* El mueble de madera, con la pantalla hundida a un lado y los mandos al otro. */
	.mueble {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
		padding: var(--esp-5);
		border-radius: 14px 14px 6px 6px;
		background: linear-gradient(rgb(255 255 255 / 0.08), transparent 3rem), var(--tablas), var(--madera);
		box-shadow:
			inset 0 0 0 2px var(--madera-luz),
			inset 0 0 0 6px var(--madera-sombra),
			var(--relieve-1);
	}
	.pantalla,
	.mandos {
		display: grid;
		align-content: start;
		gap: var(--esp-4);
		min-width: 0;
		container-type: inline-size;
	}
	.pantalla {
		padding: var(--esp-5);
		border-radius: 18px;
		background: radial-gradient(120% 90% at 50% 0, color-mix(in oklab, var(--pizarra), var(--laton) 9%), var(--pizarra));
		box-shadow:
			var(--grabado),
			0 0 0 5px var(--madera-sombra);
	}
	.mandos {
		padding: var(--esp-5) var(--esp-4);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta), var(--relieve-1);
	}
	.terminada {
		align-content: center;
	}
	@media (min-width: 62rem) {
		.mueble {
			grid-template-columns: minmax(0, 1fr) minmax(0, 25rem);
		}
	}
	.arriba {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: var(--esp-1) var(--esp-5);
	}
	.monedero {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-variant-numeric: tabular-nums;
		font-weight: 600;
	}
	/* Las cinco cajas de la noche. */
	.noche {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(8.5rem, 100%), 1fr));
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	@container (min-width: 38rem) {
		.noche {
			grid-template-columns: repeat(5, minmax(0, 1fr));
		}
	}
	.noche li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		padding: var(--esp-2);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		font-size: 1rem;
		line-height: 1.25;
	}
	.noche small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.noche .ahora {
		border-color: var(--laton);
		box-shadow: inset 0 0 0 1px var(--laton);
	}
	.noche .abierta :global(svg) {
		color: var(--exito);
	}
	.noche .alarma :global(svg) {
		color: var(--error);
	}
	.rango {
		color: var(--laton);
		font-family: var(--fuente-titulos);
		font-size: 1.5rem;
		font-weight: 600;
	}
	.era {
		font-family: var(--fuente-codigo);
		font-size: 1.25rem;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.quedan {
		font-weight: 600;
	}
	.oidas {
		text-align: center;
	}
	.oidas span + span::before {
		content: '; ';
	}
	.aviso {
		color: var(--error);
		font-weight: 600;
		text-align: center;
	}
	.aviso:empty {
		display: none;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: var(--esp-3);
	}
	.genero {
		display: grid;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.genero li {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-2) var(--esp-3);
	}
	.genero button {
		grid-column: 2;
		justify-self: start;
	}
	.al-lado {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(24rem, 100%), 1fr));
		align-items: start;
		gap: var(--esp-5);
	}
	.al-lado section {
		display: grid;
		gap: var(--esp-2);
	}
	.orden {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3);
	}
	.orden code {
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-3) var(--esp-3) var(--esp-6);
		}
		.mueble {
			padding: var(--esp-3);
		}
		.pantalla {
			padding: var(--esp-4) var(--esp-3);
		}
		.mandos {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>

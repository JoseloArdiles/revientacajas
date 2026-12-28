<script lang="ts">
	// La mesa de trabajo de un reto (plan 4.6.1 y 4.13.3): la ventanilla de código, la respuesta y la puerta de
	// la caja. Sirve igual dentro de una caja, en una escena o en el banco de pruebas.
	//
	// El sitio de cada cosa depende de cuánto código cabe, no del ancho de la ventana: con el texto más grande,
	// el mismo monitor se comporta como una tableta. Por eso son `@container` y se miden en `rem`.
	//
	// En el documento van siempre en el mismo orden, que es el de lectura y el del tabulador: código, respuesta,
	// mecanismo y resultado.
	//
	// Debajo de todo, y a todo el ancho, la lámina del reto: antes de probar, solo hasta donde dejan la dificultad
	// o los rayos X; después, entera.
	import { tick, untrack, type Snippet } from 'svelte';
	import CodigoLeible, { type Marca } from '#lib/codigo/CodigoLeible.svelte';
	import { esTactil } from '#lib/codigo/tactil.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import ConsejoLector from '#lib/interfaz/ConsejoLector.svelte';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { LaminaParaPensar, Respuesta, VistaPista, VistaReto } from '#lib/nucleo/motor.ts';
	import LaminaDelJuego from '#lib/plan/LaminaDelJuego.svelte';
	import { facilesDe } from '#lib/texto/facil.svelte.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { cuantos } from '#lib/textos.ts';
	import { esTexto, lineasDe, vanPlegados } from './archivos.ts';
	import { lineasDadas, ponContestado } from './contestado.ts';
	import Dial from './Dial.svelte';
	import { alEmpezar, comoSeVe, conHuecos, conZonas, huecosDe, idDeHueco, loProbado, paraCopiar } from './huecos.ts';
	import { textoDe } from './orden.ts';
	import Reto from './Reto.svelte';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import { ponSenales, type Donde } from './senales.ts';
	import { atajoDe, teclaDe } from './teclas.ts';
	import { loQuePasa, type Borrador, type Resuelto, type VerLamina } from './tipos.ts';
	import Ventanuco from './Ventanuco.svelte';

	interface Props {
		reto: VistaReto;
		borrador: Borrador;
		resuelto?: Resuelto;
		/** Las pistas abiertas. Los rayos X marcan líneas en el código. */
		pistas?: VistaPista[];
		/** Aún no se enseña con qué contestar: primero, la corazonada. */
		corazonada?: boolean;
		/** Ya se ha contestado y falta decir por qué: se ve lo que se eligió, pero no se cambia. */
		quieta?: boolean;
		/** Lo que ya estaba contestado: se ha recargado con la rueda quieta. Solo cuenta al empezar. */
		dada?: Respuesta | null;
		/** La lámina que se puede mirar antes de contestar. */
		paraPensar?: LaminaParaPensar | null;
		/** De dónde viene la rueda, si la ronda mezcla de varias paradas: «Del Puerto». */
		origen?: string;
		/** Entre el enunciado y las opciones: lo que ha dicho una pista. */
		ayuda?: Snippet;
		/** Debajo de las opciones: los botones. */
		acciones?: Snippet;
		/** Junto al dial: las ruedas de la caja. */
		mecanismo?: Snippet;
		/** Recibe cómo abrir una lámina: la del reto o la que diga Reme. */
		resultado?: Snippet<[VerLamina]>;
	}

	let {
		reto,
		borrador = $bindable(),
		resuelto,
		pistas = [],
		corazonada = false,
		quieta = false,
		dada,
		paraPensar,
		origen,
		ayuda,
		acciones,
		mecanismo,
		resultado
	}: Props = $props();

	ponContestado(() => ({ dada: quieta, enBlanco: resuelto?.respuesta === null, antes: dada }));

	/** Con más líneas que estas, el código ocupa todo el alto y la respuesta pasa a su lado. */
	const LINEAS_QUE_CABEN = 8;

	let lineas = $state(untrack(() => lineasDadas(dada)));
	/** Lo puesto en los huecos del código, si los tiene. */
	let escritos = $state.raw(untrack(() => alEmpezar(reto.cuerpo)));
	/** Ya corregido, lo que se probó: mientras se compilaba se podía seguir escribiendo. */
	const valores = $derived(loProbado(resuelto?.respuesta) ?? escritos);
	let huecoActivo = $state<string>();
	let respuesta = $state<Reto>();
	let enunciado = $state<HTMLElement>();
	const queSePide = $derived(facilesDe(reto.id)?.enunciado ?? reto.enunciado);
	let zona = $state<HTMLElement>();

	const losHuecos = $derived(huecosDe(reto.cuerpo));
	const conZona = $derived(reto.cuerpo.tipo === 'Arreglar' ? reto.cuerpo : undefined);
	const codigo = $derived.by(() => {
		if (losHuecos) return conHuecos(reto.fichas, losHuecos);
		if (conZona) return conZonas(reto.fichas, conZona.zonas, conZona.modo === 'Escribir');
		return textoDe(reto.fichas);
	});
	/** En el nivel 1, siempre con fichas. En los demás se escribe, salvo que cueste teclear: lo dice Ajustes. */
	const conFichas = $derived.by(() => {
		const { cuerpo } = reto;
		if (cuerpo.tipo !== 'Hueco' && cuerpo.tipo !== 'CompletarMatch') return false;
		if (cuerpo.modo === 'Elegir') return true;
		if (cuerpo.tipo !== 'Hueco' || cuerpo.fichas.length === 0) return false;
		const cuando = ajustes.valores.huecosConFichas;
		return cuando === 'siempre' || (cuando === 'automatico' && esTactil());
	});
	const huecos = $derived({
		anchos: Object.fromEntries(losHuecos?.map((h, i) => [idDeHueco(i), h.ancho]) ?? []),
		conFichas,
		resueltos:
			resuelto &&
			Object.fromEntries(
				resuelto.explicacion.partes.flatMap((p, i) =>
					// De una respuesta que no se conoce no se dice que esté mal.
					p.estado === 'Desconocida' ? [] : [[idDeHueco(i), p.estado.startsWith('Bien')]]
				)
			),
		nombre: conZona ? 'Zona' : reto.cuerpo.tipo === 'CompletarMatch' ? 'Brazo' : undefined,
		alEntrar: (id: string) => (huecoActivo = id)
	});
	/** Todo lo que hay en la ventanilla de código, con los demás archivos del programa si tiene varios. */
	const renglones = $derived([codigo, ...reto.archivos.map((a) => a.codigo)].join('\n').split('\n'));
	const plegados = $derived(vanPlegados(reto.archivos));
	const alto = $derived(!!codigo && (plegados ? lineasDe(codigo) : renglones.length) > LINEAS_QUE_CABEN);
	/** Lo que mide su línea más larga, para darle ese sitio. */
	const columnas = $derived.by(() => {
		const anchos = conZona
			? Object.fromEntries(conZona.zonas.map((z, i) => [idDeHueco(i), z.texto.length + 1]))
			: huecos.anchos;
		return Math.max(...comoSeVe(renglones.join('\n'), anchos).split('\n').map((linea) => linea.length));
	});

	const seleccion = $derived(
		borrador.pideLineas && !resuelto
			? {
					varias: borrador.pideLineas === 'varias',
					elegidas: lineas,
					quieta,
					alElegir: (nuevas: number[]) => (lineas = nuevas)
				}
			: undefined
	);

	const marcas = $derived.by((): Marca[] => {
		if (!resuelto) {
			const decisivas = new Set(pistas.flatMap((p) => p.lineas));
			return [...decisivas].map((linea) => ({
				linea,
				clase: 'pista',
				texto: 'línea que decide'
			}));
		}
		return lasDelResultado(resuelto);
	});

	/** Una marca por línea: primero dónde está el problema, después lo que se señaló. */
	function lasDelResultado({ explicacion, respuesta: dada }: Resuelto): Marca[] {
		const { soluciones } = explicacion;
		const tocadas = lineasDadas(dada);
		const dictamen = loQuePasa(reto.cuerpo, explicacion);
		const todas: Marca[] = [];
		if (dictamen?.tipo === 'NoCompila') {
			for (const { linea } of dictamen.errores) {
				todas.push({ linea, clase: 'error', texto: 'aquí marca el error el Escribano' });
			}
		}
		if (dictamen?.tipo === 'Panico') {
			todas.push({ linea: dictamen.linea, clase: 'panico', texto: 'aquí se detuvo el programa' });
		}
		if (reto.cuerpo.tipo === 'Senalar' || reto.cuerpo.tipo === 'EncontrarBug') {
			const buenas = soluciones.flatMap(({ respuesta: r }) =>
				r.tipo === 'Lineas' ? r.lineas : r.tipo === 'Bug' ? [r.linea] : []
			);
			// Un fallo puede arreglarse en varias líneas. La que falla es una: la que acertó quien juega o, si no, la de «La
			// respuesta». Las demás salen en «Otros arreglos que valen», y aquí, solo si se señalaron.
			const bug = reto.cuerpo.tipo === 'EncontrarBug';
			const acertada = abre(explicacion) ? tocadas[0] : undefined;
			const suyas = bug ? [acertada ?? buenas[0]].filter((l) => l !== undefined) : buenas;
			for (const linea of suyas) {
				todas.unshift({ linea, clase: 'buena', texto: bug ? 'la línea que falla' : 'la respuesta' });
			}
			for (const linea of tocadas.filter((l) => buenas.includes(l) && !suyas.includes(l))) {
				todas.unshift({ linea, clase: 'buena', texto: 'tu respuesta: aquí también se puede arreglar' });
			}
			for (const linea of tocadas.filter((l) => !buenas.includes(l))) {
				todas.unshift({ linea, clase: 'mala', texto: 'tu respuesta, que no era' });
			}
		} else if (tocadas[0] !== undefined && !todas.some((m) => m.linea === tocadas[0])) {
			todas.push({ linea: tocadas[0], clase: 'mala', texto: 'la línea que elegiste' });
		}
		return todas.filter((m, i) => todas.findIndex((otra) => otra.linea === m.linea) === i);
	}

	function abre({ veredicto }: Resuelto['explicacion']): boolean {
		return veredicto.startsWith('Abierta');
	}

	const resultadoDelDial = $derived.by(() => {
		if (!resuelto?.respuesta) return undefined;
		return abre(resuelto.explicacion) ? 'bien' : 'mal';
	});

	// --- El mensaje de `rustc` y el código ------------------------------------------------------------

	const principal = $derived(reto.ensayo?.ruta ?? 'src/main.rs');
	/** La línea de la que habla la nota que se está mirando. */
	let senalada = $state.raw<Donde>();
	let ventanilla = $state<CodigoLeible>();
	const lasDemas = $state<Record<string, CodigoLeible>>({});
	const senaladaEn = (archivo: string) => (senalada?.archivo === archivo ? senalada.linea : undefined);

	ponSenales({
		senalar: (donde) => (senalada = donde),
		seVe: (archivo) =>
			(!!codigo && archivo === principal) || reto.archivos.some((a) => a.ruta === archivo && !esTexto(a)),
		irA({ archivo, linea }) {
			senalada = { archivo, linea };
			if (archivo === principal) return ventanilla?.irA(linea);
			// Con varios archivos, los demás pueden estar plegados.
			const plegado = zona?.querySelector<HTMLDetailsElement>(`details[data-archivo="${CSS.escape(archivo)}"]`);
			if (plegado) plegado.open = true;
			lasDemas[archivo]?.irA(linea);
		}
	});

	/** «Saltar al código». */
	export function enfocarCodigo() {
		ventanilla?.enfocar();
	}

	// --- La lámina ------------------------------------------------------------------------------------

	interface Puesta {
		id: string;
		hasta?: number;
		empezar?: number;
	}
	/** La que se enseña mientras se piensa. Los rayos X la abren parada justo antes de lo que decide. */
	const deAntes = $derived.by((): Puesta | undefined => {
		if (resuelto || corazonada) return undefined;
		const rayos = pistas.find((p) => p.guion);
		if (rayos?.guion && rayos.paso_guion) {
			return { id: rayos.guion, hasta: rayos.paso_guion, empezar: rayos.paso_guion };
		}
		return paraPensar ? { id: paraPensar.guion, hasta: paraPensar.hasta } : undefined;
	});
	/** La abierta a mano. `null`: se ha cerrado. */
	let aMano = $state.raw<Puesta | null>();
	const lamina = $derived(aMano === undefined ? deAntes : aMano);
	let zonaDeLamina = $state<HTMLElement>();
	let volverA: HTMLElement | null = null;

	// Al responder, o si una pista trae otra, se empieza de nuevo.
	const cual = $derived(`${!!resuelto} ${deAntes?.id} ${deAntes?.empezar}`);
	$effect.pre(() => {
		void cual;
		aMano = undefined;
	});

	async function verLamina(id: string, enfocar = true) {
		// En Safari, pulsar un botón con el ratón no le da el foco: se queda en la página.
		const foco = document.activeElement;
		volverA = foco instanceof HTMLElement && foco !== document.body ? foco : null;
		// Antes de contestar no se abre entera: solo la que toque.
		if (!resuelto) aMano = undefined;
		else if (lamina?.id !== id) aMano = { id };
		await tick();
		if (enfocar) irALaLamina();
	}
	function irALaLamina() {
		zonaDeLamina?.focus({ preventScroll: true });
		zonaDeLamina?.scrollIntoView({ block: 'start' });
	}
	async function abrirOCerrar() {
		if (lamina) {
			aMano = null;
			await tick();
			// Al cerrarla se vuelve a donde se estaba o, si no se sabe, al botón que la abre.
			const boton = zona?.querySelector<HTMLElement>('[data-ver-lamina]');
			(volverA?.isConnected ? volverA : boton)?.focus();
			volverA = null;
		} else if (deAntes) {
			aMano = undefined;
			await tick();
			irALaLamina();
		} else if (resuelto?.explicacion.guion) {
			await verLamina(resuelto.explicacion.guion);
		}
	}

	/** Con el teclado, al pasar de rueda se sigue por el enunciado. */
	export function enfocarEnunciado() {
		enunciado?.focus();
	}

	/** Falta algo por contestar: se va adonde hace falta. */
	export async function enfocarLoQueFalta() {
		await tick();
		const campos = [
			...(zona?.querySelectorAll<HTMLInputElement | HTMLSelectElement>(
				'.codigo .hueco, .respuesta td :is(input, select)'
			) ?? [])
		];
		const vacio = campos.find(({ value }) => !value.trim()) ?? campos[0];
		const donde =
			borrador.pideLineas && lineas.length === 0 ? '.codigo [type="radio"], .codigo [type="checkbox"]' : '';
		const campo =
			vacio ||
			(donde && zona?.querySelector<HTMLElement>(donde)) ||
			zona?.querySelector<HTMLElement>('.respuesta :is(input, textarea, [contenteditable="true"], .mesa button)');
		campo?.focus();
	}
</script>

<svelte:window
	onkeydown={(e) => {
		if (e.repeat || atajoDe(e) !== 'lamina') return;
		if (!lamina && !deAntes && !resuelto?.explicacion.guion) return;
		e.preventDefault();
		void abrirOCerrar();
	}}
/>

{#snippet elArchivo(ruta: string, suyo: string)}
	<CodigoLeible
		bind:this={lasDemas[ruta]}
		codigo={suyo}
		marcas={[]}
		etiqueta={`Archivo ${ruta}`}
		senalada={senaladaEn(ruta)}
		copia={() => suyo}
	/>
{/snippet}

{#snippet losDemas()}
	{#each reto.archivos as archivo (archivo.ruta)}
		{@const { ruta, codigo: suyo } = archivo}
		{#if esTexto(archivo)}
			<p class="ruta"><Icono nombre="archivo" />{ruta}</p>
			<SalidaTerminal salida={{ texto: suyo }} />
		{:else if plegados}
			<details data-archivo={ruta}>
				<summary class="ruta">
					<Icono nombre="archivo" />{ruta}
					<span class="lineas">{cuantos(lineasDe(suyo), 'línea', 'líneas')}</span>
				</summary>
				{@render elArchivo(ruta, suyo.trimEnd())}
			</details>
		{:else}
			<p class="ruta"><Icono nombre="archivo" />{ruta}</p>
			{@render elArchivo(ruta, suyo.trimEnd())}
		{/if}
	{/each}
	{#if reto.ensayo?.dice}
		<p class="ruta">Lo que dice cargo test</p>
		<SalidaTerminal salida={{ texto: reto.ensayo.dice }} />
	{/if}
{/snippet}

<div class="marco">
	<div
		bind:this={zona}
		class={['mesa-de-trabajo', { alto, 'sin-codigo': !codigo, 'con-resultado': !!resultado }]}
		style:--columnas={columnas || undefined}
	>
		{#if codigo}
			<div class={['codigo', { sola: reto.archivos.length === 0 }]}>
				{#if reto.archivos.length > 0 || reto.ensayo}
					<p class="ruta"><Icono nombre="archivo" />{principal}</p>
				{/if}
				<CodigoLeible
					bind:this={ventanilla}
					{codigo}
					{marcas}
					{seleccion}
					{huecos}
					bind:valores={() => valores, (nuevos) => (escritos = nuevos)}
					senalada={senaladaEn(principal)}
					copia={() => paraCopiar(codigo, valores)}
				/>
				{@render losDemas()}
				<ConsejoLector sobre="codigo" />
			</div>
		{/if}

		<section class="respuesta" aria-labelledby="titulo-reto">
			<h2 id="titulo-reto" bind:this={enunciado} tabindex="-1">{reto.titulo}</h2>
			{#if origen}<p class="origen">{origen}</p>{/if}
			<div class="enunciado"><Texto texto={queSePide} largo /></div>
			<EnVozAlta texto={queSePide} que="el enunciado" />
			{@render ayuda?.()}
			{#if !corazonada}
				<Reto
					bind:this={respuesta}
					cuerpo={reto.cuerpo}
					{resuelto}
					{lineas}
					fichas={reto.fichas}
					huecos={{
						valores,
						activo: huecoActivo,
						conFichas,
						poner: (id, texto) => (escritos = { ...escritos, [id]: texto })
					}}
					alCambiar={(nuevo) => (borrador = nuevo)}
				/>
			{/if}
			{#if ajustes.valores.lecturaFacil && !resuelto && !corazonada && borrador.falta}
				<p class="instruccion">{borrador.falta}. Después pulsa «Probar combinación».</p>
			{/if}
			{@render acciones?.()}
			<!-- Al ordenar líneas, el programa se monta en la respuesta: lo que ya está hecho va debajo. -->
			{#if !codigo && reto.archivos.length > 0}
				<div class="ya-hecho">
					<p>{reto.archivos.every(esTexto) ? 'Lo que lee el programa:' : 'El resto del programa, ya hecho:'}</p>
					{@render losDemas()}
				</div>
			{/if}
		</section>

		<div class="lado">
			{#if borrador.dial || mecanismo}
				<div class="mecanismo">
					<!-- Lo que solo cabe en la puerta grande: el ventanuco y, si no hay opciones, el dial quieto. -->
					<div class="solo-grande"><Ventanuco /></div>
					{#if borrador.dial}
						<div class="dial">
							<Dial
								dial={borrador.dial}
								resultado={resultadoDelDial}
								alElegir={resuelto || corazonada || quieta ? undefined : (cual) => respuesta?.elegir(cual)}
							/>
						</div>
					{:else}
						<div class="dial solo-grande"><Dial dial={{ posiciones: 0 }} /></div>
					{/if}
					{#if mecanismo}<div class="ruedas">{@render mecanismo()}</div>{/if}
				</div>
			{/if}
			{#if resultado}<div class="resultado">{@render resultado(verLamina)}</div>{/if}
		</div>
	</div>
	{#if lamina || deAntes}
		<section class="la-lamina" bind:this={zonaDeLamina} tabindex="-1" aria-label="Lámina del reto">
			{#if lamina}
				{#key `${lamina.id} ${lamina.hasta}`}
					<LaminaDelJuego
						id={lamina.id}
						hasta={lamina.hasta}
						empezar={lamina.empezar}
						desde={resuelto ? 'resultado' : lamina.empezar ? 'rayos_x' : 'reto'}
					/>
				{/key}
			{/if}
			<button
				class="boton boton--secundario"
				aria-expanded={!!lamina}
				aria-keyshortcuts={teclaDe('lamina')}
				onclick={() => void abrirOCerrar()}
			>
				{lamina ? 'Cerrar la lámina' : 'Ver la lámina'}
			</button>
		</section>
	{/if}
</div>

<style>
	.marco {
		container-type: inline-size;
	}
	/* Móvil: una columna, todo seguido. */
	.mesa-de-trabajo {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		align-items: start;
	}
	.lado {
		display: contents;
	}
	/* Con varios archivos, cada uno lleva encima su nombre. */
	.ruta {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		margin: 0 0 var(--esp-2);
		font-family: var(--fuente-codigo);
		font-size: 0.9375rem;
		&:not(:first-child) {
			margin-top: var(--esp-4);
		}
	}
	details {
		margin-top: var(--esp-2);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		background: var(--esmalte-alto);
		&[open] {
			padding-bottom: var(--esp-2);
		}
	}
	summary.ruta {
		min-height: var(--zona-pulsable);
		margin: 0;
		padding-inline: var(--esp-3);
		cursor: pointer;
		&::-webkit-details-marker {
			display: none;
		}
		&::after {
			content: '▸';
			color: var(--laton);
		}
		details[open] > &::after {
			content: '▾';
		}
	}
	.ya-hecho {
		margin-top: var(--esp-5);
	}
	.lineas {
		margin-left: auto;
		color: var(--texto-tenue);
		font-family: var(--fuente-texto);
	}
	.la-lamina {
		display: grid;
		gap: var(--esp-4);
		max-width: 87rem;
		margin: var(--esp-6) auto 0;
		padding-top: var(--esp-5);
		border-top: 1px solid color-mix(in srgb, var(--borde) 45%, transparent);
		scroll-margin-top: var(--esp-7);
		outline: none;
	}
	.la-lamina > button {
		justify-self: start;
	}
	h2 {
		margin: 0;
		font-size: 1.25rem;
	}
	.origen {
		margin: 0;
		color: var(--laton);
		font-size: 1rem;
		font-weight: 600;
	}
	.instruccion {
		margin: var(--esp-3) 0;
		font-weight: 600;
	}
	.enunciado {
		margin: var(--esp-2) 0 var(--esp-4);
	}
	/* La puerta de la caja: una chapa con su marco y un remache en cada esquina. */
	.mecanismo {
		--remache: radial-gradient(circle, var(--metal-luz) 0 1px, var(--metal) 2px 3px, var(--metal-sombra) 4px, transparent 5px);
		display: flex;
		align-items: center;
		gap: var(--esp-5);
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background:
			var(--remache) 6px 6px / 12px 12px no-repeat,
			var(--remache) calc(100% - 6px) 6px / 12px 12px no-repeat,
			var(--remache) 6px calc(100% - 6px) / 12px 12px no-repeat,
			var(--remache) calc(100% - 6px) calc(100% - 6px) / 12px 12px no-repeat,
			var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 1px var(--borde);
	}
	.solo-grande {
		display: none;
	}
	@media (max-width: 599px) {
		.mecanismo {
			gap: var(--esp-3);
			padding: var(--esp-4);
		}
	}
	.dial {
		flex: 0 1 11rem;
		min-width: 7rem;
	}
	.ruedas {
		flex: 1;
		min-width: 0;
	}

	/* Tableta: el código arriba, a todo el ancho, y el dial al lado de la respuesta. */
	@container (min-width: 44rem) {
		.mesa-de-trabajo {
			grid-template-columns: minmax(0, 1fr) 17rem;
		}
		.codigo,
		.resultado,
		.sin-codigo .respuesta,
		.sin-codigo .mecanismo {
			grid-column: 1 / -1;
		}
		.mecanismo {
			flex-direction: column;
			align-items: stretch;
		}
		.sin-codigo .mecanismo {
			flex-direction: row;
		}
		.dial {
			flex: none;
		}
	}

	/* Escritorio: el código con sus 60 columnas y, a la derecha, la puerta de la caja. */
	@container (min-width: 69rem) {
		.mesa-de-trabajo {
			/*
			 * El código, con sitio para su línea más larga: 0,6 em por letra a 1,125 rem y, además, los números, el margen
			 * y el relleno. Lo que sobra se reparte.
			 */
			grid-template-columns:
				minmax(
					min(46rem, calc((var(--columnas, 0) + 4.5) * 0.675rem * var(--escala-codigo, 1) + 2.75rem)),
					46rem
				)
				minmax(22.5rem, 40rem);
			justify-content: center;
		}
		.codigo {
			grid-column: 1;
		}
		.mesa-de-trabajo:not(.alto, .sin-codigo) {
			grid-template-rows: auto 1fr;
			.lado {
				display: grid;
				grid-template-columns: minmax(0, 1fr);
				grid-column: 2;
				grid-row: 1 / span 2;
				gap: var(--esp-5);
			}
			.dial {
				width: min(100%, 20rem);
				margin-inline: auto;
			}
			&:not(.con-resultado) {
				.solo-grande {
					display: block;
				}
				.ruedas {
					--al-lado: center;
				}
			}
		}
		/* Con mucho código, la respuesta va a su lado y el dial se queda en pequeño encima. */
		.alto {
			grid-template-rows: auto auto 1fr;
			.codigo {
				grid-row: 1 / span 3;
				/* Lo que cabe en la pantalla, y nunca menos de 18 líneas: lo demás se desplaza por dentro. */
				--tope-codigo: max(33rem * var(--escala-codigo, 1), 100dvh - 10rem);
			}
			/* Al leer un resultado largo, el código del que habla sigue a la vista. */
			.codigo.sola {
				position: sticky;
				top: var(--esp-4);
			}
			.mecanismo {
				grid-row: 1;
			}
			:is(.mecanismo, .respuesta, .resultado) {
				grid-column: 2;
			}
		}
		/* Con el resultado a la vista, lo que importa es leerlo: el mecanismo se encoge. */
		.mesa-de-trabajo:is(.alto, .con-resultado) .mecanismo {
			flex-direction: row;
			align-items: center;
		}
		.mesa-de-trabajo:is(.alto, .con-resultado) .dial {
			width: 9rem;
			margin: 0;
		}
		/* Ordenar líneas no tiene código aparte: usa todo el ancho hasta que hay algo que explicar. */
		.sin-codigo.con-resultado {
			.respuesta {
				grid-column: 1;
			}
			.lado {
				display: grid;
				grid-template-columns: minmax(0, 1fr);
				grid-column: 2;
				gap: var(--esp-5);
			}
		}
	}
</style>

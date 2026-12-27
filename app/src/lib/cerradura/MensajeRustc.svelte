<script lang="ts">
	// El mensaje de `rustc`, tal como sale en la terminal, con sus notas a lápiz: debajo de cada parte, lo que
	// quiere decir en español. Va en inglés (`lang="en"`), para que el lector de pantalla lo pronuncie bien.
	//
	// Una nota y lo que traduce se iluminan juntos, con el puntero o con el foco, y con ellos la línea del programa de
	// la que hablan. Pulsar la nota, o la flecha `-->`, lleva a esa línea. Las notas son una sola parada del tabulador:
	// de una a otra se va con las flechas.
	//
	// Con «Al lado de la traducción», las notas van en otra columna, cada una enfrente de lo suyo: el mensaje queda seguido,
	// como en la terminal. Si en la ficha no caben las dos, un botón lo abre en grande; en un móvil no caben de ninguna
	// manera, y las notas siguen debajo. Con «Notas en español: No» sale solo el mensaje.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { ErrorRustc } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import EnGrande from './MensajeRustc.svelte';
	import { leerMensaje } from './notas.ts';
	import { lasSenales, type Donde } from './senales.ts';

	interface Props {
		error: ErrorRustc;
		notas?: boolean;
		/** Si hay varios juntos, qué número hace: dos pueden señalar la misma línea. */
		cual?: number;
		/** El que se abre en grande, encima de todo: desde ahí no se puede ir al código. */
		enGrande?: boolean;
	}

	let { error, notas: conNotas = true, cual, enGrande = false }: Props = $props();
	const etiqueta = $derived(`Mensaje de rustc${cual ? ` ${cual}` : ''}, línea ${error.linea}`);

	const mensaje = $derived(leerMensaje(error));
	const lineas = $derived(mensaje.lineas);
	const notas = $derived(conNotas && ajustes.valores.notasRustc ? mensaje.notas : []);

	/** Desde qué ancho caben las dos columnas: con menos, el mensaje se quedaría en nada. */
	const minimo = $derived(620 * (ajustes.resuelto?.escala ?? 1));
	let ancho = $state(0);
	let ventana = $state(0);
	let ampliado = $state(false);
	const sePide = $derived(ajustes.valores.mensajeRustc === 'al-lado' && notas.length > 0);
	const alLado = $derived(sePide && ancho >= minimo);
	const cabeEnGrande = $derived(sePide && !alLado && !enGrande && ancho > 0 && ventana >= minimo + 100);
	/** Cada trozo empieza en una línea con notas: son lo que se pone enfrente. */
	const trozos = $derived.by(() => {
		const hechos: number[][] = [];
		for (const [i, linea] of lineas.entries()) {
			const actual = hechos.at(-1);
			if (actual && linea.notas.length === 0) actual.push(i);
			else hechos.push([i]);
		}
		return hechos;
	});

	// svelte-ignore state_referenced_locally
	const senales = enGrande ? undefined : lasSenales();
	const seVe = (donde?: Donde): donde is Donde => !!donde && !!senales?.seVe(donde.archivo);

	/** La nota que se señala ahora, y la que tiene la parada del tabulador. */
	let encendida = $state<number>();
	let parada = $state(0);
	let caja = $state<HTMLElement>();

	const iluminadas = $derived(encendida === undefined ? [] : (notas[encendida]?.lineas ?? []));

	function encender(nota?: number) {
		encendida = nota;
		const donde = nota === undefined ? undefined : notas[nota]?.donde;
		senales?.senalar(seVe(donde) ? donde : undefined);
	}
	const deLaLinea = (i: number) => notas.findIndex((n) => n.lineas.includes(i));

	function mover(e: KeyboardEvent, desde: number) {
		const a = {
			ArrowDown: Math.min(desde + 1, notas.length - 1),
			ArrowUp: Math.max(desde - 1, 0),
			Home: 0,
			End: notas.length - 1
		}[e.key];
		if (a === undefined) return;
		e.preventDefault();
		caja?.querySelector<HTMLElement>(`[data-nota="${a}"]`)?.focus();
	}

	// Al plegar la ficha con una nota encendida, la línea no se queda iluminada.
	$effect(() => () => senales?.senalar());
</script>

{#snippet laNota(nota: number)}
	<span class="cual">{nota + 1}</span>
	<span><Texto texto={notas[nota]?.texto ?? ''} /></span>
{/snippet}

{#snippet laLinea(i: number)}
	{@const linea = lineas[i]!}
	{@const suya = deLaLinea(i)}
	{#if seVe(linea.flecha)}
		{@const donde = linea.flecha}
		<button
			type="button"
			class={['linea', 'flecha', { encendida: iluminadas.includes(i) }]}
			translate="no"
			onpointerenter={() => senales?.senalar(donde)}
			onpointerleave={() => senales?.senalar()}
			onfocus={() => senales?.senalar(donde)}
			onblur={() => senales?.senalar()}
			onclick={() => senales?.irA(donde)}
			><span lang="en">{linea.texto}</span><span class="solo-lector"> (ir a esa línea del código)</span></button
		>
	{:else}
		<!-- Lo mismo se alcanza con el teclado desde su nota. -->
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<span
			class={['linea', linea.clase, { encendida: iluminadas.includes(i) }]}
			lang="en"
			translate="no"
			onpointerenter={suya < 0 ? undefined : () => encender(suya)}
			onpointerleave={suya < 0 ? undefined : () => encender()}>{linea.texto || ' '}</span
		>
	{/if}
{/snippet}

{#snippet susNotas(i: number)}
	{#each notas.length > 0 ? lineas[i]!.notas : [] as nota (nota)}
		{@const donde = notas[nota]?.donde}
		{#if seVe(donde)}
			<button
				type="button"
				class={['nota', { encendida: encendida === nota }]}
				data-nota={nota}
				tabindex={nota === parada ? 0 : -1}
				onpointerenter={() => encender(nota)}
				onpointerleave={() => encender()}
				onfocus={() => ((parada = nota), encender(nota))}
				onblur={() => encender()}
				onkeydown={(e) => mover(e, nota)}
				onclick={() => senales?.irA(donde)}
			>
				{@render laNota(nota)}<span class="solo-lector"> (ir a la línea {donde.linea} del código)</span>
			</button>
		{:else}
			<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
			<span
				class={['nota', { encendida: encendida === nota }]}
				role="note"
				data-nota={nota}
				tabindex={nota === parada ? 0 : -1}
				onpointerenter={() => encender(nota)}
				onpointerleave={() => encender()}
				onfocus={() => ((parada = nota), encender(nota))}
				onblur={() => encender()}
				onkeydown={(e) => mover(e, nota)}
			>
				{@render laNota(nota)}
			</span>
		{/if}
	{/each}
{/snippet}

<svelte:window bind:innerWidth={ventana} />

<div bind:this={caja} bind:clientWidth={ancho}>
	<!-- Las líneas largas se desplazan de lado, así que tiene que poder recibir el foco. -->
	{#if alLado}
		<div class="mensaje columnas" data-mensaje-rustc>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<div class="original" role="region" aria-label={etiqueta} tabindex="0" style:grid-row="1 / span {trozos.length}">
				{#each trozos as trozo (trozo[0])}
					<div class="trozo">{#each trozo as i (i)}{@render laLinea(i)}{/each}</div>
				{/each}
			</div>
			{#each trozos as [primera], fila (primera)}
				<div class="trozo" style:grid-row={fila + 1}>{@render susNotas(primera!)}</div>
			{/each}
		</div>
	{:else}
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="mensaje" role="region" aria-label={etiqueta} tabindex="0" data-mensaje-rustc>
			{#each lineas as _, i (i)}
				{@render laLinea(i)}
				{@render susNotas(i)}
			{/each}
		</div>
	{/if}
	{#if cabeEnGrande}
		<button type="button" class="boton boton--texto" onclick={() => (ampliado = true)}>
			<Icono nombre="lupa" />Ver al lado de la traducción
		</button>
		<Dialogo bind:abierto={ampliado} titulo="El mensaje original, con su traducción al lado" ancho="largo">
			<EnGrande {error} {cual} enGrande />
			{#snippet botones()}
				<!-- svelte-ignore a11y_autofocus -->
				<button autofocus class="boton boton--principal" onclick={() => (ampliado = false)}>Cerrar</button>
			{/snippet}
		</Dialogo>
	{/if}
</div>

<style>
	.mensaje {
		/* Todas las líneas, tan anchas como la más larga: lo iluminado llega hasta el final. Las notas, no: se parten. */
		display: grid;
		container-type: inline-size;
		padding: var(--esp-3) var(--esp-4);
		overflow-x: auto;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
		font-variant-ligatures: none;
		line-height: 1.45;
		hyphens: none;
	}
	/* El mensaje se desplaza solo, sin sus notas. Un trozo de cada lado comparte fila. */
	.columnas {
		grid-template-columns: minmax(0, 3fr) minmax(12rem, 2fr);
		column-gap: var(--esp-4);
		overflow-x: visible;
	}
	.original {
		display: grid;
		grid-column: 1;
		grid-template-rows: subgrid;
		overflow-x: auto;
	}
	.trozo {
		display: grid;
		align-content: start;
	}
	.columnas > .trozo {
		grid-column: 2;
	}
	.trozo + .trozo {
		padding-top: var(--esp-1);
	}
	.linea {
		white-space: pre;
		transition: background-color 120ms linear;
	}
	:where(.mensaje) button {
		border: none;
		background: none;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}
	.flecha {
		padding: 0;
		text-decoration: underline;
		text-decoration-color: var(--laton);
		text-underline-offset: 4px;
	}
	:is(.linea, .nota).encendida,
	.flecha:hover {
		background: var(--linea-actual);
	}
	:where(.mensaje) button:focus-visible,
	.nota:focus-visible {
		outline: var(--foco-anillo);
		outline-offset: 2px;
	}
	@media (prefers-reduced-motion: reduce) {
		.linea {
			transition: none;
		}
	}
	:global([data-movimiento='reducido']) .linea,
	:global([data-movimiento='ninguno']) .linea {
		transition: none;
	}
	.grave {
		color: var(--error);
		font-weight: 700;
	}
	.leve {
		color: var(--aviso);
		font-weight: 700;
	}
	.ayuda {
		font-weight: 700;
	}
	.marca {
		color: var(--error);
	}
	.nota {
		display: flex;
		gap: var(--esp-2);
		justify-self: start;
		max-width: min(100cqi, 60ch);
		margin: 2px 0 var(--esp-2);
		padding: 2px var(--esp-2);
		border-left: 2px solid var(--laton);
		border-radius: 0 var(--radio-campo) var(--radio-campo) 0;
		color: var(--laton);
		font-variation-settings: 'CASL' 1;
		overflow-wrap: anywhere;
	}
	.boton {
		margin-top: var(--esp-2);
	}
	.columnas .nota {
		max-width: 100%;
	}
	.cual {
		display: grid;
		flex: none;
		place-items: center;
		width: 1.5rem;
		height: 1.5rem;
		border-radius: 50%;
		background: var(--laton);
		color: var(--sobre-laton);
		font-family: var(--fuente-texto);
		font-weight: 700;
	}
</style>

<script lang="ts">
	// M2, el reparto de llaves, y M4, el turno de guardia: una línea de tiempo con una fila por pase, debajo de su
	// dueño. En el reparto, el pase se desliza entero; en la guardia nace a una hora fija y se estira o se encoge.
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { PiezaDeJuego, TableroMinijuego } from '#lib/nucleo/laminas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { elMasCercano } from './jugada.ts';
	import type { Mesa } from './mesa.svelte.ts';

	interface Props {
		mesa: Mesa;
		tablero: Extract<TableroMinijuego, { tipo: 'reparto' | 'guardia' }>;
	}
	let { mesa, tablero }: Props = $props();

	const esGuardia = $derived(tablero.tipo === 'guardia');
	const cuantas = $derived(tablero.tipo === 'guardia' ? tablero.horas : tablero.huecos);
	const columnas = $derived(Array.from({ length: cuantas }, (_, i) => i + 1));
	const unidad = $derived(esGuardia ? 'hora' : 'hueco');
	const duenos = $derived(
		tablero.tipo === 'guardia'
			? tablero.duenos
			: tablero.duenos.map((nombre) => ({ nombre, desde: 1, hasta: tablero.huecos }))
	);
	const cubrir = $derived(tablero.tipo === 'guardia' ? tablero.cubrir : undefined);

	const suyas = (dueno: string) =>
		mesa.vista.piezas.flatMap((pieza, cual) => (pieza.sobre === dueno ? [{ pieza, cual }] : []));

	/** De qué columna a qué columna va su barra. */
	function tramo(pieza: PiezaDeJuego): { desde: number; hasta: number } | undefined {
		if (pieza.puesta === null) return undefined;
		// En la guardia, lo que se elige es dónde acaba: empieza en su primer sitio.
		return esGuardia
			? { desde: pieza.sitios[0] ?? pieza.puesta, hasta: pieza.puesta }
			: { desde: pieza.puesta, hasta: pieza.puesta + pieza.largo - 1 };
	}

	/** Al arrastrar, a cuántas columnas del principio del pase se le ha cogido. */
	let agarre = 0;
	let arrastrando = $state<number>();

	function columnaDe(e: PointerEvent & { currentTarget: HTMLElement }): number {
		const { left, width } = e.currentTarget.getBoundingClientRect();
		return Math.floor(((e.clientX - left) / width) * cuantas) + 1;
	}

	function llevarA(cual: number, columna: number) {
		const sitio = elMasCercano(mesa.vista.piezas[cual]!.sitios, columna - agarre);
		if (sitio !== undefined) mesa.llevar(cual, sitio);
	}

	function bajar(e: PointerEvent & { currentTarget: HTMLElement }, cual: number) {
		const pieza = mesa.vista.piezas[cual]!;
		if (e.button !== 0 || pieza.sitios.length === 0) return;
		const columna = columnaDe(e);
		const barra = tramo(pieza);
		agarre = !esGuardia && barra && columna >= barra.desde && columna <= barra.hasta ? columna - barra.desde : 0;
		e.currentTarget.setPointerCapture(e.pointerId);
		if (mesa.cogida !== cual) mesa.coger(cual);
		arrastrando = cual;
		llevarA(cual, columna);
	}

	function mover(e: PointerEvent & { currentTarget: HTMLElement }, cual: number) {
		if (arrastrando === cual) llevarA(cual, columnaDe(e));
	}

	function subir(cual: number) {
		if (arrastrando !== cual) return;
		arrastrando = undefined;
		mesa.soltar();
	}

	function dejar(cual: number) {
		if (arrastrando !== cual) return;
		arrastrando = undefined;
		mesa.devolver();
	}
</script>

<div class="linea" style:--n={cuantas}>
	<div class="fila cabecera" aria-hidden="true">
		<span>{esGuardia ? 'Hora' : 'Hueco'}</span>
		<div class="celdas">
			{#each columnas as n (n)}<span class={['numero', { cubrir: cubrir && n >= cubrir[0] && n <= cubrir[1] }]}>{n}</span
				>{/each}
		</div>
	</div>

	{#each duenos as { nombre, desde, hasta } (nombre)}
		<section aria-label="Pases sobre {nombre}">
			<div class="fila">
				<h4>
					<code translate="no">{nombre}</code>
					<span class={esGuardia ? 'de-que-hora' : 'solo-lector'}>
						está de la {unidad} {desde} a la {hasta}
					</span>
				</h4>
				<div class="celdas" aria-hidden="true">
					<span class="barra dueno" style:grid-column="{desde} / {hasta + 1}"></span>
				</div>
			</div>
			<ul>
				{#each suyas(nombre) as { pieza, cual } (cual)}
					{@const barra = tramo(pieza)}
					{@const cogida = mesa.cogida === cual}
					<li class="fila">
						{#if pieza.sitios.length > 0}
							<button
								class={['nombre', { cogida }]}
								data-pieza={cual}
								aria-pressed={cogida}
								onclick={() => mesa.coger(cual)}
							>
								<span class={['muestra', pieza.clase]} aria-hidden="true"></span>
								<span><Texto texto={pieza.nombre} /><span class="solo-lector">, {pieza.donde}</span></span>
								{#if pieza.mal}<span class="aviso"
										><Icono nombre="error" tam={20} /><span class="solo-lector"> (no cuadra)</span></span
									>{/if}
							</button>
						{:else}
							<p class="nombre fija">
								<span class={['muestra', pieza.clase]} aria-hidden="true"></span>
								<span><Texto texto={pieza.nombre} />, {pieza.donde}. No se mueve.</span>
								{#if pieza.mal}<span class="aviso"
										><Icono nombre="error" tam={20} /><span class="solo-lector"> (no cuadra)</span></span
									>{/if}
							</p>
						{/if}
						<!-- Con el puntero se pone o se arrastra aquí; con el teclado, desde el botón del nombre. -->
						<!-- svelte-ignore a11y_no_static_element_interactions -->
						<div
							class={['celdas carril', { movible: pieza.sitios.length > 0, cogida }]}
							onpointerdown={(e) => bajar(e, cual)}
							onpointermove={(e) => mover(e, cual)}
							onpointerup={() => subir(cual)}
							onpointercancel={() => dejar(cual)}
						>
							{#each columnas as n (n)}
								<span class="celda" style:grid-column={n}>
									{#if cogida && mesa.sitios.includes(n)}
										<!-- Para quien usa el lector de pantalla del móvil, que no tiene flechas. -->
										<button class="aqui" onclick={() => mesa.poner(n)}>
											<span class="solo-lector">{esGuardia ? 'Hasta la hora' : 'Desde el hueco'} {n}</span>
										</button>
									{/if}
								</span>
							{/each}
							{#if barra}
								<span
									class={['barra', pieza.clase, { mal: pieza.mal }]}
									style:grid-column="{barra.desde} / {barra.hasta + 1}"
								></span>
							{/if}
						</div>
					</li>
				{/each}
			</ul>
		</section>
	{/each}
</div>

<style>
	.linea {
		display: grid;
		gap: var(--esp-4);
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	section,
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.fila {
		display: grid;
		grid-template-columns: minmax(0, 17rem) minmax(0, 1fr);
		gap: var(--esp-2) var(--esp-3);
		align-items: center;
		max-width: none;
	}
	.celdas {
		position: relative;
		display: grid;
		grid-template-columns: repeat(var(--n), minmax(0, 1fr));
		grid-template-rows: var(--zona-pulsable);
		align-items: center;
	}
	.cabecera .celdas {
		grid-template-rows: auto;
	}
	.cabecera {
		color: var(--texto-tenue);
	}
	.numero {
		padding-bottom: 2px;
		font-variant-numeric: tabular-nums;
		text-align: center;
	}
	/* Las horas en las que tiene que haber alguien. */
	.cubrir {
		border-bottom: 3px solid var(--laton);
		color: var(--texto);
		font-weight: 700;
	}
	h4 {
		margin: 0;
		font-size: 1.0625rem;
	}
	.de-que-hora {
		font-weight: 400;
	}
	.nombre {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		width: 100%;
		min-height: var(--zona-pulsable);
		margin: 0;
		padding: var(--esp-2) var(--esp-3);
		border: 0;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow: var(--ficha);
		color: var(--texto);
		font: inherit;
		text-align: left;
	}
	button.nombre {
		cursor: pointer;
	}
	button.nombre:hover,
	button.nombre.cogida {
		box-shadow:
			inset 0 0 0 2px var(--laton),
			var(--ficha);
	}
	.fija {
		background: none;
		box-shadow: none;
		color: var(--texto-tenue);
	}
	.muestra {
		flex: none;
		width: 6px;
		align-self: stretch;
	}
	.aviso {
		margin-left: auto;
		color: var(--error);
	}
	.aviso :global(svg) {
		display: block;
	}
	.carril {
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	/* De lado mueve el pase; de arriba abajo, la página. */
	.movible {
		cursor: grab;
		touch-action: pan-y;
	}
	.carril.cogida {
		cursor: grabbing;
		outline: 2px dashed var(--laton);
	}
	.celda {
		grid-row: 1;
		height: 100%;
	}
	.celda + .celda {
		border-left: 1px solid color-mix(in srgb, var(--borde) 40%, transparent);
	}
	.aqui {
		width: 100%;
		height: 100%;
		padding: 0;
		border: 0;
		background: none;
		cursor: inherit;
	}
	.barra {
		grid-row: 1;
		height: 1.25rem;
		margin-inline: 3px;
		border-radius: 4px;
		pointer-events: none;
	}
	/* Los mismos dibujos que las cintas de las láminas: el dueño liso, la visita a trazos y la obra doble. */
	.dueno {
		height: 0.75rem;
		background: var(--mem-dueno);
	}
	.visita {
		background: repeating-linear-gradient(90deg, var(--mem-compartido) 0 10px, transparent 10px 14px);
	}
	.obra {
		background: linear-gradient(var(--mem-mutable) 0 35%, transparent 35% 65%, var(--mem-mutable) 65%);
	}
	.muestra.visita {
		background: repeating-linear-gradient(var(--mem-compartido) 0 6px, transparent 6px 9px);
	}
	.muestra.obra {
		background: linear-gradient(90deg, var(--mem-mutable) 0 35%, transparent 35% 65%, var(--mem-mutable) 65%);
	}
	.barra.mal {
		outline: 3px solid var(--error);
		outline-offset: 2px;
	}
	@container (max-width: 44rem) {
		.fila {
			grid-template-columns: minmax(0, 1fr);
		}
		.cabecera > span:first-child {
			display: none;
		}
	}
</style>

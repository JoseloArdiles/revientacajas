<script lang="ts">
	// Qué se pone en la mesa de trabajo (P08.18): una llave tallada o todas las de una parada. Se llega desde la trastienda.
	import { goto } from '$app/navigation';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { brilla, enPocasPalabras, pideRepaso } from '#lib/expediente/llaves.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Llave from '#lib/interfaz/Llave.svelte';
	import type { Parada, VistaLlave } from '#lib/nucleo/motor.ts';
	import { deLaParada, rutaDeRonda } from '#lib/ronda/rondas.ts';
	import { rutaDeParada } from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	interface Grupo {
		parada: Parada;
		nombre: string;
		llaves: VistaLlave[];
		/** La dirección de la mesa con todas las suyas. */
		juntas: string;
	}

	const vista = $derived(juego.vista);
	const hoy = $derived(vista?.hoy.dia ?? 0);
	const grupos = $derived.by((): Grupo[] => {
		void vista;
		const talladas = juego.motor.llavero().filter((ll) => ll.se_practica);
		return (juego.indice?.distritos ?? []).flatMap(({ parada, nombre }) => {
			const llaves = talladas.filter((ll) => ll.parada === parada);
			return llaves.length > 0
				? { parada, nombre, llaves, juntas: rutaDeRonda({ tipo: 'PracticaDeParada', parada }) }
				: [];
		});
	});
	const deLaLlave = ({ concepto }: VistaLlave) => rutaDeRonda({ tipo: 'Practica', concepto });

	/** La que se enseña abierta, y la primera: la parada en curso o, si ahí aún no hay ninguna llave, la última que las tenga. */
	const abierto = $derived.by(() => {
		const actual = vista?.cajas.find(
			(c) => c.clase !== 'CajaBlindada' && (c.acceso === 'AMedias' || c.acceso === 'Disponible')
		);
		return grupos.find((g) => g.parada === actual?.parada) ?? grupos.at(-1);
	});
	const enOrden = $derived(abierto ? [abierto, ...grupos.filter((g) => g !== abierto)] : []);

	let elegido = $state<string>();
	/** Sin tocar nada, una que pida repaso: es a la que más le vale. */
	const que = $derived.by(() => {
		if (elegido || !abierto) return elegido;
		return deLaLlave(abierto.llaves.find((ll) => pideRepaso(ll, hoy)) ?? abierto.llaves[0]!);
	});
	const variasLlaves = $derived(grupos.some((g) => g.juntas === que));
</script>

<svelte:head><title>La mesa de trabajo. Revientacajas</title></svelte:head>

<Barra titulo="La mesa de trabajo" detalle="Sin alarmas ni botín" monedas={vista?.monedas}>
	<a class="boton boton--secundario" href="/trastienda">Volver a la trastienda</a>
</Barra>

{#snippet opcion(valor: string, titulo: string, estado: string, llave?: VistaLlave)}
	<label>
		<input type="radio" name="que" value={valor} checked={valor === que} onchange={() => (elegido = valor)} />
		<span class="bola" aria-hidden="true"></span>
		<span class="que">
			<Texto texto={titulo} />
			<span class="estado">{estado}</span>
		</span>
		{#if llave}
			<Llave
				talla={llave.talla}
				dientes={llave.dientes}
				oxido={llave.oxido}
				estuvoPulida={llave.pulida_el !== null && !brilla(llave)}
				tam={24}
				muda
			/>
		{:else}
			<Icono nombre="llavero" />
		{/if}
	</label>
{/snippet}

<main id="contenido">
	{#if !vista}
		<p role="status">Encendiendo la luz de la mesa…</p>
	{:else if grupos.length === 0}
		<p>Todavía no hay llaves que practicar. La primera se talla en la Estación del Norte.</p>
		<p class="botones"><a class="boton boton--principal" href={rutaDeParada(0)}>Ir a la Estación del Norte</a></p>
	{:else}
		<form
			onsubmit={(e) => {
				e.preventDefault();
				if (que) void goto(que);
			}}
		>
			<fieldset>
				<legend><h2>¿Qué llave quieres practicar?</h2></legend>
				<p class="tenue">Llaves talladas, por parada. Lo que hagas cuenta para una llave solo si toca repasarla.</p>
				{#each enOrden as grupo (grupo.parada)}
					<details open={grupo === abierto}>
						<summary>
							<h3>{typeof grupo.parada === 'number' ? `${grupo.parada}. ` : ''}{grupo.nombre}</h3>
							<span class="tenue">{textos.llaves(grupo.llaves.length)}</span>
						</summary>
						<div class="opciones">
							{#if grupo.llaves.length > 1}
								{@render opcion(
									grupo.juntas,
									`Todas las ${textos.minuscula(deLaParada(grupo.nombre))}`,
									`${textos.llaves(grupo.llaves.length)}, mezcladas`
								)}
							{/if}
							{#each grupo.llaves as llave (llave.concepto)}
								{@render opcion(deLaLlave(llave), llave.nombre, enPocasPalabras(llave, hoy), llave)}
							{/each}
						</div>
					</details>
				{/each}
			</fieldset>
			<div class="botones">
				<button class="boton boton--principal">
					<Icono nombre="llave" />{variasLlaves ? 'Practicar estas llaves' : 'Practicar una llave'}
				</button>
			</div>
		</form>
	{/if}
</main>

<style>
	main {
		max-width: 46rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	p,
	h2,
	h3 {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
	}
	h3 {
		font-size: 1.125rem;
	}
	fieldset {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-3);
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}
	legend {
		padding: 0;
	}
	.tenue,
	.estado {
		color: var(--texto-tenue);
	}
	details {
		border-radius: var(--radio-puerta);
		box-shadow: inset 0 0 0 1px var(--borde);
	}
	summary {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 var(--esp-3);
		min-height: var(--zona-pulsable);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-puerta);
		cursor: pointer;
	}
	summary::before {
		content: '▸';
		color: var(--laton);
	}
	details[open] > summary::before {
		content: '▾';
	}
	summary::-webkit-details-marker {
		display: none;
	}
	.opciones {
		display: grid;
		gap: 4px;
		padding: 0 var(--esp-2) var(--esp-2);
	}
	label {
		position: relative;
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ficha);
		cursor: pointer;
	}
	/* El botón de opción de verdad ocupa la fila entera, por debajo: el teclado y los lectores de pantalla van como siempre. */
	input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
		/* Con el tabulador no se queda tapada por el botón de abajo. */
		scroll-margin-block: var(--esp-4) 6rem;
	}
	.bola {
		width: 16px;
		height: 16px;
		border-radius: 50%;
		box-shadow: inset 0 0 0 2px var(--borde);
	}
	.que {
		line-height: 1.35;
		overflow-wrap: anywhere;
	}
	.estado {
		display: block;
		font-size: 1rem;
	}
	label > :global(svg) {
		color: var(--laton);
	}
	label:hover {
		background: color-mix(in srgb, var(--esmalte-alto) 60%, transparent);
	}
	label:has(input:checked) {
		border: var(--borde-elegido, 0);
		background: var(--esmalte-alto);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	label:has(input:checked) .bola {
		background: radial-gradient(circle, var(--laton) 0 4px, transparent 4.5px);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	label:has(input:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		margin-top: var(--esp-4);
	}
	/* La lista puede ser larga: el botón se queda a la vista. */
	@media (min-height: 25rem) {
		form .botones {
			position: sticky;
			bottom: 0;
			padding-block: var(--esp-3);
			border-top: 1px solid var(--borde);
			background: var(--esmalte);
		}
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		summary {
			padding-inline: var(--esp-3);
		}
	}
</style>

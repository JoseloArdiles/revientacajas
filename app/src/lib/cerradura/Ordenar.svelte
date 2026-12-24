<script lang="ts">
	// T05, ordenar líneas. A un lado, el programa que se va montando; al otro, la bandeja de líneas sueltas,
	// con alguna que sobra. Todo se hace con botones: tocar una de la bandeja la añade al final, y cada una del
	// programa se sube, se baja o se quita. Con el foco en una línea valen también las flechas y Supr.
	import { tick } from 'svelte';
	import { anunciador } from '#lib/director/anunciador.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import Fichas from './Fichas.svelte';
	import { montar, mover, textoDe } from './orden.ts';
	import { enPalabras, pasesDe } from './pases.ts';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'Ordenar'> = $props();

	let puestas = $state<number[]>([]);
	let lista = $state<HTMLElement>();

	const programa = $derived(montar(cuerpo.fijas, cuerpo.lineas, puestas));
	/** Las cintas de los pases, en el margen: cambian al mover una línea. Si chocan o no, se dice al probar. */
	const pases = $derived(pasesDe(programa));
	const sueltas = $derived(cuerpo.lineas.map((_, i) => i).filter((i) => !puestas.includes(i)));
	/** Las que se han puesto y estaban bien, en su puesto. */
	const partes = $derived(resuelto?.respuesta ? resuelto.explicacion.partes : undefined);
	const buena = $derived.by(() => {
		const respuesta = resuelto?.explicacion.soluciones[0]?.respuesta;
		return respuesta?.tipo === 'Orden'
			? montar(cuerpo.fijas, cuerpo.lineas, respuesta.lineas)
			: undefined;
	});

	$effect(() => {
		alCambiar({
			respuesta:
				puestas.length > 0 ? { tipo: 'Orden', lineas: $state.snapshot(puestas) } : undefined,
			falta: 'Añade líneas al programa',
			empezada: puestas.length > 0
		});
	});

	const nombre = (cual: number) => `«${textoDe(cuerpo.lineas[cual] ?? [])}»`;

	function anadir(cual: number) {
		puestas = [...puestas, cual];
		anunciador().decir(`${nombre(cual)} añadida en la posición ${puestas.length}`);
		// Su botón ha desaparecido: el foco sigue a la línea.
		void enfocar(cual, 'subir');
	}

	function quitar(cual: number) {
		puestas = puestas.filter((p) => p !== cual);
		anunciador().decir(`${nombre(cual)} vuelve a la bandeja`);
		void enfocar(cual, 'anadir');
	}

	function llevar(cual: number, saltos: -1 | 1) {
		const de = puestas.indexOf(cual);
		const a = de + saltos;
		if (a < 0 || a >= puestas.length) {
			anunciador().decir(saltos < 0 ? 'Ya es la primera' : 'Ya es la última');
			return;
		}
		puestas = mover(puestas, de, a);
		anunciador().decir(`${nombre(cual)} movida a la posición ${a + 1} de ${puestas.length}`);
		void enfocar(cual, saltos < 0 ? 'subir' : 'bajar');
	}

	/** Al cambiar de sitio, el navegador le quita el foco al botón que se acaba de pulsar. */
	async function enfocar(cual: number, boton: string) {
		await tick();
		lista?.querySelector<HTMLElement>(`[data-cual="${cual}"] [data-boton="${boton}"]`)?.focus();
	}

	function tecla(e: KeyboardEvent, cual: number) {
		if (e.ctrlKey || e.altKey || e.metaKey) return;
		if (e.key === 'ArrowUp') llevar(cual, -1);
		else if (e.key === 'ArrowDown') llevar(cual, 1);
		else if (e.key === 'Delete' || e.key === 'Backspace') quitar(cual);
		else return;
		e.preventDefault();
	}
</script>

<div class="mesa" bind:this={lista}>
	<section>
		<h3>Tu programa</h3>
		<ol class={['programa', pases.length > 0 && 'con-cintas']} style:--cintas={pases.length || undefined}>
			{#each programa as { fichas, sangria, puesto, cual }, i (cual ?? `fija-${i}-${textoDe(fichas)}`)}
				{@const estado = puesto === undefined ? undefined : partes?.[puesto]?.estado}
				<!-- Las teclas llegan desde sus botones, que son los que reciben el foco. -->
				<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
				<li
					data-cual={cual}
					class={{ fija: cual === undefined, bien: estado?.startsWith('Bien'), mal: estado === 'Mal' }}
					onkeydown={cual === undefined || resuelto ? undefined : (e) => tecla(e, cual)}
				>
					{#each pases as { clase, desde, hasta }, n (n)}
						{#if i + 1 >= desde && i + 1 <= hasta}
							<span
								class={['cinta', clase, { empieza: i + 1 === desde, acaba: i + 1 === hasta }]}
								style:--i={n}
							></span>
						{/if}
					{/each}
					<span class="renglon" style:padding-left="{sangria * 2}ch"><Fichas {fichas} /></span>
					{#if estado}
						<span class="estado">
							<Icono nombre={estado === 'Mal' ? 'error' : 'exito'} tam={20} />
							<span class="solo-lector">{estado === 'Mal' ? 'Mal puesta' : 'Bien puesta'}</span>
						</span>
					{:else if cual !== undefined && !resuelto}
						<span class="mandos">
							<button data-boton="subir" onclick={() => llevar(cual, -1)}>
								<Icono nombre="subir" /><span class="solo-lector">Subir {nombre(cual)}</span>
							</button>
							<button data-boton="bajar" onclick={() => llevar(cual, 1)}>
								<Icono nombre="bajar" /><span class="solo-lector">Bajar {nombre(cual)}</span>
							</button>
							<button data-boton="quitar" onclick={() => quitar(cual)}>
								<Icono nombre="quitar" /><span class="solo-lector">Quitar {nombre(cual)}</span>
							</button>
						</span>
					{/if}
				</li>
			{/each}
			{#if programa.length === 0}<li class="vacio">Toca una línea suelta para añadirla.</li>{/if}
		</ol>
		{#if pases.length > 0}
			<ul class="leyenda" aria-label="Hasta dónde llega cada pase">
				{#each pases as pase, n (n)}
					<li>
						<span class={['muestra', pase.clase]}></span><span><Texto texto={enPalabras(pase)} /></span>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	{#if resuelto}
		{#if buena}
			<section>
				<h3>El programa que vale</h3>
				<ol class="programa">
					{#each buena as { fichas, sangria }, i (i)}
						<li><span class="renglon" style:padding-left="{sangria * 2}ch"><Fichas {fichas} /></span></li>
					{/each}
				</ol>
			</section>
		{/if}
	{:else}
		<section>
			<h3>Líneas sueltas</h3>
			<ul class="bandeja">
				{#each sueltas as cual (cual)}
					<li data-cual={cual}>
						<button data-boton="anadir" onclick={() => anadir(cual)}>
							<span class="solo-lector">Añadir al programa: </span><Fichas
								fichas={cuerpo.lineas[cual] ?? []}
							/>
						</button>
					</li>
				{:else}
					<li class="vacio">No queda ninguna.</li>
				{/each}
			</ul>
		</section>
	{/if}
</div>

<style>
	.mesa {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		gap: var(--esp-5);
		align-items: start;
	}
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	ol,
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	.programa {
		padding: var(--esp-2) 0;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		counter-reset: linea;
	}
	.programa li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		min-height: 48px;
		padding: 0 var(--esp-2) 0 0;
	}
	.programa li:not(.vacio) {
		counter-increment: linea;
	}
	.programa li:not(.vacio)::before {
		content: counter(linea) / '';
		flex: none;
		width: 3ch;
		margin-right: 1ch;
		color: var(--texto-tenue);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
		text-align: right;
	}
	.renglon {
		flex: 1;
		min-width: 0;
	}
	/* Las cintas de tiempo, como en las láminas: a trazos la de visita y doble la de obra. */
	.con-cintas li {
		position: relative;
		padding-left: calc(var(--cintas) * 0.75rem + 0.25rem);
	}
	.visita {
		--color: var(--mem-compartido);
		background: repeating-linear-gradient(var(--color) 0 6px, transparent 6px 9px);
	}
	.obra {
		--color: var(--mem-mutable);
		background: linear-gradient(90deg, var(--color) 0 2px, transparent 2px 4px, var(--color) 4px);
	}
	.cinta {
		position: absolute;
		inset: 0 auto 0 calc(0.4rem + var(--i) * 0.75rem);
		width: 6px;
	}
	.cinta.empieza {
		top: 0.5rem;
		border-radius: 3px 3px 0 0;
	}
	.cinta.acaba {
		bottom: 0.5rem;
		border-radius: 0 0 3px 3px;
	}
	.leyenda {
		margin-top: var(--esp-2);
		font-size: 1rem;
	}
	.leyenda li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
	}
	.muestra {
		flex: none;
		width: 6px;
		height: 1.25rem;
	}
	/* Las que ya venían puestas no se mueven: van más tenues y sin botones. */
	.fija .renglon {
		color: var(--texto-tenue);
	}
	.vacio {
		padding: var(--esp-3) var(--esp-4);
		color: var(--texto-tenue);
	}
	.mandos {
		display: flex;
		flex: none;
	}
	.mandos button {
		display: grid;
		place-items: center;
		min-width: var(--zona-pulsable);
		min-height: var(--zona-pulsable);
		padding: 0;
		border: 0;
		border-radius: var(--radio-boton);
		background: none;
		color: var(--laton);
		cursor: pointer;
	}
	.mandos button:hover {
		background: var(--esmalte-alto);
	}
	.estado {
		flex: none;
		padding-right: var(--esp-2);
	}
	.bien .estado {
		color: var(--exito);
	}
	.mal {
		box-shadow: inset 3px 0 0 var(--error);
	}
	.mal .estado {
		color: var(--error);
	}
	.bandeja {
		display: grid;
		gap: var(--esp-2);
	}
	.bandeja button {
		width: 100%;
		min-height: 48px;
		padding: var(--esp-2) var(--esp-4);
		border: 0;
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 1px var(--borde);
		text-align: left;
		cursor: pointer;
	}
	.bandeja button:hover {
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
	}
</style>

<script lang="ts">
	// T05, ordenar líneas. A un lado, el programa que se va montando; al otro, la bandeja de líneas sueltas,
	// con alguna que sobra. Todo se hace con botones: tocar una de la bandeja la añade al final, y cada una del
	// programa se sube, se baja o se quita. Con el foco en una línea valen también las flechas y Supr.
	import { tick } from 'svelte';
	import { anunciador } from '#lib/director/anunciador.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import Fichas from './Fichas.svelte';
	import { montar, mover, plegables, siguiente, textoDe, type Renglon } from './orden.ts';
	import { enPalabras, pasesDe } from './pases.ts';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'Ordenar'> = $props();

	let puestas = $state<number[]>([]);
	let lista = $state<HTMLElement>();

	const programa = $derived(montar(cuerpo.fijas, cuerpo.lineas, puestas));
	/** Las cintas de los pases, en el margen: cambian al mover una línea. Si chocan o no, se dice al probar. */
	const pases = $derived(pasesDe(programa));
	/** Las funciones que ya están hechas, arriba y abajo: en un programa largo empiezan plegadas. */
	const plegadas = $derived(plegables(cuerpo.fijas));
	let abiertas = $state({ delante: false, detras: false });
	const hueco = $derived(resuelto ? undefined : siguiente(cuerpo.fijas, puestas.length));
	const sueltas = $derived(cuerpo.lineas.map((_, i) => i).filter((i) => !puestas.includes(i)));
	/** Las que se han puesto y estaban bien, en su puesto. */
	const partes = $derived(resuelto?.respuesta ? resuelto.explicacion.partes : undefined);
	const buena = $derived.by(() => {
		const respuesta = resuelto?.explicacion.soluciones[0]?.respuesta;
		// Si es la que se acaba de montar, enseñarla otra vez no dice nada nuevo.
		return respuesta?.tipo === 'Orden' && respuesta.lineas.join() !== puestas.join()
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

	type Trozo = 'delante' | 'detras';
	/** Las líneas que se ven del programa, con su número. En lugar de las plegadas va un trozo. */
	function aLaVista(todas: Renglon[]) {
		const finDeDelante = plegadas.delante;
		// Una línea de más, puesta al final, cae detrás de las fijas: se cuenta desde la última fija.
		const ultimaFija = todas.findLastIndex((r) => r.cual === undefined);
		const inicioDeDetras = plegadas.detras ? ultimaFija - plegadas.detras + 1 : todas.length;
		return todas.flatMap((renglon, i): ({ i: number } & Partial<Renglon> & { trozo?: Trozo; hasta?: number })[] => {
			const trozo: Trozo | undefined =
				i < finDeDelante ? 'delante' : i >= inicioDeDetras && i <= ultimaFija ? 'detras' : undefined;
			if (!trozo) return [{ i, ...renglon }];
			const primera = trozo === 'delante' ? 0 : inicioDeDetras;
			const boton =
				i === primera ? [{ i, trozo, hasta: trozo === 'delante' ? finDeDelante : ultimaFija + 1 }] : [];
			return abiertas[trozo] ? [...boton, { i, ...renglon }] : boton;
		});
	}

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

{#snippet plegado(cual: Trozo, desde: number, hasta: number)}
	<li class="plegado">
		<button aria-expanded={abiertas[cual]} onclick={() => (abiertas[cual] = !abiertas[cual])}>
			<span aria-hidden="true">{abiertas[cual] ? '▾' : '▸'}</span>
			Líneas {desde} a {hasta}: ya están hechas
		</button>
	</li>
{/snippet}

<div class="mesa" bind:this={lista}>
	<section>
		<h3>Tu programa</h3>
		<ol class={['programa', pases.length > 0 && 'con-cintas']} style:--cintas={pases.length || undefined}>
			{#each aLaVista(programa) as { i, fichas = [], sangria = 0, puesto, cual, trozo, hasta = 0 } (cual ?? trozo ?? `fija-${i}-${textoDe(fichas)}`)}
				{#if i === hueco && trozo !== 'delante'}
					<li class="hueco">Aquí va la siguiente</li>
				{/if}
				{#if trozo}
					{@render plegado(trozo, i + 1, hasta)}
				{:else}
					{@const estado = puesto === undefined ? undefined : partes?.[puesto]?.estado}
					<!-- Las teclas llegan desde sus botones, que son los que reciben el foco. -->
					<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
					<li
						data-cual={cual}
						data-n={i + 1}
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
				{/if}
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
					{#each aLaVista(buena) as { i, fichas = [], sangria = 0, trozo, hasta = 0 } (trozo ?? i)}
						{#if trozo}
							{@render plegado(trozo, i + 1, hasta)}
						{:else}
							<li data-n={i + 1}>
								<span class="renglon" style:padding-left="{sangria * 2}ch"><Fichas {fichas} /></span>
							</li>
						{/if}
					{/each}
				</ol>
			</section>
		{/if}
	{:else}
		<section class="sueltas">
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
	/* Con el programa a la izquierda y más alto que la ventana, las líneas sueltas van con quien baja. */
	.sueltas {
		position: sticky;
		top: var(--esp-3);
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
	}
	.programa li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		min-height: 1.75rem;
		padding: 0 var(--esp-2) 0 0;
	}
	/* Solo las que se mueven llevan botones, y esos necesitan sitio para el dedo. */
	.programa li:has(.mandos),
	.programa .vacio {
		min-height: 48px;
	}
	.programa li[data-n]::before {
		content: attr(data-n) / '';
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
	/* Dónde cae la próxima: en un programa con líneas ya puestas no siempre es al final. */
	.programa .hueco {
		margin: 2px var(--esp-2) 2px 4ch;
		padding: 0 var(--esp-2);
		border: 1px dashed var(--laton);
		border-radius: var(--radio-ficha);
		color: var(--texto-tenue);
	}
	.plegado button {
		width: 100%;
		min-height: var(--zona-pulsable);
		padding: 0 var(--esp-3);
		border: 0;
		background: none;
		color: var(--texto-tenue);
		text-align: left;
		cursor: pointer;
	}
	.plegado button:hover {
		background: var(--esmalte-alto);
	}
	.plegado span {
		color: var(--laton);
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

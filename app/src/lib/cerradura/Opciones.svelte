<script lang="ts">
	// Las opciones de un reto: botones de opción de verdad (o casillas, si hay que elegir varias) con su número
	// delante, que de serie es también su tecla. Después de probar se quedan a la vista solo la tuya y la buena, cada
	// una con su icono y su palabra.
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Salida } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { contestado } from './contestado.ts';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import { atajoDe } from './teclas.ts';

	/** Una opción es una frase o lo que imprime un programa. */
	export type Opcion = { texto: string } | { salida: Salida };

	interface Props {
		/** El nombre del grupo para el lector de pantalla: la pregunta. */
		etiqueta: string;
		/** Con título cuando hay más de uno: «Sí, compila» y «No compila». Los números siguen de uno a otro. */
		grupos: { titulo?: string; opciones: Opcion[] }[];
		varias?: boolean;
		elegidas: number[];
		alElegir: (elegidas: number[]) => void;
		/** Las buenas, cuando ya se ha probado. */
		buenas?: number[];
		/** Los espacios se ven como puntos. */
		mostrarEspacios?: boolean;
		/** Las teclas `1` a `6` eligen (o las que se hayan puesto en Ajustes). Con varias preguntas a la vez, solo en una. */
		atajos?: boolean;
	}

	let {
		etiqueta,
		grupos,
		varias = false,
		elegidas,
		alElegir,
		buenas,
		mostrarEspacios = false,
		atajos = true
	}: Props = $props();

	const estado = contestado();
	const suyas = $derived(estado().enBlanco ? [] : elegidas);
	/** Ya no se cambian. */
	const quietas = $derived(!!buenas || estado().dada);

	const nombre = $props.id();
	let grupo: HTMLElement;

	const total = $derived(grupos.reduce((suma, g) => suma + g.opciones.length, 0));
	/** El primer número de cada grupo. */
	const desde = $derived(
		grupos.map((_, i) => grupos.slice(0, i).reduce((suma, g) => suma + g.opciones.length, 0))
	);

	function elegir(cual: number) {
		if (!varias) alElegir([cual]);
		else if (elegidas.includes(cual)) alElegir(elegidas.filter((e) => e !== cual));
		else alElegir([...elegidas, cual].sort((a, b) => a - b));
	}

	function tecla(e: KeyboardEvent) {
		const cual = Number(/^opcion(\d)$/.exec(atajoDe(e) ?? '')?.[1]) - 1;
		if (!atajos || quietas || !(cual >= 0 && cual < total)) return;
		e.preventDefault();
		elegir(cual);
		grupo.querySelectorAll('input')[cual]?.focus();
	}
</script>

<svelte:window onkeydown={tecla} />

<div bind:this={grupo} class="opciones" role={varias ? 'group' : 'radiogroup'} aria-label={etiqueta}>
	{#each grupos as { titulo, opciones }, g (g)}
		{@const primero = desde[g] ?? 0}
		{@const seVe = (i: number) => !buenas || buenas.includes(i) || suyas.includes(i)}
		{#if opciones.some((_, i) => seVe(primero + i))}
			{#if titulo}<h3 id="{nombre}-{g}">{titulo}</h3>{/if}
			{#each opciones as opcion, k (k)}
				{@const i = primero + k}
				{@const elegida = suyas.includes(i)}
				{@const buena = buenas?.includes(i)}
				{#if seVe(i)}
					<label class={{ elegida, buena, mala: buenas && elegida && !buena }}>
						<input
							type={varias ? 'checkbox' : 'radio'}
							name={nombre}
							checked={elegida}
							disabled={quietas}
							aria-describedby={titulo ? `${nombre}-${g}` : undefined}
							onchange={() => elegir(i)}
						/>
						<span class="num" aria-hidden="true">{i + 1}</span>
						<span class="cual">
							{#if 'salida' in opcion}
								<SalidaTerminal salida={opcion.salida} {mostrarEspacios} />
							{:else}
								<span class="texto"><Texto texto={opcion.texto} /></span>
							{/if}
							{#if buena}
								<span class="veredicto bien">
									<Icono nombre="exito" tam={20} />{elegida ? 'Tu respuesta, y es la buena' : 'La respuesta'}
								</span>
							{:else if buenas}
								<span class="veredicto mal"><Icono nombre="error" tam={20} />Tu respuesta</span>
							{/if}
						</span>
					</label>
				{/if}
			{/each}
		{/if}
	{/each}
</div>

<style>
	.opciones {
		display: grid;
		gap: var(--esp-1);
	}
	h3 {
		margin: var(--esp-2) 0 0;
		color: var(--texto-tenue);
		font-family: var(--fuente-texto);
		font-size: 1rem;
	}
	label {
		position: relative;
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-3);
		min-height: 48px;
		padding: 6px 14px 6px 10px;
		border-radius: var(--radio-campo);
		cursor: pointer;
	}
	input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: inherit;
	}
	.num {
		display: grid;
		place-items: center;
		width: 1.75rem;
		height: 1.75rem;
		border-radius: 50%;
		box-shadow: inset 0 0 0 2px var(--borde);
		font-size: 1rem;
		font-weight: 700;
	}
	/* Las casillas, cuadradas: se ve que se pueden marcar varias. */
	label:has([type='checkbox']) .num {
		border-radius: 5px;
	}
	label:hover {
		background: color-mix(in srgb, var(--esmalte-alto) 70%, transparent);
	}
	.elegida {
		border: var(--borde-elegido, 0);
		background: var(--esmalte-alto);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	.elegida .num {
		background: var(--laton);
		box-shadow: none;
		color: var(--sobre-laton);
	}
	label:has(input:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	label:has(input:disabled) {
		cursor: default;
	}
	.buena {
		box-shadow: inset 0 0 0 2px var(--exito);
	}
	.mala {
		box-shadow: inset 0 0 0 2px var(--error);
	}
	.mala .num {
		background: var(--error);
		color: var(--esmalte);
	}
	/* Un arreglo de varias líneas trae cada una en la suya. */
	.texto {
		white-space: pre-line;
	}
	.veredicto {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: 1rem;
		font-weight: 700;
	}
	.bien {
		color: var(--exito);
	}
	.mal {
		color: var(--error);
	}
</style>

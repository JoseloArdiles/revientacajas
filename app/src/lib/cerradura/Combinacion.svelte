<script lang="ts">
	// La combinación de una caja clásica: el dial y una rueda por cifra. Se juega entera con el teclado, tocando el
	// dial o con los botones de cada rueda. La usan la taquilla de la estación y la máquina del Tuerto.
	//
	// Cada rueda es un control de los que suben y bajan (`spinbutton`).
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Dial from './Dial.svelte';

	interface Props {
		/** Una por rueda. Sin girar, `undefined`. */
		cifras: (number | undefined)[];
		enJuego: boolean;
		alCambiar?: () => void;
		/** Intro en una rueda. */
		alProbar: () => void;
	}

	let { cifras = $bindable(), enJuego, alCambiar, alProbar }: Props = $props();

	let activa = $state(0);
	const ruedas: HTMLElement[] = $state([]);

	function poner(rueda: number, cifra: number) {
		cifras[rueda] = (cifra + 10) % 10;
		sonido.tocar('dial_trinquete');
		alCambiar?.();
	}

	function girar(rueda: number, cuanto: 1 | -1) {
		const ahora = cifras[rueda];
		// La primera vez, subir empieza por el 0 y bajar, por el 9.
		poner(rueda, ahora === undefined ? (cuanto === 1 ? 0 : 9) : ahora + cuanto);
		activa = rueda;
	}

	/** Pone el foco en una rueda. */
	export function enfocar(rueda: number) {
		activa = Math.max(0, Math.min(cifras.length - 1, rueda));
		ruedas[activa]?.focus();
	}

	/** Pulsar una cifra del dial la pone en la rueda en la que se está, y pasa a la siguiente vacía. */
	function delDial(cifra: number) {
		poner(activa, cifra);
		const vacia = cifras.findIndex((c) => c === undefined);
		if (vacia !== -1) activa = vacia;
	}

	function teclaEnRueda(e: KeyboardEvent, rueda: number) {
		if (e.ctrlKey || e.altKey || e.metaKey) return;
		if (/^\d$/.test(e.key)) {
			poner(rueda, Number(e.key));
			enfocar(rueda + 1);
		} else if (e.key === 'ArrowUp') girar(rueda, 1);
		else if (e.key === 'ArrowDown') girar(rueda, -1);
		else if (e.key === 'ArrowLeft') enfocar(rueda - 1);
		else if (e.key === 'ArrowRight') enfocar(rueda + 1);
		else if (e.key === 'Home') poner(rueda, 0);
		else if (e.key === 'End') poner(rueda, 9);
		else if (e.key === 'Backspace' || e.key === 'Delete') cifras[rueda] = undefined;
		else if (e.key === 'Enter') alProbar();
		else return;
		e.preventDefault();
	}

	/** Vuelve a la rueda en la que se estaba. */
	export function volver() {
		ruedas[activa]?.focus();
	}
</script>

<div class="dial" {@attach consejo('dial')}>
	<Dial
		dial={{ posiciones: 10, cifras: true, elegida: cifras[activa] }}
		alElegir={enJuego ? delDial : undefined}
	/>
</div>

<div class="ruedas" role="group" aria-label="La combinación">
	{#each cifras as cifra, i (i)}
		{@const nombre = `Rueda ${i + 1}`}
		<div class={['rueda', i === activa && enJuego && 'activa']}>
			<button
				tabindex="-1"
				aria-label="Subir la {nombre.toLowerCase()}"
				disabled={!enJuego}
				onclick={() => girar(i, 1)}><Icono nombre="subir" /></button
			>
			<div
				bind:this={ruedas[i]}
				class="cifra"
				role="spinbutton"
				tabindex={enJuego ? 0 : -1}
				aria-label="{nombre} de {cifras.length}"
				aria-valuemin={0}
				aria-valuemax={9}
				aria-valuenow={cifra}
				aria-valuetext={cifra === undefined ? 'sin girar' : String(cifra)}
				aria-disabled={!enJuego}
				onfocus={() => (activa = i)}
				onkeydown={(e) => enJuego && teclaEnRueda(e, i)}
			>
				{cifra ?? '–'}
			</div>
			<button
				tabindex="-1"
				aria-label="Bajar la {nombre.toLowerCase()}"
				disabled={!enJuego}
				onclick={() => girar(i, -1)}><Icono nombre="bajar" /></button
			>
		</div>
	{/each}
</div>

<style>
	.dial {
		width: min(100%, 17rem);
		margin: var(--esp-4) auto;
	}
	.ruedas {
		display: flex;
		justify-content: center;
		gap: var(--esp-2) clamp(4px, 2cqi, var(--esp-3));
	}
	/* Con cinco en un móvil se encogen: en una sola fila se leen como un número. */
	.rueda {
		display: grid;
		flex: 0 1 4rem;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-1);
		min-width: 0;
	}
	.rueda button {
		display: grid;
		place-items: center;
		min-height: var(--zona-pulsable);
		padding: 0;
		border: 0;
		border-radius: var(--radio-boton);
		background: none;
		color: var(--texto);
		cursor: pointer;
	}
	.rueda button:hover:enabled {
		background: var(--esmalte);
	}
	.rueda button:disabled {
		cursor: default;
		opacity: 0.4;
	}
	.cifra {
		display: grid;
		place-items: center;
		height: 4.5rem;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: 2.25rem;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
	.activa .cifra {
		border: var(--borde-elegido, 0);
		box-shadow:
			var(--grabado),
			inset 0 0 0 2px var(--laton);
	}
	@media (max-width: 599px) {
		.dial {
			width: min(100%, 14rem);
		}
	}
</style>

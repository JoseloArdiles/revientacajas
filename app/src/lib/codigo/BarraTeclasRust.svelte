<script lang="ts">
	// La barra de teclas de Rust (CMP-16): la red de seguridad del spike S4.
	//
	// Con un teclado español, `{ } [ ] | # \ ~ @` van con AltGr, y `^` y `` ` `` son teclas muertas.
	// Si en algún navegador o en la app de escritorio alguna no llegara bien al editor, o en una
	// pantalla táctil, estos botones la escriben en el cursor del editor.
	//
	// Accesibilidad: es una barra de herramientas ARIA (`role="toolbar"`). Ocupa una sola parada
	// de Tab y dentro se pasa de botón en botón con las flechas, Inicio y Fin (*roving tabindex*).
	// Cada botón dice en palabras lo que escribe, porque un lector de pantalla no siempre lee bien
	// un símbolo suelto.

	interface Props {
		/** Escribe el texto en el cursor del editor. */
		oninsertar: (texto: string) => void;
		/** Nombre del editor al que escribe, para la etiqueta de la barra. */
		editor?: string;
	}

	let { oninsertar, editor = 'el editor' }: Props = $props();

	const teclas: { texto: string; nombre: string }[] = [
		{ texto: '{', nombre: 'llave que abre' },
		{ texto: '}', nombre: 'llave que cierra' },
		{ texto: '[', nombre: 'corchete que abre' },
		{ texto: ']', nombre: 'corchete que cierra' },
		{ texto: '(', nombre: 'paréntesis que abre' },
		{ texto: ')', nombre: 'paréntesis que cierra' },
		{ texto: '<', nombre: 'menor que' },
		{ texto: '>', nombre: 'mayor que' },
		{ texto: '|', nombre: 'barra vertical' },
		{ texto: '&', nombre: 'et, préstamo' },
		{ texto: '&mut ', nombre: 'préstamo mutable' },
		{ texto: ';', nombre: 'punto y coma' },
		{ texto: ':', nombre: 'dos puntos' },
		{ texto: '::', nombre: 'ruta, dos veces dos puntos' },
		{ texto: "'", nombre: 'comilla simple' },
		{ texto: '"', nombre: 'comillas dobles' },
		{ texto: '#', nombre: 'almohadilla o numeral' },
		{ texto: '!', nombre: 'exclamación' },
		{ texto: '?', nombre: 'interrogación' },
		{ texto: '=', nombre: 'igual' },
		{ texto: '->', nombre: 'flecha' },
		{ texto: '=>', nombre: 'flecha doble' },
		{ texto: '\\', nombre: 'barra invertida' },
		{ texto: '~', nombre: 'virgulilla' }
	];

	let activo = $state(0);
	let botones: HTMLButtonElement[] = $state([]);

	function moverCon(evento: KeyboardEvent) {
		const destinos: Record<string, number> = {
			ArrowRight: (activo + 1) % teclas.length,
			ArrowLeft: (activo - 1 + teclas.length) % teclas.length,
			Home: 0,
			End: teclas.length - 1
		};
		const destino = destinos[evento.key];
		if (destino === undefined) return;
		evento.preventDefault();
		activo = destino;
		botones[destino]?.focus();
	}
</script>

<div
	class="barra"
	role="toolbar"
	aria-label={`Barra de teclas de Rust: escriben en ${editor}`}
	tabindex="-1"
	onkeydown={moverCon}
>
	{#each teclas as tecla, i (tecla.texto)}
		<button
			type="button"
			bind:this={botones[i]}
			tabindex={i === activo ? 0 : -1}
			aria-label={`${tecla.texto.trim()}, ${tecla.nombre}`}
			title={tecla.nombre}
			onmousedown={(e) => e.preventDefault()}
			onfocus={() => (activo = i)}
			onclick={() => {
				activo = i;
				oninsertar(tecla.texto);
			}}>{tecla.texto.trim()}</button
		>
	{/each}
</div>

<style>
	.barra {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
		margin-top: 0.5rem;
	}
	button {
		min-width: 2.75rem;
		min-height: 2.75rem; /* 44 px: objetivo táctil cómodo */
		padding: 0 0.5rem;
		font: inherit;
		font-family: var(--fuente-codigo);
		font-variant-ligatures: none;
		color: var(--texto);
		background: var(--esmalte-alto);
		border: 1px solid var(--borde);
		border-radius: 4px;
		cursor: pointer;
	}
	button:hover {
		border-color: var(--laton);
	}
	button:focus-visible {
		outline: 3px solid var(--laton);
		outline-offset: 2px;
	}
</style>

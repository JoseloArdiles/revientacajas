<script lang="ts">
	// La ficha del Escribano (P10, plan 4.7.2): un error del compilador, en llano. Primero qué dice y cómo se
	// arregla; el mensaje original va al final, plegado, con sus notas a lápiz. Si el mismo artículo sale en
	// varias líneas, la ficha es una sola, con todos sus mensajes.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { leido } from '#lib/estado/lecturas.ts';
	import Papel from '#lib/interfaz/Papel.svelte';
	import Retrato from '#lib/interfaz/Retrato.svelte';
	import type { ErrorRustc, FichaError } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { dondeSale } from './articulos.ts';
	import MensajeRustc from './MensajeRustc.svelte';

	interface Props {
		/** Uno o más, todos del mismo artículo. */
		errores: readonly ErrorRustc[];
		/** No la tiene un código sin ficha, ni un error de escritura, que no lleva código. */
		ficha?: FichaError;
		/** Quien juega ya había dicho que no compilaba. */
		acertado: boolean;
		/** El mensaje original sale desplegado. */
		desplegado: boolean;
		/** Se ha intentado arreglar, y sigue sin compilar. */
		todavia?: boolean;
	}

	let { errores, ficha, acertado, desplegado, todavia = false }: Props = $props();

	const articulo = $derived(errores[0]?.codigo ?? '');
	const donde = $derived(dondeSale(errores));
	/** El plan del Jefe solo dice qué error da su código: ahí no hay mensaje que enseñar. */
	const mensajes = $derived(errores.filter((e) => e.texto));
	const cita = $derived.by(() => {
		const regla = ficha?.articulo ?? 'así no sé leerlo.';
		return acertado
			? `Conforme: no compila, tal como usted dijo. ${regla}`
			: `Con su permiso: ${todavia ? 'todavía ' : ''}no compila. ${regla}`;
	});
	const seccion = $derived(juego.indice?.libro.find((s) => s.id === ficha?.libro));
	/** Los códigos tienen una explicación larga en la web de Rust; los errores de escritura, no. */
	const codigo = $derived(/^E\d{4}$/.test(articulo) ? articulo : undefined);

	let leida = false;
	/** El mensaje original, abierto: se apunta una vez por ficha. */
	function alAbrir(e: Event & { currentTarget: HTMLDetailsElement }) {
		if (leida || !e.currentTarget.open) return;
		leida = true;
		leido({ tipo: 'MensajeOriginal', codigo: articulo });
	}
</script>

<Papel
	conforme={acertado}
	sello={codigo ? `Artículo ${codigo}` : 'No compila'}
	etiqueta={codigo ? `Ficha del Escribano: artículo ${codigo}` : 'Ficha del Escribano'}
>
	<div class="dice">
		<Retrato quien="Escribano" gesto={acertado ? 'neutral' : 'serio'} tam={56} />
		<p><span class="quien">El Escribano</span><Texto texto={`«${cita}»`} /></p>
	</div>
	{#if donde}<p class="donde">{donde}</p>{/if}

	{#if ficha && ficha.arreglos.length > 0}
		<h3>Cómo se arregla</h3>
		<ol>
			{#each ficha.arreglos as arreglo, i (i)}
				<li>
					<Texto texto={arreglo.texto} />
					<span class="coste">Coste: <Texto texto={arreglo.coste} /></span>
				</li>
			{/each}
		</ol>
	{/if}

	{#if mensajes.length > 0}
		<details open={desplegado || ajustes.valores.mensajeRustc === 'desplegado'} ontoggle={alAbrir}>
			<summary>
				{mensajes.length > 1 ? 'Los mensajes originales' : 'El mensaje original'} de <code>rustc</code>, parte por parte
			</summary>
			<div class="mensajes">
				{#each mensajes as error, i (i)}
					<MensajeRustc {error} cual={mensajes.length > 1 ? i + 1 : undefined} />
				{/each}
			</div>
			<p class="tenue">
				{mensajes.length > 1 ? 'Estos mensajes son' : 'Este mensaje es'} de rustc 1.100. En otra versión puede cambiar alguna
				palabra.
			</p>
		</details>
	{/if}

	{#if seccion || codigo}
		<p class="enlaces">
			{#if seccion}
				<a href={seccion.es} rel="external">Leer en el Libro: {seccion.id}. {seccion.titulo}</a>
			{/if}
			{#if codigo}
				<a href="https://doc.rust-lang.org/error_codes/{codigo}.html" hreflang="en" rel="external"
					>Explicación larga de {codigo} (en inglés)</a
				>
			{/if}
		</p>
	{/if}
</Papel>

<style>
	.dice {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-3);
		/* Si no cabe al lado del sello, baja entera en vez de estrecharse. */
		min-width: min(100%, 18rem);
	}
	.dice p {
		min-width: 0;
		margin: 0;
	}
	.quien {
		display: block;
		font-family: var(--fuente-titulos);
		font-weight: 600;
		line-height: 1.3;
	}
	.donde {
		margin: var(--esp-3) 0 0;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding-left: 1.5rem;
	}
	.coste {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	details {
		margin-top: var(--esp-4);
	}
	summary {
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) 0;
		color: var(--laton);
		font-weight: 600;
		cursor: pointer;
	}
	.mensajes {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-3);
	}
	.tenue {
		margin: var(--esp-2) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.enlaces {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-2) var(--esp-5);
		margin: var(--esp-3) 0 0;
	}
</style>

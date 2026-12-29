<script lang="ts">
	// El resultado de probar una combinación (P09, plan 4.7.1). Siempre en el mismo orden: qué ha pasado, la
	// respuesta, por qué, por qué tentaba la que se eligió, lo que dice el Escribano, qué ha cambiado y qué se
	// puede hacer ahora.
	import { onMount, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { explorado, leido } from '#lib/estado/lecturas.ts';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Evento, Explicacion, Motor, Parte, Respuesta, VistaReto } from '#lib/nucleo/motor.ts';
	import Escribano from '#lib/personajes/Escribano.svelte';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { llevar } from '#lib/taller/llevar.ts';
	import { facilesDe } from '#lib/texto/facil.svelte.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import { porArticulo } from './articulos.ts';
	import ComoEstaHecho from './ComoEstaHecho.svelte';
	import Diferencias from './Diferencias.svelte';
	import EnPalabras, { seDice } from './EnPalabras.svelte';
	import FichaEscribano from './FichaEscribano.svelte';
	import NotaAlMargen from './NotaAlMargen.svelte';
	import { otrasOpciones } from './otras.ts';
	import ParteInspectora from './ParteInspectora.svelte';
	import { enElPlayground, programaDe } from './playground.ts';
	import type { Relato } from './relato.ts';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import { atajoDe, teclaDe } from './teclas.ts';
	import { cambiaElPrograma, conElCambio, loQuePasa, type VerLamina } from './tipos.ts';

	interface Props {
		reto: VistaReto;
		explicacion: Explicacion;
		/** `null`: «No lo sé todavía». */
		respuesta: Respuesta | null;
		relato: Relato;
		eventos?: readonly Evento[];
		/** El que ha corregido: sabe las fichas de los errores y por qué no eran las demás opciones. */
		motor: Motor;
		/** El mensaje de `rustc` sale desplegado. */
		desplegado?: boolean;
		/** Abre una lámina debajo de la mesa. */
		verLamina?: VerLamina;
		/** Los botones. */
		children?: Snippet;
	}

	let {
		reto,
		explicacion,
		respuesta,
		relato,
		eventos = [],
		motor,
		desplegado = false,
		verLamina,
		children
	}: Props = $props();

	const bien = $derived(relato.tono === 'bien');
	const dictamen = $derived(loQuePasa(reto.cuerpo, explicacion));
	const comparada = $derived(explicacion.diferencias.length > 0);
	const elPorque = $derived(facilesDe(reto.id)?.explicacion ?? explicacion.explicacion);
	/** Se ha escrito la salida: se compara línea a línea en vez de repetirla. */
	const solucion = $derived(explicacion.soluciones[0]);
	const programa = $derived(programaDe(reto, respuesta, solucion?.respuesta));
	/** Un error se arregla de varias maneras, y un programa se escribe de muchas: las demás que valen. */
	const seArregla = $derived(reto.cuerpo.tipo === 'Arreglar' || reto.cuerpo.tipo === 'EncontrarBug');
	const otras = $derived(
		seArregla || reto.cuerpo.tipo === 'Escribir' ? explicacion.soluciones.slice(1) : []
	);

	/** Lo que se dice de una parte. En una tabla, delante va el dato de su fila. */
	function loQueDice(parte: Parte | null, cual: number): string[] {
		if (!parte?.comentario) return [];
		const fila = reto.cuerpo.tipo === 'ElegirTipo' ? reto.cuerpo.filas[cual] : undefined;
		return [fila ? `**${fila.dato}:** ${parte.comentario}` : parte.comentario];
	}
	/** Lo que se le dice a quien ha fallado sobre lo que eligió. Dos partes pueden decir lo mismo. */
	const tentaba = $derived.by(() => {
		if (bien || !respuesta) return [];
		const partes = [...explicacion.partes, explicacion.conjunto];
		return [...new Set(partes.flatMap((p, i) => (p?.estado === 'Bien' ? [] : loQueDice(p, i))))];
	});
	/** Lo que se escribe no es una opción que tentara, y en una tabla se elige fila a fila. */
	const escrita = $derived(
		['Casillas', 'Zonas', 'Programa', 'Tipos', 'Bug', 'Brazos'].includes(respuesta?.tipo ?? '')
	);
	/** Al acertar, una respuesta válida pero mejorable lleva su nota. */
	const notas = $derived(
		bien ? explicacion.partes.flatMap((p, i) => (p.estado === 'BienConNota' ? loQueDice(p, i) : [])) : []
	);
	const equivocadas = $derived(otrasOpciones(motor, reto, respuesta));

	const llaves = $derived(
		eventos.flatMap((e) => {
			if (e.tipo !== 'LlaveCambia') return [];
			const llave = juego.indice?.conceptos.find((c) => c.id === e.concepto)?.llave;
			return llave ? [`Llave «${llave}»: ${textos.comoEstaLaLlave(e.talla, e.dientes)}.`] : [];
		})
	);
	const refuerzo = $derived(eventos.find((e) => e.tipo === 'RefuerzoOfrecido'));
	/** La del reto. Si no tiene, y Reme lo explica otra vez, la de su concepto. */
	const lamina = $derived(
		explicacion.guion ?? (refuerzo?.tipo === 'RefuerzoOfrecido' ? refuerzo.guion : null)
	);
	const tanteo = $derived(eventos.some((e) => e.tipo === 'TanteoDetectado'));

	/** Mirar las demás maneras, o por qué no eran las demás opciones, cuenta para una insignia. */
	const apuntadas = new Set<string>();
	function alAbrir(e: Event & { currentTarget: HTMLDetailsElement }, tipo: 'OtrosArreglos' | 'Distractor') {
		if (!e.currentTarget.open || apuntadas.has(tipo)) return;
		apuntadas.add(tipo);
		leido({ tipo, reto: reto.id });
	}

	/** El mensaje original de `rustc`: se enseña o se oculta con su atajo, y el foco va a donde se despliega. */
	let seccion: HTMLElement;
	function conElMensaje(e: KeyboardEvent) {
		if (e.repeat || atajoDe(e) !== 'mensaje') return;
		const plegables = [...seccion.querySelectorAll('details')].filter((d) =>
			d.querySelector('[data-mensaje-rustc]')
		);
		const abrir = plegables.some((d) => !d.open);
		for (const plegable of plegables) plegable.open = abrir;
		if (plegables.length === 0) return;
		e.preventDefault();
		plegables[0]?.querySelector('summary')?.focus();
	}

	/** «Probarlo en el taller»: allí espera en la práctica libre, y se vuelve a esta caja. */
	function alTaller() {
		if (!programa) return;
		llevar({ codigo: programa, titulo: reto.titulo, volver: page.url.pathname + page.url.search });
		void goto('/taller');
	}

	const ICONO = { bien: 'exito', mal: 'error', neutro: 'info' } as const;
	/** Lo que hace el Escribano con el papel. */
	const POSTURA = { bien: 'aprobando', mal: 'rechazando', neutro: 'leyendo' } as const;

	let titulo: HTMLElement;
	onMount(() => {
		titulo.focus();
		// El refuerzo de Reme se abre solo, menos en Maestro. Sin mover el foco: antes hay que leer el resultado.
		if (refuerzo?.tipo === 'RefuerzoOfrecido' && refuerzo.se_abre && lamina) void verLamina?.(lamina, false);
	});
</script>

<svelte:window onkeydown={conElMensaje} />

<section bind:this={seccion} class={['resultado', relato.tono]} aria-labelledby="titulo-resultado">
	<div class="cabecera">
		<div>
			<h2 id="titulo-resultado" bind:this={titulo} tabindex="-1">
				<Icono nombre={ICONO[relato.tono]} tam={28} />{relato.titulo}
			</h2>
			{#if relato.frases.length > 0}
				<p class="frases">
					{#each relato.frases as frase, i (i)}<Texto texto={`${frase} `} />{/each}
				</p>
			{/if}
		</div>
		<div class="escribano"><Escribano postura={POSTURA[relato.tono]} /></div>
	</div>
	{#if tanteo}
		<Bocadillo
			quien="Reme"
			gesto="preocupado"
			texto="Para un momento. Probar al tuntún sale más caro que decir “No lo sé todavía”, y no te deja nada."
			pequeno
		/>
	{/if}

	{#if comparada}
		<h3>La respuesta</h3>
		<Diferencias
			diferencias={explicacion.diferencias}
			elegida={'salidas' in reto.cuerpo && reto.cuerpo.salidas.length > 0}
		/>
	{:else if solucion && seDice(solucion.respuesta)}
		<h3>La respuesta</h3>
		<EnPalabras cuerpo={reto.cuerpo} fichas={reto.fichas} respuesta={solucion.respuesta} />
	{/if}
	{#if solucion?.comentario}<p><Texto texto={solucion.comentario} /></p>{/if}

	{#if elPorque}
		<h3>Por qué</h3>
		<div class="prosa"><Texto texto={elPorque} largo glosario /></div>
		<EnVozAlta texto={elPorque} que="el porqué" />
	{/if}

	{#each notas as nota (nota)}<p><Texto texto={nota} /></p>{/each}

	{#if otras.length > 0}
		<details ontoggle={(e) => alAbrir(e, 'OtrosArreglos')}>
			<summary>{seArregla ? 'Otros arreglos que valen' : 'Otras formas de escribirlo'}</summary>
			{#each otras as { respuesta: otra, comentario }, i (i)}
				<div class="otra">
					<EnPalabras cuerpo={reto.cuerpo} fichas={reto.fichas} respuesta={otra} />
					{#if comentario}<p><Texto texto={comentario} /></p>{/if}
				</div>
			{/each}
		</details>
	{/if}

	{#if tentaba.length > 0}
		<h3>{escrita ? 'Sobre tu respuesta' : 'Por qué tentaba tu opción'}</h3>
		{#each tentaba as comentario (comentario)}<p><Texto texto={comentario} /></p>{/each}
	{/if}

	{#if equivocadas.length > 0}
		<details ontoggle={(e) => alAbrir(e, 'Distractor')}>
			<summary>Por qué no eran las demás opciones</summary>
			{#each equivocadas as { opcion, porque }, i (i)}
				<div class="otra">
					{#if 'salida' in opcion}
						<SalidaTerminal
							salida={opcion.salida}
							mostrarEspacios={reto.cuerpo.tipo === 'PredecirSalida' && reto.cuerpo.mostrar_espacios}
						/>
					{:else}
						<strong><Texto texto={opcion.texto} /></strong>
					{/if}
					<p><Texto texto={porque} /></p>
				</div>
			{/each}
		</details>
	{/if}

	{#if reto.cuerpo.tipo === 'EncontrarBug' && dictamen && dictamen.tipo !== 'Compila'}
		<h3>Lo que pasa con tu cambio</h3>
	{/if}
	{#if dictamen?.tipo === 'NoCompila'}
		{#each porArticulo(dictamen.errores) as errores, i (i)}
			<FichaEscribano
				{errores}
				ficha={motor.ficha_de_error(errores[0]?.codigo ?? '')}
				acertado={bien && reto.cuerpo.tipo === 'Compila'}
				desplegado={desplegado && i === 0}
				todavia={reto.cuerpo.tipo === 'Arreglar' && !!conElCambio(explicacion)}
				conAtajo
			/>
		{/each}
	{:else if dictamen?.tipo === 'Panico'}
		<ParteInspectora linea={dictamen.linea} mensaje={dictamen.mensaje} />
	{:else if dictamen?.tipo === 'Compila' && cambiaElPrograma(reto.cuerpo) && !bien && respuesta}
		<p>
			Con {reto.cuerpo.tipo === 'CompletarMatch' ? 'esos patrones' : 'ese cambio'} compila, pero {reto.ensayo
				? 'cargo test dice'
				: 'imprime'} otra cosa:
		</p>
		<SalidaTerminal salida={{ texto: dictamen.salida }} />
	{:else if dictamen?.tipo === 'NoTermina'}
		<p>El programa compila, pero no termina nunca.</p>
	{/if}
	{#each porArticulo(explicacion.avisos) as avisos, i (i)}
		<NotaAlMargen {avisos} ficha={motor.ficha_de_error(avisos[0].codigo)} />
	{/each}

	{#if refuerzo?.tipo === 'RefuerzoOfrecido'}
		<div class="refuerzo">
			<Bocadillo quien="Reme" gesto="contento" texto="Mira, esto se ve mejor así." pequeno />
			{#if refuerzo.ejemplo}
				<CodigoLeible codigo={refuerzo.ejemplo.codigo} etiqueta="Ejemplo de Reme" />
				<SalidaTerminal salida={{ texto: refuerzo.ejemplo.salida, panico: false }} />
			{/if}
			<p>Cuando vuelva esta rueda, no podrá encender ninguna alarma.</p>
		</div>
	{/if}

	{#if llaves.length > 0}
		<h3>Qué ha cambiado</h3>
		{#each llaves as frase (frase)}<p>{frase}</p>{/each}
	{/if}

	{#if programa}
		{#if esEscritorio()}
			<p class="fuera">
				<button class="boton boton--secundario" onclick={alTaller}>
					<Icono nombre="lapiz" />Probarlo en el taller
				</button>
			</p>
		{/if}
		<p class="fuera">
			<a
				href={enElPlayground(programa)}
				target="_blank"
				rel="external noopener"
				onclick={() => explorado({ tipo: 'Playground', reto: reto.id })}
			>
				{respuesta?.tipo === 'Programa' ? 'Abrir tu programa' : 'Abrir'} en el Playground oficial<span class="solo-lector">
					(se abre en otra pestaña)</span
				></a
			>
			<span>Es del proyecto Rust, y compila de verdad. El código viaja en la dirección de la página.</span>
		</p>
	{/if}

	{#if ajustes.valores.comoEstaHecho}<ComoEstaHecho tipo={reto.cuerpo.tipo} />{/if}

	{#if children || lamina}
		<div class="botones">
			{#if lamina && verLamina}
				<!-- Tras un fallo, lo primero es verlo. -->
				<button
					class={['boton', bien ? 'boton--secundario' : 'boton--principal']}
					aria-keyshortcuts={teclaDe('lamina')}
					data-ver-lamina
					onclick={() => void verLamina(lamina)}
				>
					Ver la lámina paso a paso
				</button>
			{/if}
			{@render children?.()}
		</div>
	{/if}
	{#if relato.vuelve}<p class="vuelve">{relato.vuelve}</p>{/if}
</section>

<style>
	.resultado {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow:
			inset 0 4px 0 var(--color),
			var(--relieve-1);
		animation: aparecer var(--dur-base) var(--curva-salida);
		--color: var(--info);
	}
	.bien {
		--color: var(--exito);
	}
	.mal {
		--color: var(--error);
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	/* El Escribano, en la esquina: ocupa lo que ya ocupaban el titular y sus frases. */
	.cabecera {
		display: grid;
		grid-template-columns: minmax(0, 1fr) clamp(4rem, 16vw, 5.5rem);
		align-items: start;
		gap: var(--esp-3);
	}
	h2 {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		margin: 0;
		font-size: 1.5rem;
	}
	h2 :global(svg) {
		color: var(--color);
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-1);
		font-size: 1.125rem;
	}
	p {
		max-width: var(--medida);
		margin: var(--esp-1) 0 0;
	}
	.prosa {
		max-width: var(--medida);
	}
	.resultado > :global(.papel),
	.resultado > :global(.bocadillo),
	.refuerzo {
		margin-top: var(--esp-4);
	}
	.refuerzo {
		display: grid;
		gap: var(--esp-3);
	}
	details {
		margin-top: var(--esp-3);
	}
	summary {
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) 0;
		color: var(--laton);
		font-weight: 600;
		cursor: pointer;
	}
	.otra strong {
		white-space: pre-line;
	}
	.otra + .otra {
		margin-top: var(--esp-3);
		padding-top: var(--esp-3);
		border-top: 1px solid var(--borde);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-5);
	}
	.fuera .boton {
		margin-top: var(--esp-3);
	}
	.fuera a {
		display: inline-block;
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) 0;
	}
	.fuera span {
		color: var(--texto-tenue);
	}
	.vuelve {
		margin-top: var(--esp-3);
		color: var(--texto-tenue);
	}
</style>

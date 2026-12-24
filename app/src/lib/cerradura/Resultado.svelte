<script lang="ts">
	// El resultado de probar una combinación (P09, plan 4.7.1). Siempre en el mismo orden: qué ha pasado, la
	// respuesta, por qué, por qué tentaba la que se eligió, lo que dice el Escribano, qué ha cambiado y qué se
	// puede hacer ahora.
	import { onMount, type Snippet } from 'svelte';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type {
		Evento,
		Explicacion,
		FichaError,
		Respuesta,
		VistaReto
	} from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import Diferencias from './Diferencias.svelte';
	import EnPalabras, { seDice } from './EnPalabras.svelte';
	import FichaEscribano from './FichaEscribano.svelte';
	import type { Relato } from './relato.ts';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import { loQuePasa } from './tipos.ts';

	interface Props {
		reto: VistaReto;
		explicacion: Explicacion;
		/** `null`: «No lo sé todavía». */
		respuesta: Respuesta | null;
		relato: Relato;
		eventos?: readonly Evento[];
		ficha: (codigo: string) => FichaError | undefined;
		/** El mensaje de `rustc` sale desplegado. */
		desplegado?: boolean;
		/** Los botones. */
		children?: Snippet;
	}

	let {
		reto,
		explicacion,
		respuesta,
		relato,
		eventos = [],
		ficha,
		desplegado = false,
		children
	}: Props = $props();

	const bien = $derived(relato.tono === 'bien');
	const dictamen = $derived(loQuePasa(reto.cuerpo, explicacion));
	const comparada = $derived(explicacion.diferencias.length > 0);
	/** Se ha escrito la salida: se compara línea a línea en vez de repetirla. */
	const solucion = $derived(explicacion.soluciones[0]);
	/** Un error se arregla de varias maneras, y un programa se escribe de muchas: las demás que valen. */
	const otras = $derived(
		reto.cuerpo.tipo === 'Arreglar' || reto.cuerpo.tipo === 'Escribir'
			? explicacion.soluciones.slice(1)
			: []
	);

	/** Lo que se le dice a quien ha fallado sobre lo que eligió. Dos partes pueden decir lo mismo. */
	const tentaba = $derived.by(() => {
		if (bien || !respuesta) return [];
		const partes = [...explicacion.partes, explicacion.conjunto];
		const dicen = partes.flatMap((p) => (p?.comentario && p.estado !== 'Bien' ? [p.comentario] : []));
		return [...new Set(dicen)];
	});
	/** Lo que se escribe no es una opción que tentara. */
	const escrita = $derived(
		respuesta?.tipo === 'Casillas' || respuesta?.tipo === 'Zonas' || respuesta?.tipo === 'Programa'
	);
	/** Al acertar, una respuesta válida pero mejorable lleva su nota. */
	const notas = $derived(
		bien
			? explicacion.partes.flatMap((p) =>
					p.estado === 'BienConNota' && p.comentario ? [p.comentario] : []
				)
			: []
	);

	const llaves = $derived(
		eventos.flatMap((e) => {
			if (e.tipo !== 'LlaveCambia') return [];
			const llave = juego.indice?.conceptos.find((c) => c.id === e.concepto)?.llave;
			return llave ? [`Llave «${llave}»: ${textos.comoEstaLaLlave(e.talla, e.dientes)}.`] : [];
		})
	);
	const refuerzo = $derived(eventos.find((e) => e.tipo === 'RefuerzoOfrecido'));
	const tanteo = $derived(eventos.some((e) => e.tipo === 'TanteoDetectado'));

	let vistas = false;
	/** Mirar las demás maneras cuenta para una insignia. */
	function verOtras() {
		if (vistas || !juego.vista) return;
		vistas = true;
		void juego
			.jugar({ tipo: 'RegistrarLectura', lectura: { tipo: 'OtrosArreglos', reto: reto.id } })
			.catch(console.error);
	}

	const ICONO = { bien: 'exito', mal: 'error', neutro: 'info' } as const;

	let titulo: HTMLElement;
	onMount(() => titulo.focus());
</script>

<section class={['resultado', relato.tono]} aria-labelledby="titulo-resultado">
	<h2 id="titulo-resultado" bind:this={titulo} tabindex="-1">
		<Icono nombre={ICONO[relato.tono]} tam={28} />{relato.titulo}
	</h2>
	{#if relato.frases.length > 0}
		<p class="frases">
			{#each relato.frases as frase, i (i)}<Texto texto={`${frase} `} />{/each}
		</p>
	{/if}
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
		<EnPalabras cuerpo={reto.cuerpo} respuesta={solucion.respuesta} />
	{/if}
	{#if solucion?.comentario}<p><Texto texto={solucion.comentario} /></p>{/if}

	{#if explicacion.explicacion}
		<h3>Por qué</h3>
		<div class="prosa"><Texto texto={explicacion.explicacion} largo glosario /></div>
	{/if}

	{#each notas as nota (nota)}<p><Texto texto={nota} /></p>{/each}

	{#if otras.length > 0}
		<details ontoggle={(e) => e.currentTarget.open && verOtras()}>
			<summary>{reto.cuerpo.tipo === 'Arreglar' ? 'Otros arreglos que valen' : 'Otras formas de escribirlo'}</summary>
			{#each otras as { respuesta: otra, comentario }, i (i)}
				<div class="otra">
					<EnPalabras cuerpo={reto.cuerpo} respuesta={otra} />
					{#if comentario}<p><Texto texto={comentario} /></p>{/if}
				</div>
			{/each}
		</details>
	{/if}

	{#if tentaba.length > 0}
		<h3>{escrita ? 'Sobre tu respuesta' : 'Por qué tentaba tu opción'}</h3>
		{#each tentaba as comentario (comentario)}<p><Texto texto={comentario} /></p>{/each}
	{/if}

	{#if dictamen?.tipo === 'NoCompila'}
		{#each dictamen.errores as error, i (i)}
			<FichaEscribano
				{error}
				ficha={ficha(error.codigo)}
				acertado={bien && reto.cuerpo.tipo === 'Compila'}
				desplegado={desplegado && i === 0}
				todavia={reto.cuerpo.tipo === 'Arreglar' && !!respuesta}
			/>
		{/each}
	{:else if dictamen?.tipo === 'Panico'}
		<Bocadillo
			quien="Montero"
			gesto="serio"
			texto={`Compiló, pero se detuvo en la línea ${dictamen.linea}: \`${dictamen.mensaje}\`.`}
			pequeno
		/>
	{:else if dictamen?.tipo === 'Compila' && reto.cuerpo.tipo === 'Arreglar'}
		<p>Con ese cambio compila, pero imprime otra cosa:</p>
		<SalidaTerminal salida={{ texto: dictamen.salida }} />
	{:else if dictamen?.tipo === 'NoTermina'}
		<p>El programa compila, pero no termina nunca.</p>
	{/if}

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

	{#if children}<div class="botones">{@render children()}</div>{/if}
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
		max-width: 64ch;
		margin: var(--esp-1) 0 0;
	}
	.prosa {
		max-width: 64ch;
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
	.vuelve {
		margin-top: var(--esp-3);
		color: var(--texto-tenue);
	}
</style>

<script lang="ts">
	// El gran golpe: el juego le manda a la cerradura de quien juega un atraco entero, línea por línea, y compara cada
	// respuesta con la de la cerradura del Jefe. Si alguna es distinta salta la alarma, y aquí se ve el caso.
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Atraco } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { cuantos } from '#lib/textos.ts';
	import { comoAcabo } from './textos.ts';

	let { atraco }: { atraco: Atraco } = $props();

	/** Las que se enseñan, como mucho: un programa que no para puede escribir miles. */
	const CABEN = 100;

	const { respuestas, alarma, fin, errores } = $derived(atraco);
	const iguales = $derived(alarma ? alarma.turno - 1 : respuestas.length);
	const seCorto = $derived(fin.tipo !== 'termina' && fin.tipo !== 'codigo');
	const [secreto, tecleado] = $derived.by(() => {
		const entrada = alarma?.entrada ?? '';
		const corte = entrada.indexOf(' ');
		return corte < 0 ? [entrada, ''] : [entrada.slice(0, corte), entrada.slice(corte + 1)];
	});
</script>

<div class="atraco">
	<h2>El atraco</h2>
	{#if alarma}
		<p class="titular mal">
			<Icono nombre="campana" tam={22} /><span>
				<strong>Salta la alarma en el intento {alarma.turno}.</strong>
				{iguales === 0
					? 'Es el primero.'
					: `En ${iguales === 1 ? 'el anterior' : `los ${iguales} anteriores`}, tu cerradura contesta lo mismo que la del Jefe.`}
			</span>
		</p>
		<dl>
			<dt>El juego manda</dt>
			<dd>
				<code translate="no">{alarma.entrada}</code>
				<small>
					El secreto es <code translate="no">{secreto}</code>, y
					{#if tecleado}se ha tecleado <code translate="no">{tecleado}</code>{:else}no se ha tecleado nada{/if}.
				</small>
			</dd>
			<dt>Tu cerradura contesta</dt>
			<dd>{#if alarma.tuya}<code class="mal" translate="no">{alarma.tuya}</code>{:else}Nada.{/if}</dd>
			<dt>La del Jefe contesta</dt>
			<dd>
				<code class="bien" translate="no">{alarma.del_jefe}</code>
				{#if alarma.del_jefe.startsWith('ERROR ')}
					<small>El motivo lo escribe cada cual. Lo que cuenta es que empiece por <code>ERROR</code> y diga algo.</small>
				{/if}
			</dd>
		</dl>
	{:else}
		<p class="titular bien">
			<Icono nombre="exito" tam={22} /><span>
				<strong>No salta la alarma.</strong> En los {cuantos(iguales, 'intento', 'intentos')}, tu cerradura contesta lo
				mismo que la del Jefe.
			</span>
		</p>
	{/if}
	{#if seCorto}
		<p><Texto texto={comoAcabo(fin)} /></p>
	{/if}
	{#if errores}
		<p>Ha escrito esto por la salida de error:</p>
		<SalidaTerminal salida={{ texto: errores, panico: false }} />
	{/if}
	{#if respuestas.length > 0}
		<details>
			<summary>Ver lo que ha contestado tu cerradura: {cuantos(respuestas.length, 'línea', 'líneas')}</summary>
			<ol translate="no">
				{#each respuestas.slice(0, CABEN) as respuesta, i (i)}
					<li class={{ mal: alarma?.turno === i + 1 }}><code>{respuesta}</code></li>
				{/each}
			</ol>
			{#if respuestas.length > CABEN}<p>Y {respuestas.length - CABEN} más.</p>{/if}
		</details>
	{/if}
</div>

<style>
	.atraco {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-3);
		padding: var(--esp-4) var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	h2,
	p,
	dl,
	dd {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
	}
	.titular {
		display: flex;
		gap: var(--esp-2);
	}
	.titular > :global(svg) {
		flex: none;
		margin-top: 2px;
	}
	.titular.mal > :global(svg) {
		color: var(--error);
	}
	.titular.bien > :global(svg) {
		color: var(--exito);
	}
	dl {
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: var(--esp-2) var(--esp-4);
	}
	dt {
		color: var(--texto-tenue);
	}
	dd {
		overflow-wrap: anywhere;
	}
	code {
		white-space: pre-wrap;
	}
	dd > code {
		font-weight: 700;
	}
	code.mal {
		color: var(--error);
	}
	code.bien {
		color: var(--exito);
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		cursor: pointer;
	}
	ol {
		columns: 9rem;
		margin: 0;
		padding-left: 2.25rem;
	}
	ol li {
		overflow-wrap: anywhere;
	}
	ol .mal {
		color: var(--error);
		font-weight: 700;
	}
	@media (max-width: 599px) {
		dl {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
		}
		dd {
			margin-bottom: var(--esp-2);
		}
	}
</style>

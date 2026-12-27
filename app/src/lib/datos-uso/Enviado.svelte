<script lang="ts">
	// Lo que se ha enviado (P38, plan 4.11.8): la copia que guarda este equipo, sesión a sesión, en palabras y tal cual
	// salió. Desde aquí se descarga y se borra.
	import { untrack } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Lote } from '#lib/nucleo/generado/hechos.d.ts';
	import { cuando } from '#lib/partidas/textos.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import BorrarEnviado from './BorrarEnviado.svelte';
	import type { Enviada } from './cajon.ts';
	import { DE_TODOS, DEL_ENVIO, TODOS } from './campos.ts';
	import type { DatosDeUso } from './compartir.ts';
	import { enPalabras, type Nombres } from './frases.ts';
	import { usoDe } from './uso.svelte.ts';

	let { datos, borrarYa = false }: { datos: DatosDeUso; borrarYa?: boolean } = $props();

	const estado = $derived(usoDe(datos).estado);
	let enviadas = $state.raw<Enviada[]>();
	let abiertas = $state<Record<string, boolean>>({});
	let borrando = $state(false);

	const sesiones = $derived(
		(enviadas ?? []).map((e) => {
			const hechos = e.lotes.flatMap((lote) => (JSON.parse(lote) as Lote).hechos);
			return {
				...e,
				hechos,
				cuando: mayuscula(cuando(Date.parse(e.empieza))),
				minutos: Math.max(1, Math.round((hechos.at(-1)?.t ?? 0) / 60))
			};
		})
	);
	const porBorrar = $derived(sesiones.filter((s) => s.estado !== 'borrada' && s.lotes.length > 0));
	const perdidos = $derived(sesiones.reduce((n, s) => n + s.perdidos, 0));

	const insignias = $derived(juego.conColeccion ? juego.motor.estuche() : []);
	const nombres: Nombres = {
		caja: (id) => juego.vista?.cajas.find((c) => c.id === id)?.nombre,
		parada: (parada) => juego.vista?.paradas.find((p) => String(p.parada) === parada)?.nombre,
		insignia: (id) => insignias.find((i) => i.id === id)?.texto?.nombre
	};

	const mayuscula = (texto: string) => texto.charAt(0).toLocaleUpperCase('es') + texto.slice(1);

	const comoEsta = ({ estado, prueba }: Enviada): string => {
		if (estado === 'borrada') return 'Borrada';
		if (prueba) return 'Prueba: no se ha enviado';
		return estado === 'por_borrar' ? 'Se está borrando' : 'Enviada';
	};

	async function leer() {
		enviadas = await datos.enviado();
	}

	// Al entrar, y cada vez que sale un lote.
	$effect(() => {
		void estado;
		untrack(() => void leer());
	});

	// Quien viene de «Borrar también lo enviado» ya ha dicho a qué viene: solo falta confirmarlo.
	$effect(() => {
		if (enviadas && untrack(() => borrarYa && porBorrar.length > 0)) borrando = true;
	});
</script>

<p>
	Esta es la copia que guarda este equipo de todo lo que ha enviado esta partida en los últimos 180 días, tal cual
	salió.
</p>

<dl>
	<div>
		<dt>Compartir datos de uso</dt>
		<dd>{estado.comparte ? 'Sí' : 'No'}</dd>
	</div>
	{#if estado.comparte}
		<div>
			<dt>Pendiente de enviar</dt>
			<dd>{textos.cuantos(estado.pendientes, 'hecho', 'hechos')}</dd>
		</div>
	{/if}
</dl>
{#if estado.cerrada}<p>La recogida de datos de uso está cerrada. No se envía nada.</p>{/if}
{#if estado.comparte && estado.prueba}
	<p>Esta no es la web del juego: aquí los datos de uso son de prueba y no salen de este equipo.</p>
{:else if estado.pendientes > 0}
	<p>Se enviarán solos cuando haya conexión.</p>
{/if}
{#if perdidos > 0}
	<p>
		{textos.cuantos(perdidos, 'hecho rechazado', 'hechos rechazados')} por el servidor: no se volverán a enviar.
	</p>
{/if}

{#if enviadas && sesiones.length === 0}
	<p class="vacio">Todavía no se ha enviado nada desde esta partida.</p>
{:else if enviadas}
	<table>
		<caption>Sesiones enviadas</caption>
		<thead>
			<tr>
				<th scope="col">Empezó</th>
				<th scope="col">Duración</th>
				<th scope="col">Hechos</th>
				<th scope="col">Estado</th>
				<th scope="col"><span class="solo-lector">Detalle</span></th>
			</tr>
		</thead>
		{#each sesiones as s (s.sesion)}
			<tbody>
				<tr>
					<th scope="row">{s.cuando}</th>
					<td data-que="Duración">{s.minutos} min</td>
					<td data-que="Hechos">{textos.numero(s.hechos.length)}</td>
					<td data-que="Estado">{comoEsta(s)}</td>
					<td class="ver">
						<button
							class="boton boton--texto"
							aria-expanded={abiertas[s.sesion] === true}
							aria-controls="hechos-{s.sesion}"
							onclick={() => (abiertas[s.sesion] = !abiertas[s.sesion])}
						>
							{abiertas[s.sesion] ? 'Ocultar los hechos' : 'Ver los hechos'}
							<span class="solo-lector">de {s.cuando}</span>
						</button>
					</td>
				</tr>
				<tr class="detalle" id="hechos-{s.sesion}" hidden={!abiertas[s.sesion]}>
					<td colspan="5">
						{#if abiertas[s.sesion]}
							<ol>
								{#each s.hechos as hecho (hecho.n)}
									<li><span class="minuto">Minuto {Math.floor(hecho.t / 60)}</span> {enPalabras(hecho, nombres)}</li>
								{/each}
							</ol>
							<details>
								<summary>Ver el texto tal cual (como salió)</summary>
								<!-- Se desplaza por dentro: con el teclado hace falta poder entrar. -->
								<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
								<pre tabindex="0" role="region" aria-label="Texto enviado, {s.cuando}">{s.lotes.join('\n')}</pre>
							</details>
						{/if}
					</td>
				</tr>
			</tbody>
		{/each}
	</table>
{/if}

{#snippet lista(campos: [string, string][])}
	<dl class="campos">
		{#each campos as [campo, que] (campo)}
			<div>
				<dt><code translate="no">{campo}</code></dt>
				<dd><Texto texto={que} /></dd>
			</div>
		{/each}
	</dl>
{/snippet}

<details class="significado">
	<summary>Qué significa cada dato</summary>
	<h2>En cada envío</h2>
	{@render lista(Object.entries(DEL_ENVIO))}
	<h2>En todo lo que pasa</h2>
	{@render lista(Object.entries(DE_TODOS))}
	{#each TODOS as { tipo, cuando: momento, campos } (tipo)}
		<h2>{momento} <span class="tenue">(<code translate="no">{tipo}</code>)</span></h2>
		{@render lista(campos)}
	{/each}
</details>

<p class="tenue">
	Lo enviado se borra solo del servidor a los 180 días; sus copias de seguridad, 7 días después.
</p>

<div class="botones">
	{#if sesiones.length > 0}
		<button class="boton boton--secundario" onclick={() => void datos.descargarEnviado()}>
			<Icono nombre="descargar" />Descargar lo enviado
		</button>
	{/if}
	{#if porBorrar.length > 0}
		<button class="boton boton--secundario" onclick={() => (borrando = true)}>
			<Icono nombre="papelera" />Borrar lo enviado
		</button>
	{/if}
	<a href="/privacidad">Privacidad</a>
</div>

<BorrarEnviado bind:abierto={borrando} {datos} cuantas={porBorrar.length} alAcabar={leer} />

<style>
	p {
		max-width: 65ch;
		margin: 0;
	}
	dl {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-2) var(--esp-6);
		margin: 0;
	}
	dl div {
		display: flex;
		gap: var(--esp-2);
	}
	dt::after {
		content: ':';
	}
	dd {
		margin: 0;
		font-weight: 600;
	}
	.significado {
		max-width: 75ch;
	}
	h2 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1rem;
	}
	dl.campos {
		display: grid;
		gap: var(--esp-1);
	}
	.campos div {
		display: grid;
		grid-template-columns: minmax(0, 13rem) minmax(0, 1fr);
		gap: var(--esp-3);
	}
	.campos dd {
		font-weight: 400;
	}
	.campos dt::after {
		content: none;
	}
	.campos code {
		overflow-wrap: anywhere;
	}
	.vacio {
		padding: var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
	}
	.tenue {
		color: var(--texto-tenue);
	}
	table {
		width: 100%;
		border-collapse: collapse;
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	caption {
		padding-bottom: var(--esp-2);
		font-family: var(--fuente-titulos);
		font-weight: 700;
		font-size: 1.375rem;
		text-align: left;
	}
	th,
	td {
		padding: var(--esp-2) var(--esp-4);
		text-align: left;
	}
	thead th {
		color: var(--texto-tenue);
		font-weight: 600;
	}
	tbody {
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	.ver {
		text-align: right;
	}
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0 0 var(--esp-3);
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		grid-template-columns: 6rem minmax(0, 1fr);
		gap: var(--esp-3);
		max-width: none;
	}
	.minuto {
		color: var(--texto-tenue);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		font-weight: 600;
		cursor: pointer;
	}
	pre {
		max-height: 20rem;
		margin: 0;
		padding: var(--esp-3);
		overflow: auto;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		font-family: var(--fuente-codigo);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
	}
	.botones a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	/* En estrecho, cada sesión es una tarjeta con lo mismo dentro. */
	@media (max-width: 40rem) {
		table,
		tbody,
		tr,
		th[scope='row'],
		td {
			display: block;
		}
		thead {
			position: absolute;
			clip-path: inset(50%);
		}
		caption {
			display: block;
		}
		tr[hidden] {
			display: none;
		}
		tbody {
			padding: var(--esp-3) 0;
		}
		th,
		td {
			padding: var(--esp-1) var(--esp-4);
		}
		td[data-que]::before {
			content: attr(data-que) ': ';
			color: var(--texto-tenue);
		}
		.ver {
			padding-inline: var(--esp-1);
			text-align: left;
		}
		li,
		.campos div {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
		}
		.botones .boton {
			width: 100%;
		}
	}
</style>

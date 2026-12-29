<script lang="ts">
	// El llavero (P16, plan 4.9.1): una llave por concepto, colgadas de un aro por parada. La talla dice cuánto se
	// domina y el óxido, si toca repasarla. Es la puerta del repaso.
	import { page } from '$app/state';
	import { SvelteSet } from 'svelte/reactivity';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import AlLado from '#lib/expediente/AlLado.svelte';
	import * as llaves from '#lib/expediente/llaves.ts';
	import Marco from '#lib/expediente/Marco.svelte';
	import { atajoDe, teclaDe } from '#lib/cerradura/teclas.ts';
	import SuLamina from '#lib/cuaderno/SuLamina.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import Llave from '#lib/interfaz/Llave.svelte';
	import type { VistaLlave } from '#lib/nucleo/motor.ts';
	import { cuandoVuelve, paradaEnTexto } from '#lib/ronda/rondas.ts';
	import { dondeSeguir } from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import Aro from './Aro.svelte';

	let filtro = $state<llaves.Filtro>('todas');
	let enTabla = $state(false);
	// Se puede llegar con una ya elegida: `/llavero?llave=C05.2`.
	let elegida = $state(page.url.searchParams.get('llave') ?? undefined);

	const vista = $derived(juego.vista);
	const hoy = $derived(vista?.hoy.dia ?? 0);
	const todas = $derived.by(() => {
		void juego.vista;
		return juego.motor.llavero();
	});
	const pulidas = $derived(todas.filter(llaves.brilla).length);
	const piden = $derived(vista?.hoy.llaves_por_repasar ?? 0);
	const minutos = $derived(vista?.hoy.minutos_del_repaso ?? 0);
	const nuevas = $derived(todas.every((ll) => ll.talla === 'en_bruto'));
	const seguir = $derived(vista && dondeSeguir(vista));
	const llave = $derived(todas.find((ll) => ll.concepto === elegida));

	const actual = $derived(
		vista?.cajas.find((c) => ['AMedias', 'Disponible'].includes(c.acceso))?.parada
	);
	const aros = $derived(
		(juego.indice?.distritos ?? []).flatMap((d) => {
			const suyas = todas.filter((ll) => ll.parada === d.parada);
			const seVen = suyas.filter((ll) => llaves.pasa(ll, filtro, hoy));
			if (seVen.length === 0) return [];
			return {
				parada: d.parada,
				nombre: d.nombre,
				llaves: seVen,
				pulidas: suyas.filter(llaves.brilla).length,
				total: suyas.length,
				// Las que aún no se han tocado empiezan recogidas: sus llaves están todas en bruto.
				abierto: filtro !== 'todas' || d.parada === actual || suyas.some((ll) => ll.talla !== 'en_bruto')
			};
		})
	);

	/** Los que se han abierto: el dibujo del aro no se hace hasta que se va a ver. */
	const vistos = new SvelteSet<string>();

	/** Las flechas pasan de una llave a otra dentro de su aro. */
	function flechas(e: KeyboardEvent & { currentTarget: HTMLElement }) {
		const paso = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
		if (!paso) return;
		const suyas = [...e.currentTarget.querySelectorAll('button')];
		const i = suyas.indexOf(document.activeElement as HTMLButtonElement);
		if (i === -1) return;
		e.preventDefault();
		suyas[(i + paso + suyas.length) % suyas.length]?.focus();
	}

	function atajos(e: KeyboardEvent) {
		if (atajoDe(e) === 'tabla') enTabla = !enTabla;
	}

	const nombre = (ll: VistaLlave) => textos.sinMarcas(ll.nombre);
</script>

<svelte:window onkeydown={atajos} />

<Marco titulo="Llavero" actual="/llavero">
	<div class="cabeza">
		<p class="cuenta" {@attach consejo('llavero')}>
			{#if pulidas === todas.length}
				<strong>Llavero completo.</strong>
			{:else}
				<strong>{textos.cuantos(pulidas, 'llave pulida', 'llaves pulidas')} de {todas.length}.</strong>
			{/if}
			{#if piden > 0}
				{textos.frases(
					`${textos.llaves(piden)} ${piden === 1 ? 'pide' : 'piden'} repaso: unos ${textos.cuantos(minutos, 'minuto', 'minutos')}`
				)}
			{:else if !nuevas}
				Todas tus llaves brillan.
			{/if}
		</p>
		{#if piden > 0}
			<a class="boton boton--principal repasar" href="/repaso">Repasar ahora</a>
		{/if}
	</div>

	{#if nuevas}
		<div class="nuevas">
			<p>
				Tus llaves están todavía en bruto. Cada concepto que practiques irá tallando la suya.
			</p>
			{#if seguir}<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>{/if}
		</div>
	{/if}

	<div class="mandos">
		<fieldset class="teclas">
			<legend class="solo-lector">Mostrar</legend>
			{#each Object.entries(llaves.FILTROS) as [valor, rotulo] (valor)}
				<label>
					<input type="radio" name="filtro" value={valor} bind:group={filtro} />
					<span class="bola" aria-hidden="true"></span>{rotulo}
				</label>
			{/each}
		</fieldset>
		<button class="boton boton--texto" aria-keyshortcuts={teclaDe('tabla')} onclick={() => (enTabla = !enTabla)}>
			{enTabla ? 'Ver como llavero' : 'Ver como tabla'}
		</button>
	</div>

	{#if aros.length === 0}
		<p role="status">
			{filtro === 'repaso' ? 'Ninguna llave pide repaso.' : 'Ninguna llave está así ahora mismo.'}
		</p>
	{:else if enTabla}
		<!-- Se puede desplazar de lado, así que tiene que poder recibir el foco. -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="tabla" tabindex="0" role="region" aria-label="Las llaves en una tabla">
			<table>
				<thead>
					<tr>
						<th scope="col">Concepto</th>
						<th scope="col">Parada</th>
						<th scope="col">Talla</th>
						<th scope="col">Óxido</th>
						<th scope="col">Próximo repaso</th>
						<th scope="col">Aciertos limpios</th>
					</tr>
				</thead>
				<tbody>
					{#each aros as aro (aro.parada)}
						{#each aro.llaves as ll (ll.concepto)}
							<tr>
								<th scope="row"><Texto texto={ll.nombre} /></th>
								<td>{aro.nombre}</td>
								<td>{textos.comoEstaLaLlave(ll.talla, ll.dientes)}</td>
								<td>{ll.oxido === 'ninguno' ? 'sin óxido' : llaves.oxidoCorto(ll, hoy)}</td>
								<td>{ll.proximo_repaso === null ? 'sin fecha' : cuandoVuelve(ll.proximo_repaso, hoy)}</td>
								<td>{ll.tipos_limpios.map((t) => llaves.TIPOS[t]).join(', ') || 'ninguno'}</td>
							</tr>
						{/each}
					{/each}
				</tbody>
			</table>
		</div>
	{:else}
		<AlLado titulo={llave && nombre(llave)} alCerrar={() => (elegida = undefined)}>
			{#snippet lista()}
				{#each aros as aro (`${aro.parada} ${filtro}`)}
					<details
						open={aro.abierto}
						ontoggle={(e) => e.currentTarget.open && vistos.add(`${aro.parada}`)}
					>
						<summary>
							<h2>{aro.nombre}</h2>
							<span class="de">{textos.cuantos(aro.pulidas, 'pulida', 'pulidas')} de {aro.total}</span>
						</summary>
						<div class="manojo">
							{#if vistos.has(`${aro.parada}`)}
								<Aro
									anilla={puesto.anilla}
									llaves={aro.llaves}
									chapa={aro.parada === 'banco' ? '★' : `${aro.parada}`}
									{elegida}
									alElegir={(cual) => (elegida = cual)}
								/>
							{/if}
							<!-- Las flechas son un atajo más: con el tabulador también se llega a todas. -->
							<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
							<ul onkeydown={flechas}>
								{#each aro.llaves as ll (ll.concepto)}
									<li>
										<button
											aria-label="{nombre(ll)}: {llaves.enPocasPalabras(ll, hoy)}"
											aria-pressed={ll.concepto === elegida}
											onclick={() => (elegida = ll.concepto)}
										>
											<Llave
												talla={ll.talla}
												dientes={ll.dientes}
												oxido={ll.oxido}
												estuvoPulida={ll.pulida_el !== null}
												tam={24}
												muda
											/>
											<span>
												<strong><Texto texto={ll.nombre} /></strong>
												<span class="estado">{textos.comoEstaLaLlave(ll.talla, ll.dientes)}</span>
												{#if llaves.oxidoCorto(ll, hoy)}
													<span class="oxido">{llaves.oxidoCorto(ll, hoy)}</span>
												{/if}
											</span>
										</button>
									</li>
								{/each}
							</ul>
						</div>
					</details>
				{/each}
			{/snippet}

			{#snippet detalle()}
				{#if llave}
					<p class="placa">
						{textos.frases(paradaEnTexto(llave.parada))} En el llavero: «{llave.llave}».
					</p>
					<p>{textos.frases(...llaves.talla(llave, hoy))}</p>
					{#if llaves.oxido(llave, hoy)}<p>{textos.frases(llaves.oxido(llave, hoy))}</p>{/if}
					{#if llave.pulida_el !== null}
						<p>
							{llaves.brilla(llave) ? 'Pulida por primera vez' : 'Esta llave estuvo pulida'} el {llaves.diaYMes(
								llave.pulida_el
							)}.
						</p>
					{/if}
					{#if llave.historial.length > 0}
						<p>{textos.frases(llaves.limpios(llave))}</p>
						<h3>Sus últimas ruedas</h3>
						<ul class="historial">
							{#each llaves.historial(llave) as linea, i (i)}<li>{linea}</li>{/each}
						</ul>
					{/if}
					<div class="botones">
						{#if llaves.pideRepaso(llave, hoy)}
							<a class="boton boton--principal" href="/repaso?llave={llave.concepto}">Repasar esta llave</a>
						{/if}
						{#if llave.se_practica}
							<a class="boton boton--texto" href="/practica/{llave.concepto}">Practicar esta llave</a>
						{/if}
						{#if llave.talla !== 'en_bruto'}
							<SuLamina {llave} />
							<a class="boton boton--texto" href="/cuaderno/apuntes/{llave.concepto}">
								Ver el apunte del Cuaderno
							</a>
						{/if}
					</div>
				{/if}
			{/snippet}

			{#snippet vacio()}
				<p class="vacio">Elige una llave para ver cómo la llevas y qué le falta.</p>
			{/snippet}
		</AlLado>
	{/if}
</Marco>

<style>
	.cabeza,
	.mandos {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3);
	}
	.cuenta {
		margin: 0;
	}
	.mandos {
		margin: var(--esp-4) 0 var(--esp-5);
	}
	.nuevas {
		margin-top: var(--esp-4);
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
	}
	.nuevas p {
		margin: 0 0 var(--esp-4);
	}
	details {
		container-type: inline-size;
		margin-bottom: var(--esp-4);
		border-radius: var(--radio-puerta);
		box-shadow: inset 0 0 0 1px var(--borde);
	}
	summary {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 var(--esp-3);
		min-height: var(--zona-pulsable);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-puerta);
		cursor: pointer;
	}
	summary::before {
		content: '▸';
		color: var(--laton);
	}
	details[open] > summary::before {
		content: '▾';
	}
	summary::-webkit-details-marker {
		display: none;
	}
	h2 {
		margin: 0;
		font-size: 1.25rem;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-family: var(--fuente-texto);
		font-size: 1rem;
	}
	.de {
		color: var(--texto-tenue);
	}
	/* El aro, a un lado de sus llaves; si no cabe, encima. */
	.manojo {
		display: grid;
		gap: var(--esp-3);
		align-items: start;
		padding: 0 var(--esp-3) var(--esp-3);
	}
	@container (min-width: 34rem) {
		.manojo {
			grid-template-columns: 15rem minmax(0, 1fr);
		}
	}
	details ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 14rem), 1fr));
		gap: 4px var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	details button {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-2);
		width: 100%;
		height: 100%;
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) var(--esp-3);
		border: 0;
		border-radius: var(--radio-ficha);
		background: none;
		color: var(--texto);
		font: inherit;
		font-size: 1rem;
		line-height: 1.35;
		text-align: left;
		cursor: pointer;
	}
	details button:hover {
		background: var(--esmalte-alto);
	}
	details button[aria-pressed='true'] {
		border: var(--borde-elegido, 0);
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
	}
	.estado,
	.oxido {
		display: block;
		color: var(--texto-tenue);
	}
	.oxido {
		color: var(--texto);
		font-style: italic;
	}
	.placa,
	.vacio {
		color: var(--texto-tenue);
	}
	.historial {
		margin: 0;
		padding-left: 1.25em;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-2) var(--esp-3);
		margin-top: var(--esp-5);
	}
	.tabla {
		overflow-x: auto;
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 1rem;
		line-height: 1.4;
	}
	th,
	td {
		padding: var(--esp-2) var(--esp-3);
		border-bottom: 1px solid var(--borde);
		text-align: left;
		vertical-align: top;
	}
	thead th {
		color: var(--texto-tenue);
		white-space: nowrap;
	}
	tbody th {
		min-width: 14rem;
		font-weight: 600;
	}
	@media (max-width: 599px) {
		.repasar {
			position: fixed;
			z-index: 5;
			inset: auto var(--esp-3) max(var(--esp-3), var(--banda-sonido, 0px));
		}
		.mandos {
			margin-bottom: var(--esp-4);
		}
	}
</style>

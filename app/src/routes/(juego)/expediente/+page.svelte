<script lang="ts">
	// El expediente (P19, plan 4.9.4): cómo se va y qué se puede hacer para mejorar. Renglones con su cifra
	// escrita, sin compararse con nadie y sin rachas: aquí nada puede volver a cero.
	import { onMount } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Carne from '#lib/expediente/Carne.svelte';
	import Marco from '#lib/expediente/Marco.svelte';
	import {
		codigoReal,
		cuandoSeSabra,
		hayBastantes,
		lecturaDeErrores,
		parte,
		proporcion,
		tiempo,
		ZONAS
	} from '#lib/expediente/medidas.ts';
	import Rail from '#lib/expediente/Rail.svelte';
	import type { Cuenta, Parada } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { dondeSeguir } from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	const PESTILLOS = 15;
	/** Por debajo de esto, se propone un repaso de esa parada. */
	const FLOJO = 0.7;

	const vista = $derived(juego.vista);
	const cuentas = $derived.by(() => {
		void juego.vista;
		return juego.motor.expediente();
	});
	/** Las que ya van a la mesa de trabajo: una idea a revisar puede ser de una llave en bruto. */
	const sePractican = $derived.by(() => {
		void juego.vista;
		return juego.motor.llavero().flatMap((ll) => (ll.se_practica ? [ll.concepto] : []));
	});
	const seguir = $derived(vista && dondeSeguir(vista));
	const retirados = $derived(
		vista?.paradas.filter((p) => ['retirado', 'dorado'].includes(p.pestillo)).length ?? 0
	);
	const zona = $derived(
		vista?.paradas.findLast((p) => ['abierta', 'terminada', 'convalidada'].includes(p.estado))?.zona
	);
	/** Quedan paradas por llegar: el avance cuenta solo lo que hay. */
	const enObras = $derived(vista?.paradas.some((p) => p.estado === 'sin_servicio'));
	/** La que más cuesta, si alguna cuesta: una sola propuesta, no una lista de deberes. */
	const floja = $derived(
		cuentas.a_la_primera
			.filter((p) => hayBastantes(p.aciertos) && parte(p.aciertos) < FLOJO)
			.toSorted((a, b) => parte(a.aciertos) - parte(b.aciertos))[0]?.parada
	);

	/** Con pocas ruedas en cada parada no hay porcentajes, ni nada que proponer. */
	const falta = $derived(cuandoSeSabra(cuentas.a_la_primera));
	/** Lo escrito en el taller. En la web solo sale si se ha hecho en el escritorio, con la misma partida. */
	const escrito = $derived(codigoReal(cuentas.cajas_escritas, cuentas.encargos));

	const nombre = (parada: Parada) => juego.indice?.distritos.find((d) => d.parada === parada)?.nombre ?? '';
	const pistas = $derived(
		['estetoscopio', 'rayos X', 'chuleta'].map((cual, i) => {
			const cuenta: Cuenta = { cuantas: cuentas.con_pista[i] ?? 0, total: cuentas.ruedas_jugadas };
			return `${cual} en ${hayBastantes(cuenta) ? `el ${proporcion(cuenta)}` : proporcion(cuenta)}`;
		})
	);

	// Las ideas a revisar tienen su frase en el distrito, que se descarga aparte.
	onMount(async () => {
		for (const p of juego.vista?.paradas ?? []) {
			if (['abierta', 'terminada', 'convalidada'].includes(p.estado)) {
				await juego.cargarParada(p.parada, { todo: true }).catch(console.error);
			}
		}
	});
</script>

{#snippet medida(rotulo: string, cifra: string, cuenta?: Cuenta)}
	<div class="renglon">
		<dt>{rotulo}</dt>
		<dd>
			<span class="cifra">{cifra}</span>
			{#if cuenta}<Rail nombre={rotulo} parte={parte(cuenta)} texto={cifra} />{/if}
		</dd>
	</div>
{/snippet}

<Marco titulo="Tu expediente" actual="/expediente">
	{#if cuentas.ruedas_jugadas === 0 && cuentas.noches_trabajadas === 0 && cuentas.ruedas_historia.cuantas === 0}
		<p>Tu expediente está en blanco. Se rellena solo mientras juegas.</p>
		{#if seguir}<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>{/if}
	{:else}
		<Carne />

		<section aria-labelledby="t-golpe">
			<h2 id="t-golpe">El golpe</h2>
			<dl>
				{@render medida(
					'Llaves pulidas',
					`${cuentas.llaves_pulidas} de ${cuentas.llaves_abiertas} abiertas (${cuentas.llaves_total} en todo el juego)`,
					{ cuantas: cuentas.llaves_pulidas, total: cuentas.llaves_abiertas }
				)}
				{@render medida('Pestillos', `${retirados} de ${PESTILLOS}`, { cuantas: retirados, total: PESTILLOS })}
				{@render medida(
					'Avance del golpe',
					`${proporcion(cuentas.ruedas_historia)} de las ruedas obligatorias${enObras ? ' que ya se pueden jugar' : ''}`,
					cuentas.ruedas_historia
				)}
				{@render medida('Golpes del día', textos.numero(cuentas.golpes_del_dia))}
				{@render medida('Noches trabajadas', textos.numero(cuentas.noches_trabajadas))}
				{@render medida('Tiempo de juego', tiempo(cuentas.minutos))}
			</dl>
		</section>

		<section aria-labelledby="t-aciertos">
			<h2 id="t-aciertos">Acierto al primer intento</h2>
			{#if cuentas.a_la_primera.length === 0}
				<p>No has jugado ninguna rueda en los últimos 30 días.</p>
			{:else}
				<p class="nota">En los últimos 30 días.</p>
				<dl>
					{#each cuentas.a_la_primera as { parada, aciertos } (parada)}
						{@render medida(nombre(parada), proporcion(aciertos), aciertos)}
						{#if parada === floja}
							<p class="accion">
								Te está costando. <a href="/repaso?parada={parada}">Repasar {nombre(parada)}</a>
							</p>
						{/if}
					{/each}
				</dl>
			{/if}
			{#if falta}<p class="nota falta">{falta}</p>{/if}
		</section>

		<section aria-labelledby="t-aprendes">
			<h2 id="t-aprendes">Cómo aprendes</h2>
			<dl>
				{@render medida('Pistas', textos.minuscula(textos.lista(pistas)))}
				<div class="renglon">
					<dt>Lo que recuerdas tras una semana</dt>
					<dd>
						{#if cuentas.retencion.total === 0}
							Todavía no se sabe: se mide cuando repasas una llave que llevabas una semana sin ver.
						{:else}
							<span class="cifra">{proporcion(cuentas.retencion)}</span>
							{#if hayBastantes(cuentas.retencion_antes)}(hace un mes, {proporcion(cuentas.retencion_antes)}){/if}
							<Rail
								nombre="Lo que recuerdas tras una semana"
								parte={parte(cuentas.retencion)}
								texto={proporcion(cuentas.retencion)}
							/>
						{/if}
					</dd>
				</div>
				{#if cuentas.con_lo_se.total + cuentas.con_lo_dudo.total > 0}
					<div class="renglon">
						<dt>¿Sabes lo que sabes?</dt>
						<dd>
							{#if cuentas.con_lo_se.total > 0}
								Con «Lo sé» aciertas {hayBastantes(cuentas.con_lo_se) ? 'el ' : ''}{proporcion(cuentas.con_lo_se)}.
							{/if}
							{#if cuentas.con_lo_dudo.total > 0}
								Con «Lo dudo», {hayBastantes(cuentas.con_lo_dudo) ? 'el ' : ''}{proporcion(cuentas.con_lo_dudo)}.
							{/if}
						</dd>
					</div>
				{/if}
				<div class="renglon">
					<dt>Ideas a revisar</dt>
					<dd>
						{#if cuentas.ideas_a_revisar.length === 0}
							Ninguna ahora mismo.
						{:else}
							<ul>
								{#each cuentas.ideas_a_revisar as idea (idea.malentendido)}
									{#if idea.texto}
										<li>
											<Texto texto={idea.texto} /> ({textos.cuantos(idea.veces, 'vez', 'veces')})
											{#if idea.concepto && sePractican.includes(idea.concepto)}
												<a href="/practica/{idea.concepto}">
													{idea.contraste ? 'Ver el reto de contraste' : 'Practicar esa llave'}<span class="solo-lector"
														>: {textos.sinMarcas(idea.texto)}</span
													>
												</a>
											{/if}
										</li>
									{/if}
								{/each}
							</ul>
							<a href="/cuaderno/ideas">Ver las ideas en el Cuaderno</a>
						{/if}
					</dd>
				</div>
				{@render medida('Lectura de errores', lecturaDeErrores(cuentas.fichas_leidas, cuentas.arreglos_sin_pistas))}
				{#if zona}{@render medida('Ajuste de las cerraduras', ZONAS[zona])}{/if}
				{#if escrito}
					{@render medida('Código real', escrito)}
				{:else if esEscritorio()}
					<div class="renglon">
						<dt>Código real</dt>
						<dd><span>Todavía no has escrito ninguna caja entera. <a href="/taller">Ir al taller</a></span></dd>
					</div>
				{/if}
			</dl>
		</section>
	{/if}
</Marco>

<style>
	section {
		max-width: 60rem;
		margin-top: var(--esp-6);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	dl {
		margin: 0;
	}
	/* Un renglón de papel pautado: el nombre, la cifra y, si ayuda, su barra. */
	.renglon {
		display: grid;
		grid-template-columns: minmax(0, 17rem) minmax(0, 1fr);
		gap: 0 var(--esp-5);
		padding: var(--esp-3) 0;
		border-bottom: 1px solid color-mix(in oklab, var(--borde), transparent 55%);
	}
	dt {
		font-weight: 600;
	}
	dd {
		display: grid;
		gap: 6px;
		min-width: 0;
		margin: 0;
	}
	.cifra {
		font-variant-numeric: tabular-nums;
	}
	.nota {
		margin: 0;
		color: var(--texto-tenue);
	}
	.falta {
		margin-top: var(--esp-3);
	}
	.accion {
		margin: 0;
		padding: var(--esp-3) var(--esp-4);
		border-radius: 0 0 var(--radio-ficha) var(--radio-ficha);
		background: var(--esmalte-alto);
	}
	ul {
		margin: 0;
		padding-left: 1.25em;
	}
	@media (max-width: 599px) {
		.renglon {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>

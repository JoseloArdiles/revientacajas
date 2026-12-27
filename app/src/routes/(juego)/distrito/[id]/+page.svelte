<script lang="ts">
	// La ficha de un distrito (P06, plan 4.5.2). De arriba abajo: de qué va, qué toca hacer ahora, cómo van sus cajas y sus
	// llaves y, plegado, con qué practicar fuera del juego.
	//
	// Al llegar por primera vez sale su escena y, al terminarla, el plan del Jefe: la ficha se ve al volver.
	//
	// En el Banco Central es la pantalla del golpe del siglo (P30, plan 4.8.4), y sus cajas son las fases del proyecto final.
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Escenas from '#lib/escena/Escenas.svelte';
	import Escondida from '#lib/escena/Escondida.svelte';
	import Fondo from '#lib/escena/Fondo.svelte';
	import { salaQueToca } from '#lib/escena/salas.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Insignia from '#lib/expediente/Insignia.svelte';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import CajasDeLaParada from '#lib/resumen/CajasDeLaParada.svelte';
	import { insigniaDe, lasQueFaltan, libroDe, llavesDe } from '#lib/resumen/distrito.ts';
	import * as frases from '#lib/resumen/frases.ts';
	import { fueraDelJuego } from '#lib/resumen/fuera.ts';
	import LlavesDeLaParada from '#lib/resumen/LlavesDeLaParada.svelte';
	import ParaPracticar from '#lib/resumen/ParaPracticar.svelte';
	import {
		dondeSeguir,
		rutaDelMontaje,
		rutaDelPlan,
		rutaDeParada,
		rutaDeRueda,
		rutaParaEscribir
	} from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	let { data }: { data: { parada: Parada } } = $props();

	const vista = $derived(juego.vista);
	const parada = $derived(vista?.paradas.find((p) => p.parada === data.parada));
	const nombre = $derived(parada?.nombre ?? '');
	const enElBanco = $derived(data.parada === 'banco');
	const cajas = $derived(vista?.cajas.filter((c) => c.parada === data.parada) ?? []);
	const obligatorias = $derived(cajas.filter((c) => !frases.esOpcional(c)));
	const siguiente = $derived(frases.laQueToca(cajas));
	const nueva = $derived(!cajas.some((c) => c.acceso === 'Abierta' || c.acceso === 'AMedias'));
	const terminada = $derived(parada?.estado === 'terminada');
	const distrito = $derived(juego.indice?.distritos.find((d) => d.parada === data.parada));
	const conPlan = $derived(!!distrito && !!juego.motor.plan_del_jefe(distrito.id));
	/** Se empieza por el plan. Si una parada no lo tiene, por su primera caja. */
	const empezar = $derived(conPlan || !siguiente ? rutaDelPlan(data.parada) : rutaDeRueda(siguiente));
	/** La caja que se puede escribir entera en el taller, si ya se ha llegado a ella. */
	const deEscribir = $derived(
		esEscritorio() ? cajas.findLast((c) => c.reto_de_escribir && c.acceso !== 'Bloqueada') : undefined
	);
	const piden = $derived(parada?.llaves_por_repasar ?? 0);
	const seJuega = $derived(parada && !['sin_servicio', 'bloqueada'].includes(parada.estado));
	/** Los distritos a los que aún les falta retirar su pestillo: hasta entonces, el Banco Central no se abre. */
	const faltan = $derived(enElBanco && vista ? textos.sinRetirar(vista) : []);

	const tema = $derived(fueraDelJuego(data.parada)?.tema);
	const libro = $derived(libroDe(data.parada));
	const insignia = $derived(vista && insigniaDe(data.parada));
	const toca = $derived(parada && frases.loQueTocaEn(parada, cajas));
	const pulidas = $derived.by(() => {
		if (!vista || !terminada || parada?.pestillo === 'ninguno') return undefined;
		const llaves = llavesDe(data.parada);
		return { de: llaves.length, van: llaves.filter((ll) => ll.pulida_el !== null).length };
	});
	/** Con la parada terminada, por dónde sigue la historia. Una caja opcional de otra parada no es por donde se va. */
	const seguir = $derived(
		vista && terminada
			? dondeSeguir({ ...vista, cajas: vista.cajas.filter((c) => !frases.esOpcional(c)) })
			: undefined
	);

	/** Bloqueada: lo que hay que terminar antes, y adónde se puede ir ya. */
	const antes = $derived(vista && parada ? lasQueFaltan(data.parada, vista.paradas) : []);
	const irAntes = $derived(
		antes.find((p) => p.estado === 'abierta') ?? vista?.paradas.find((p) => p.estado === 'abierta')
	);

	// Se acaba de llegar y se ha visto la escena: lo que toca es el plan.
	const pendiente = $derived(juego.escenaPendiente(data.parada));
	let veniaDeEscena = false;
	$effect(() => {
		if (pendiente) veniaDeEscena = true;
		else if (veniaDeEscena) {
			veniaDeEscena = false;
			if (untrack(() => nueva && conPlan)) void goto(rutaDelPlan(data.parada), { replace: true });
		}
	});
</script>

<svelte:head><title>{nombre}. Revientacajas</title></svelte:head>

<Barra titulo={nombre} detalle={textos.detalleDeParada(data.parada)} monedas={vista?.monedas}>
	<a class="boton boton--secundario" href="/plano"><Icono nombre="plano" />Volver al plano</a>
</Barra>

<main id="contenido">
	<div class="vista"><Fondo parada={data.parada} sala={salaQueToca(obligatorias)} franja /></div>

	{#if tema}
		<p class="tema">
			<strong><Texto texto={tema} />.</strong>
			{#if libro.length > 0}
				En el Libro:
				{#each libro as seccion, i (seccion.id)}{#if i > 0}{i === libro.length - 1 ? ' y ' : ', '}{/if}<a
						href={seccion.es}
						target="_blank"
						rel="external noopener"
						>{seccion.id}<span class={{ 'solo-lector': libro.length > 1 }}>{' ' + seccion.titulo}</span><span
							class="solo-lector">{' (se abre en otra pestaña)'}</span
						></a
					>{/each}.
			{/if}
		</p>
	{/if}

	{#if page.url.searchParams.get('aviso') === 'bloqueada' && (seJuega || !enElBanco)}
		<p class="aviso" role="status">
			<Icono nombre="candado" />Esa {enElBanco ? 'fase' : 'caja'} se abre después: van en orden, y cada una abre la
			siguiente.
		</p>
	{/if}

	{#if parada?.estado === 'sin_servicio'}
		<p>
			Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión. Mientras tanto, puedes leer qué
			se aprende en esta parada.
		</p>
	{:else if parada?.estado === 'bloqueada' && enElBanco}
		<div class="aviso">
			<Icono nombre="candado" />
			<div>
				<p><strong>{textos.comoSeAbreElBanco(faltan.length)}.</strong></p>
				<p>
					{faltan.length === 1 ? 'Falta el' : 'Faltan los'} de {textos.lista(faltan.map((p) => p.nombre))}.
					{#if faltan.some((p) => p.estado === 'convalidada')}
						Convalidar una parada no retira su pestillo: hay que terminarla.
					{/if}
				</p>
			</div>
		</div>
	{:else if parada?.estado === 'bloqueada'}
		<div class="aviso">
			<Icono nombre="candado" />
			<p>
				<strong>
					Se abre al terminar {antes.length > 0 ? textos.lista(antes.map((p) => p.nombre)) : 'la anterior'}.
				</strong>
				Mientras tanto, puedes leer qué se aprende.
			</p>
			{#if irAntes}
				<a class="boton boton--principal" href={rutaDeParada(irAntes.parada)}>Ir a {irAntes.nombre}</a>
			{/if}
		</div>
	{/if}

	<div class={['columnas', { sola: !seJuega }]}>
		{#if seJuega && toca && parada}
			<div class="izquierda">
				<section class="toca" aria-labelledby="titulo-toca">
					<div class="con-insignia">
						<div>
							<h2 id="titulo-toca">{toca.titulo}</h2>
							{#if toca.detalle}<p>{toca.detalle}</p>{/if}
							{#if pulidas}<p>{frases.paraDorarlo(parada.pestillo, pulidas.van, pulidas.de)}</p>{/if}
						</div>
						{#if insignia?.texto}
							<a class="insignia" href="/insignias?ver={insignia.id}">
								<Insignia {insignia} tam={56} />
								<span class="pie">
									<span class="solo-lector">{insignia.conseguida ? 'Ver su insignia:' : 'Ver cómo se consigue su insignia:'}</span>
									{insignia.texto.nombre}
								</span>
							</a>
						{/if}
					</div>
					<div class="botones">
						{#if nueva && parada.estado === 'abierta'}
							<a class="boton boton--principal" href={empezar}>
								Empezar {enElBanco ? 'el golpe del siglo' : nombre}
							</a>
						{:else if terminada}
							{#if seguir}
								<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>
							{/if}
							{#if siguiente}
								<a class="boton boton--secundario" href={rutaDeRueda(siguiente)}>
									Abrir la {textos.minuscula(textos.cualCaja(siguiente))}
								</a>
							{/if}
						{:else if siguiente}
							<a class="boton boton--principal" href={rutaDeRueda(siguiente)}>
								{#if enElBanco}
									Seguir con la {textos.minuscula(textos.cualCaja(siguiente))}
								{:else if siguiente.clase === 'Distrito'}
									{siguiente.acceso === 'AMedias' ? 'Seguir con' : 'Empezar'} la caja del distrito
								{:else}
									Seguir en {nombre}
								{/if}
							</a>
						{/if}
						{#if conPlan && !(nueva && parada.estado === 'abierta')}
							<a class="boton boton--secundario" href={rutaDelPlan(data.parada)}>Leer el plan del Jefe</a>
						{/if}
						{#if piden > 0}
							<a class="boton boton--secundario" href="/repaso?parada={data.parada}">Repasar aquí</a>
						{/if}
					</div>
					{#if !pendiente}<Escondida parada={data.parada} />{/if}
					{#if parada.revision_del_jefe && siguiente?.clase === 'Distrito'}
						<div class="oferta">
							<p>El Jefe quiere repasar tus llaves flojas antes del golpe, sin alarmas. Tú decides.</p>
							<a class="boton boton--secundario" href="{rutaDeParada(data.parada)}/revision">
								Hacer la revisión del Jefe
							</a>
						</div>
					{/if}
					{#if deEscribir}
						<div class="oferta">
							<p>
								{enElBanco ? 'Esta fase, ' : ''}«{deEscribir.nombre}»{enElBanco ? ',' : ''} se puede escribir entera: el taller la compila con tu Rust y la pone a
								prueba. {deEscribir.escrita
									? 'Ya la escribiste: puedes volver a tu código cuando quieras.'
									: 'También se puede montar por piezas, y abre lo mismo.'}
							</p>
							<div class="dos">
								<a class="boton boton--secundario" href={rutaParaEscribir(deEscribir)}
									>{deEscribir.escrita ? 'Volver a tu código' : 'Escribirla en el taller'}</a
								>
								{#if deEscribir.acceso === 'Disponible'}
									<a class="boton boton--secundario" href={rutaDelMontaje(deEscribir)}>Montarla por piezas</a>
								{/if}
							</div>
						</div>
					{/if}
					{#if parada.prueba_de_acceso && nueva}
						<div class="oferta">
							<p>
								<strong>¿Ya sabes de esto? Haz la prueba de acceso.</strong> 8 ruedas sin pistas ni alarmas. Con
								7 aciertos, la parada queda convalidada y se abre la siguiente. El pestillo sigue pidiendo su
								caja del distrito.
							</p>
							<a class="boton boton--secundario" href="{rutaDeParada(data.parada)}/prueba">
								Hacer la prueba de acceso
							</a>
						</div>
					{/if}
					{#if parada.examen_de_acceso}
						<div class="oferta">
							<p>
								<strong>Vas muy bien: tienes un examen de acceso.</strong> 5 ruedas difíciles. Si abres 4, pasas
								directo a la caja del distrito. Si no, sigues donde estabas: no pierdes nada.
							</p>
							<a class="boton boton--secundario" href="{rutaDeParada(data.parada)}/examen">
								Hacer el examen de acceso
							</a>
						</div>
					{/if}
				</section>
				<CajasDeLaParada {cajas} />
			</div>
		{/if}

		<div class="derecha">
			<LlavesDeLaParada parada={data.parada} />
			{#if seJuega}
				<details class="fuera">
					<summary>Para practicar fuera del juego</summary>
					<ParaPracticar parada={data.parada} {libro} />
				</details>
			{/if}
		</div>
	</div>
</main>

<Escenas parada={data.parada} alVer={({ cuando }) => cuando.tipo === 'Epilogo' && void goto('/creditos')} />

<style>
	main {
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.vista {
		overflow: hidden;
		height: clamp(6rem, 18vh, 11rem);
		margin-bottom: var(--esp-4);
		border: 1px solid var(--borde);
		border-bottom: 3px solid var(--laton);
		border-radius: var(--radio-ficha);
	}
	:global(:root[data-fondos='sencillos']) .vista {
		display: none;
	}
	.tema {
		max-width: none;
		margin: 0 0 var(--esp-5);
		font-size: 1.1875rem;
	}
	.columnas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 24rem), 1fr));
		gap: var(--esp-6);
		align-items: start;
	}
	.sola {
		grid-template-columns: minmax(0, 44rem);
	}
	.izquierda,
	.derecha {
		display: grid;
		gap: var(--esp-6);
		min-width: 0;
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.5rem;
		line-height: 1.25;
	}
	/* Lo que toca hacer, en su chapa: es lo primero que se busca. */
	.toca {
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-top: 4px solid var(--laton);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.toca p {
		margin: 0 0 var(--esp-2);
	}
	.con-insignia {
		display: flex;
		gap: var(--esp-4);
		justify-content: space-between;
	}
	.con-insignia > div {
		min-width: 0;
	}
	.insignia {
		flex: none;
		display: grid;
		justify-items: center;
		gap: var(--esp-1);
		width: 7rem;
		color: var(--texto-tenue);
		font-size: 0.9375rem;
		line-height: 1.25;
		text-align: center;
		hyphens: manual;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-3);
	}
	.toca .boton--secundario {
		background: var(--esmalte);
	}
	.oferta {
		margin-top: var(--esp-5);
		padding-top: var(--esp-4);
		border-top: 1px solid var(--borde);
	}
	.toca .oferta p {
		margin: 0 0 var(--esp-3);
	}
	.dos {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	.fuera {
		padding: 0 var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
	}
	.fuera[open] {
		padding-bottom: var(--esp-4);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		font-weight: 600;
		cursor: pointer;
	}
	.aviso p {
		flex: 1 1 16rem;
		margin: 0;
	}
	.aviso > :global(svg) {
		flex: none;
	}
	.aviso {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
		margin: 0 0 var(--esp-5);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--aviso-fondo);
	}
	.aviso > div {
		flex: 1 1 16rem;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.toca {
			padding: var(--esp-3) var(--esp-4) var(--esp-4);
		}
		.insignia {
			width: 5.5rem;
		}
	}
</style>

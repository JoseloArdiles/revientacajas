<script lang="ts" module>
	import type { VistaResumen } from '#lib/nucleo/motor.ts';

	/** Lo que queda de una ronda al terminarla. La práctica no tiene botín: solo se cuentan sus ruedas. */
	export interface Hecha {
		resumen?: VistaResumen;
		total: number;
		aciertos?: number;
		/** El último sello pegado en el álbum. */
		sello?: number;
	}
</script>

<script lang="ts">
	// El resumen de una ronda (4.8.3 y 4.6.5): qué llaves se han quitado el óxido y cuándo vuelven. Las noches
	// trabajadas y los golpes del día son totales que nunca bajan: aquí no hay rachas (canon K36).
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { Asunto } from '#lib/nucleo/motor.ts';
	import LlavesTrabajadas from '#lib/resumen/LlavesTrabajadas.svelte';
	import LoGanado from '#lib/resumen/LoGanado.svelte';
	import { dondeSeguir, rutaDeParada, rutaDeRueda } from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	let { asunto, hecha }: { asunto: Asunto; hecha: Hecha } = $props();

	const vista = $derived(juego.vista);
	const seguir = $derived(vista && dondeSeguir(vista));
	const resumen = $derived(hecha.resumen);
	const expediente = $derived.by(() => {
		void vista;
		return juego.motor.expediente();
	});
	const parada = $derived(
		'parada' in asunto ? vista?.paradas.find((p) => p.parada === asunto.parada) : undefined
	);
	/** La caja del distrito: es adonde llevan la revisión del Jefe y las pruebas de acceso. */
	const delDistrito = $derived(
		parada &&
			vista?.cajas.find(
				(c) => c.parada === parada.parada && c.clase === 'Distrito' && c.acceso !== 'Bloqueada'
			)
	);
	const deAcceso = $derived(asunto.tipo === 'PruebaDeAcceso' || asunto.tipo === 'ExamenDeAcceso');
	/** Se admite un fallo. */
	const aprobado = $derived(deAcceso && !!resumen && resumen.a_la_primera + 1 >= hecha.total);
	const practicada = $derived(
		asunto.tipo === 'Practica'
			? juego.indice?.conceptos.find((c) => c.id === asunto.concepto)?.nombre
			: undefined
	);
	const botin = $derived(resumen ? resumen.cobro.bolsa + resumen.cobro.prima : 0);
</script>

<header><Placa titulo={textos.RONDAS_TERMINADAS[asunto.tipo]} detalle={parada?.nombre} /></header>

<main id="contenido">
	<div class="columnas">
		<section aria-labelledby="titulo-cuentas">
			<h2 id="titulo-cuentas">{botin > 0 ? 'Lo que te llevas' : 'Cómo ha ido'}</h2>
			{#if botin > 0 && resumen}
				<p class="cifra"><Icono nombre="moneda" />Botín: {textos.monedas(botin)}</p>
				{#if resumen.cobro.prima > 0 && resumen.cobro.bolsa > 0}
					<p class="tenue">
						{textos.numero(resumen.cobro.bolsa)} de las ruedas y {textos.numero(resumen.cobro.prima)} por
						terminar.
					</p>
				{/if}
			{/if}

			{#if asunto.tipo === 'Practica'}
				<p>
					Has practicado {textos.ruedas(hecha.total)} de <strong
						><Texto texto={practicada ?? asunto.concepto} /></strong
					>. A la primera: {hecha.aciertos}.
				</p>
			{:else if resumen}
				<p>Ruedas: {resumen.aciertos} de {hecha.total}. A la primera: {resumen.a_la_primera}.</p>
			{/if}

			{#if asunto.tipo === 'GolpeDelDia'}
				{#if hecha.sello !== undefined}
					<p class="sello"><Icono nombre="insignia" />{textos.sello(hecha.sello)}, pegado en tu álbum.</p>
				{/if}
				<p>Golpes del día: {textos.numero(expediente.golpes_del_dia)}.</p>
				<p class="tenue">El de mañana estará a partir de las 4:00.</p>
			{:else if asunto.tipo === 'Repaso' || asunto.tipo === 'PuestaAlDia'}
				<p>Noches trabajadas: {textos.numero(expediente.noches_trabajadas)}.</p>
			{:else if deAcceso}
				<p>
					{#if aprobado}
						<strong>Aprobado.</strong>
						{asunto.tipo === 'PruebaDeAcceso'
							? 'La parada queda convalidada y se abre la siguiente. El pestillo sigue pidiendo su caja del distrito.'
							: 'Pasas directo a la caja del distrito.'}
					{:else}
						Esta vez no. Sigues donde estabas: no pierdes nada, y mañana puedes volver a intentarlo.
					{/if}
				</p>
			{/if}
			<LoGanado oficio={resumen?.oficio} />
		</section>

		<LlavesTrabajadas llaves={resumen?.llaves ?? []} />
	</div>

	<div class="botones">
		{#if delDistrito && (asunto.tipo === 'Revision' || aprobado)}
			<a class="boton boton--principal" href={rutaDeRueda(delDistrito)}>Ir a la caja del distrito</a>
		{:else if parada}
			<a class="boton boton--principal" href={rutaDeParada(parada.parada)}>Volver a {parada.nombre}</a>
		{:else if seguir}
			<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>
		{/if}
		<a class="boton boton--secundario" href="/llavero"><Icono nombre="llavero" />Ver el llavero</a>
		<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
	</div>
</main>

<style>
	header {
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.columnas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
		gap: var(--esp-6);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	.cifra,
	.sello {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		color: var(--laton);
		font-weight: 600;
	}
	.cifra {
		font-family: var(--fuente-titulos);
		font-size: 1.375rem;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-6);
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>

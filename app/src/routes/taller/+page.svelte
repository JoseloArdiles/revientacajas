<script lang="ts">
	// El taller (P25, plan 4.10.5): escribir Rust y compilarlo con el Rust del equipo, sin ningún reto, y las 14
	// etapas del juego de terminal, para ejecutarlas y cambiarlas en una copia. Se entra también sin partida.
	import { onMount } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { VistaCaja } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { rutaParaEscribir } from '#lib/rutas.ts';
	import {
		etapasDelTaller,
		LIBRE,
		probarPrograma,
		probarPruebasPropias,
		type Etapa
	} from '#lib/taller.ts';
	import { PRINCIPAL } from '#lib/taller/diagnosticos.ts';
	import { hechosPorEtapa } from '#lib/taller/encargos.ts';
	import { mensaje, taller } from '#lib/taller/estado.svelte.ts';
	import Indicador from '#lib/taller/Indicador.svelte';
	import { recoger, type Llevado } from '#lib/taller/llevar.ts';
	import Programa from '#lib/taller/Programa.svelte';
	import SoloEscritorio from '#lib/taller/SoloEscritorio.svelte';
	import { Trabajo } from '#lib/taller/trabajo.svelte.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { cualCaja, cuantos, minuscula } from '#lib/textos.ts';

	const PRIMERO = 'fn main() {\n    let ciudad = "Herrumbre";\n    println!("Hola, {ciudad}");\n}\n';

	const escritorio = esEscritorio();
	const trabajo = new Trabajo(LIBRE, [{ ruta: PRINCIPAL, codigo: PRIMERO }]);

	let abierto = $state(false);
	/** El programa de una rueda, si se viene de «Probarlo en el taller». */
	let llevado = $state.raw<Llevado>();
	let preguntando = $state(false);
	let etapas = $state.raw<readonly Etapa[]>([]);
	const encargos = $derived(juego.abierta && etapas.length > 0 ? hechosPorEtapa(juego.motor.exportar()) : undefined);
	/** «Con pruebas. 2 encargos hechos» */
	function deEtapa({ id, con_pruebas }: Etapa): string {
		const hechos = encargos?.get(id);
		return [con_pruebas && 'Con pruebas', hechos && cuantos(hechos, 'encargo hecho', 'encargos hechos')]
			.filter(Boolean)
			.join('. ');
	}

	/** Las cajas del distrito y las fases del Banco Central que se pueden escribir enteras, abiertas o no. */
	const cajas = $derived(
		juego.vista?.cajas.filter((c) => c.reto_de_escribir && c.acceso !== 'Bloqueada') ?? []
	);
	function donde(caja: VistaCaja): string {
		const parada = juego.vista?.paradas.find((p) => p.parada === caja.parada)?.nombre ?? '';
		return caja.parada === 'banco' ? `${parada}, ${minuscula(cualCaja(caja))}` : parada;
	}

	async function ponerElDeLaRueda() {
		preguntando = false;
		if (!llevado) return;
		await trabajo.cambiarPiezas(
			[{ ruta: PRINCIPAL, codigo: llevado.codigo }],
			`Es el programa de «${llevado.titulo}». Cambia lo que quieras: a la rueda no le pasa nada.`
		);
	}

	onMount(async () => {
		if (!escritorio) return;
		llevado = recoger();
		void juego.seguir().catch(console.error);
		etapasDelTaller().then(
			(todas) => (etapas = todas),
			(e) => (trabajo.problema = mensaje(e))
		);
		// Si se acaba de preparar en otra ventana, aquí se nota: se mira cada vez que se entra.
		await taller.mirar();
		await trabajo.abrir();
		if (llevado && trabajo.archivo?.codigo !== llevado.codigo) {
			// Lo que ya hubiera escrito es suyo: no se pisa sin preguntar.
			if (trabajo.tocado) preguntando = true;
			else await ponerElDeLaRueda();
		}
		abierto = true;
	});
</script>

<svelte:head><title>Taller. Revientacajas</title></svelte:head>

<Barra titulo="El taller" detalle="Con el Rust de tu equipo">
	{#if escritorio}<Indicador />{/if}
	{#if llevado}<a class="boton boton--principal" href={llevado.volver}>Volver a la caja</a>{/if}
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>

<main id="contenido">
	{#if !escritorio}
		<SoloEscritorio />
	{:else}
		{#if taller.estado && !taller.listo}
			<p class="falta">
				<Icono nombre="aviso" />
				<span>
					El taller está sin preparar: puedes leer y escribir, pero no compilar.
					<a href="/taller/preparar">Ver qué falta</a>
				</span>
			</p>
		{/if}

		<section aria-labelledby="titulo-libre">
			<h2 id="titulo-libre">Práctica libre</h2>
			<p>Escribe lo que quieras probar. Se guarda solo, y aquí no hay alarmas ni monedas.</p>
			{#if abierto}
				<Programa
					{trabajo}
					que="el programa del principio"
					quien="Tu programa"
					ejecutar={probarPrograma}
					probar={trabajo.archivo?.codigo.includes('#[test]') ? probarPruebasPropias : undefined}
					botones={{ ejecutar: 'Compilar y ejecutar', probar: 'Pasar mis pruebas' }}
				/>
			{:else}
				<p role="status">Buscando Rust en este equipo…</p>
			{/if}
		</section>

		{#if cajas.length > 0}
			<section aria-labelledby="titulo-cajas">
				<h2 id="titulo-cajas">Cajas para escribir de verdad</h2>
				<ul>
					{#each cajas as caja (caja.id)}
						<li>
							<a href={rutaParaEscribir(caja)}>
								<Icono nombre={caja.escrita ? 'exito' : 'lapiz'} />
								<span><strong>{caja.nombre}</strong>{donde(caja)}{caja.escrita ? '. Ya la escribiste' : ''}</span>
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		{#if etapas.length > 0}
			<section aria-labelledby="titulo-etapas">
				<h2 id="titulo-etapas">Las 14 etapas del juego de terminal</h2>
				<p>
					El juego de terminal, tal como se fue construyendo. Trabajas sobre una copia: rómpela sin miedo. Y en cada
					etapa hay encargos: cambios concretos que se comprueban, y que se pagan la primera vez.
				</p>
				<ol>
					{#each etapas as etapa (etapa.id)}
						<li>
							<a href="/taller/etapa/{etapa.numero}">
								<span class="numero">{etapa.numero}</span>
								<span><strong><Texto texto={etapa.titulo} /></strong>{deEtapa(etapa)}</span>
							</a>
						</li>
					{/each}
				</ol>
			</section>
		{/if}
	{/if}
</main>

<Dialogo bind:abierto={preguntando} titulo="¿Cambiar tu programa por el de la rueda?">
	<p>
		En la práctica libre ya tienes algo escrito. Si pones el de «{llevado?.titulo}», lo tuyo se borra.
	</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={() => void ponerElDeLaRueda()}>
			Poner el de la rueda
		</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (preguntando = false)}>
			Quedarme con el mío
		</button>
	{/snippet}
</Dialogo>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-6);
		max-width: 84rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.375rem;
	}
	h2 + p {
		margin: 0 0 var(--esp-4);
	}
	.falta {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-3);
		max-width: none;
		margin: 0;
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--aviso-fondo);
	}
	.falta > :global(svg) {
		flex: none;
	}
	ul,
	ol {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 18rem), 1fr));
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	li a {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: 4rem;
		height: 100%;
		padding: var(--esp-2) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto);
		text-decoration: none;
	}
	li a:hover {
		background: var(--esmalte);
	}
	li a > :global(svg) {
		flex: none;
		color: var(--laton);
	}
	strong {
		display: block;
	}
	.numero {
		flex: none;
		min-width: 2.25rem;
		color: var(--laton);
		font-family: var(--fuente-titulos);
		font-size: 1.5rem;
		font-weight: 600;
		text-align: center;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>

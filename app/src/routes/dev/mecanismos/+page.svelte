<script lang="ts">
	// Muestrario de los mecanismos de la caja: el dial, las ruedas, los pestillos y las llaves, en todos sus
	// estados. Solo existe en desarrollo (ver `+page.ts`).
	import Dial from '#lib/cerradura/Dial.svelte';
	import Ruedas from '#lib/cerradura/Ruedas.svelte';
	import type { DialDelReto } from '#lib/cerradura/tipos.ts';
	import Llave from '#lib/interfaz/Llave.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import type { Talla, VistaLlave, VistaPartida, VistaRueda } from '#lib/nucleo/motor.ts';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';

	// --- El dial ------------------------------------------------------------------------------------------

	const OPCIONES = [2, 3, 4, 5, 6];
	let posiciones = $state(4);
	let elegida = $state<number | undefined>(1);
	const quietos: { nombre: string; dial: DialDelReto; resultado?: 'bien' | 'mal' }[] = [
		{ nombre: 'En reposo, sin elegir', dial: { posiciones: 3 } },
		{ nombre: '«¿Compila?», elegida la 3', dial: { posiciones: 5, deCompila: 2, elegida: 2 } },
		{ nombre: 'Correcta', dial: { posiciones: 6, elegida: 4 }, resultado: 'bien' },
		{ nombre: 'Incorrecta', dial: { posiciones: 4, deCompila: 2, elegida: 0 }, resultado: 'mal' }
	];
	let cifra = $state(4);

	// --- Las ruedas ---------------------------------------------------------------------------------------

	const EN_JUEGO: VistaRueda = { estado: 'EnJuego' };
	const ALINEADA: VistaRueda = { estado: 'Alineada' };
	const POR_JUGAR: VistaRueda = { estado: 'PorJugar' };
	const FALLADA: VistaRueda = { estado: 'Fallada' };
	const espera = (vuelve_tras: number): VistaRueda => ({ estado: 'EnEspera', vuelve_tras });

	/** Para ver caer la cerca: se alinean de una en una. */
	let hechas = $state(1);
	const enMarcha = $derived(
		Array.from({ length: 5 }, (_, i) => (i < hechas ? ALINEADA : i === hechas ? EN_JUEGO : POR_JUGAR))
	);
	const CAJAS: { nombre: string; ruedas: VistaRueda[] }[] = [
		{ nombre: 'Tres, al empezar', ruedas: [EN_JUEGO, POR_JUGAR, POR_JUGAR] },
		{
			nombre: 'Seis, con una que espera y una fallada',
			ruedas: [ALINEADA, espera(5), ALINEADA, FALLADA, EN_JUEGO, POR_JUGAR]
		},
		{
			nombre: 'Diez, el máximo',
			ruedas: [ALINEADA, ALINEADA, espera(9), ALINEADA, ALINEADA, EN_JUEGO, ...Array(4).fill(POR_JUGAR)]
		}
	];

	// --- Los pestillos ------------------------------------------------------------------------------------

	const conPestillos = (cuales: string[], aqui: number) =>
		({
			paradas: cuales.map((pestillo, i) => ({
				parada: i + 1,
				pestillo,
				estado: i + 1 === aqui ? 'abierta' : pestillo === 'echado' ? 'bloqueada' : 'terminada'
			}))
		}) as unknown as VistaPartida;
	const quince = (como: (i: number) => string) => Array.from({ length: 15 }, (_, i) => como(i));
	const PARTIDAS: { nombre: string; vista: VistaPartida }[] = [
		{ nombre: 'Al empezar', vista: conPestillos(quince(() => 'echado'), 1) },
		{
			nombre: 'Por la parada 7, con tres dorados',
			vista: conPestillos(quince((i) => (i > 5 ? 'echado' : i % 2 === 0 ? 'dorado' : 'retirado')), 7)
		},
		{
			nombre: 'Todos retirados',
			vista: conPestillos(quince((i) => (i < 9 ? 'dorado' : 'retirado')), 0)
		}
	];

	// --- Las llaves ---------------------------------------------------------------------------------------

	const TALLAS: { nombre: string; talla: Talla; dientes: number }[] = [
		{ nombre: 'En bruto', talla: 'en_bruto', dientes: 0 },
		{ nombre: 'Tallada, 1 diente', talla: 'tallada', dientes: 1 },
		{ nombre: 'Tallada, 2 dientes', talla: 'tallada', dientes: 2 },
		{ nombre: 'Tallada, 3 dientes', talla: 'tallada', dientes: 3 },
		{ nombre: 'Pulida', talla: 'pulida', dientes: 3 },
		{ nombre: 'Consolidada', talla: 'consolidada', dientes: 3 }
	];
	const OXIDOS: VistaLlave['oxido'][] = ['ninguno', 'leve', 'medio', 'fuerte'];
	const TAMANOS = [48, 24, 16] as const;
</script>

<svelte:head><title>Mecanismos. Revientacajas</title></svelte:head>

<header class="cabecera">
	<h1>Mecanismos de la caja</h1>
	<div class="herramientas">
		<a href="/dev/apertura">La apertura</a>
		<ConmutadorTema />
	</div>
</header>

<main id="contenido">
	<section aria-labelledby="t-dial">
		<h2 id="t-dial">Dial</h2>
		<div class="filas">
			<div class="mandos">
				<label>
					Posiciones
					<select
						class="campo"
						bind:value={posiciones}
						onchange={() => (elegida = Math.min(elegida ?? 0, posiciones - 1))}
					>
						{#each OPCIONES as n (n)}<option value={n}>{n}</option>{/each}
					</select>
				</label>
				<fieldset class="teclas">
					<legend class="solo-lector">Opción elegida</legend>
					{#each { length: posiciones }, i (i)}
						<label
							><input type="radio" name="opcion" value={i} bind:group={elegida} /><span class="bola"></span>{i +
								1}</label
						>
					{/each}
				</fieldset>
				<button class="boton boton--secundario" onclick={() => (elegida = undefined)}>En reposo</button>
			</div>
			<div class="grande">
				<Dial dial={{ posiciones, elegida }} alElegir={(cual) => (elegida = cual)} />
				<p>Toca una marca o arrastra el mando.</p>
			</div>
		</div>
		<ul class="diales">
			{#each quietos as { nombre, dial, resultado } (nombre)}
				<li><Dial {dial} {resultado} />{nombre}</li>
			{/each}
			<li>
				<Dial dial={{ posiciones: 10, cifras: true, elegida: cifra }} alElegir={(cual) => (cifra = cual)} />Las
				cifras de la taquilla
			</li>
		</ul>
	</section>

	<section aria-labelledby="t-ruedas">
		<h2 id="t-ruedas">Ruedas</h2>
		<Ruedas ruedas={enMarcha} />
		<p class="mandos">
			<button class="boton boton--secundario" onclick={() => (hechas = (hechas + 1) % 6)}>
				{hechas === 5 ? 'Volver a empezar' : 'Alinear la siguiente'}
			</button>
		</p>
		<div class="cajas">
			{#each CAJAS as { nombre, ruedas } (nombre)}
				<div><h3>{nombre}</h3><Ruedas {ruedas} /></div>
			{/each}
		</div>
	</section>

	<section aria-labelledby="t-pestillos">
		<h2 id="t-pestillos">Pestillos de la cámara</h2>
		{#each PARTIDAS as { nombre, vista } (nombre)}
			<h3>{nombre}</h3>
			<Pestillos {vista} />
		{/each}
		<h3>En estrecho</h3>
		<div class="estrecho"><Pestillos vista={PARTIDAS[1]?.vista} /></div>
	</section>

	<section aria-labelledby="t-llaves">
		<h2 id="t-llaves">Llaves</h2>
		<div class="tabla">
			<table>
				<caption class="solo-lector">Cada talla con cada óxido, a 48, 24 y 16 px</caption>
				<thead>
					<tr>
						<th scope="col">Talla</th>
						{#each OXIDOS as oxido (oxido)}
							<th scope="col">{oxido === 'ninguno' ? 'Sin óxido' : `Óxido ${oxido}`}</th>
						{/each}
						<th scope="col">Estuvo pulida</th>
					</tr>
				</thead>
				<tbody>
					{#each TALLAS as { nombre, talla, dientes } (nombre)}
						<tr>
							<th scope="row">{nombre}</th>
							{#each OXIDOS as oxido (oxido)}
								<td>
									{#each TAMANOS as tam (tam)}
										<Llave {talla} {dientes} {oxido} {tam} grabado={5} muda={tam !== 48} />
									{/each}
								</td>
							{/each}
							<td>
								{#each TAMANOS as tam (tam)}
									<Llave {talla} {dientes} {tam} grabado={5} estuvoPulida muda={tam !== 48} />
								{/each}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>
</main>

<style>
	.cabecera {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-4);
		padding: var(--esp-5) var(--esp-5) 0;
	}
	h1 {
		margin: 0;
		font-size: 2.25rem;
	}
	.herramientas,
	.mandos {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4);
	}
	main {
		max-width: 72rem;
		padding: 0 var(--esp-5) var(--esp-8);
	}
	h2 {
		margin: var(--esp-6) 0 var(--esp-3);
		font-size: 1.5rem;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	.filas {
		display: grid;
		gap: var(--esp-5);
	}
	.grande {
		width: min(100%, 22.75rem);
	}
	.grande p {
		text-align: center;
	}
	.diales {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
		gap: var(--esp-5);
		margin: var(--esp-5) 0 0;
		padding: 0;
		list-style: none;
		text-align: center;
	}
	.diales :global(.dial) {
		margin-bottom: var(--esp-3);
	}
	.cajas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr));
		gap: var(--esp-5);
	}
	.estrecho {
		max-width: 22rem;
	}
	.tabla {
		overflow-x: auto;
	}
	table {
		border-collapse: collapse;
	}
	th {
		padding: var(--esp-2) var(--esp-4) var(--esp-2) 0;
		text-align: left;
		white-space: nowrap;
	}
	td {
		padding: var(--esp-2) var(--esp-4) var(--esp-2) 0;
		border-top: 1px solid var(--borde);
		white-space: nowrap;
	}
	td :global(.llave) {
		margin-right: var(--esp-2);
		vertical-align: middle;
	}
</style>

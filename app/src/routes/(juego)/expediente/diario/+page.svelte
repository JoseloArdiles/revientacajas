<script lang="ts">
	// El diario (P19): qué se hizo cada día. Solo salen los días jugados; un calendario marcaría los huecos.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Marco from '#lib/expediente/Marco.svelte';
	import { loDelDia, tiempo, type ParadaDeUnaCaja } from '#lib/expediente/medidas.ts';
	import { fechaDelDia } from '#lib/nucleo/reloj.ts';
	import { dondeSeguir } from '#lib/rutas.ts';
	import * as textos from '#lib/textos.ts';

	const MES = new Intl.DateTimeFormat('es-ES', { month: 'long', year: 'numeric' });
	const DIA = new Intl.DateTimeFormat('es-ES', { weekday: 'long', day: 'numeric' });
	const mayuscula = (texto: string) => texto.charAt(0).toLocaleUpperCase('es') + texto.slice(1);

	const vista = $derived(juego.vista);
	const seguir = $derived(vista && dondeSeguir(vista));
	const dias = $derived.by(() => {
		void juego.vista;
		// Del más reciente al más antiguo. Abrir el juego y no hacer nada no es una noche de trabajo.
		const jugados = juego.motor.expediente().diario.filter((d) => d.ruedas > 0 || d.cajas.length > 0);
		return jugados.reverse().map((d) => ({ ...d, mes: mayuscula(MES.format(fechaDelDia(d.dia))) }));
	});
	const meses = $derived([...new Set(dias.map((d) => d.mes))]);
	let elegido = $state<string>();
	const mes = $derived(elegido !== undefined && meses.includes(elegido) ? elegido : meses[0]);
	const insignias = $derived.by(() => {
		void juego.vista;
		return new Map(
			juego.conColeccion ? juego.motor.estuche().map((i) => [i.id, i.texto?.nombre ?? 'Secreta']) : []
		);
	});

	function paradaDe(caja: string): ParadaDeUnaCaja {
		const parada = vista?.cajas.find((c) => c.id === caja)?.parada;
		const nombre = juego.indice?.distritos.find((d) => d.parada === parada)?.nombre ?? 'Otra parada';
		return { parada, nombre };
	}
	const nombreDe = (caja: string) => {
		const suya = vista?.cajas.find((c) => c.id === caja);
		return suya ? `${paradaDe(caja).nombre}, ${textos.minuscula(textos.nombreDeCaja(suya))}` : 'Una caja que ya no está';
	};
</script>

<Marco titulo="Diario" actual="/expediente/diario">
	{#if dias.length === 0}
		<p>Tu diario está en blanco. Se escribe solo, un renglón por cada día que juegues.</p>
		{#if seguir}<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>{/if}
	{:else}
		{#if meses.length > 1}
			<label class="mes">
				Mes
				<select value={mes} onchange={(e) => (elegido = e.currentTarget.value)}>
					{#each meses as uno (uno)}<option>{uno}</option>{/each}
				</select>
			</label>
		{:else}
			<h2>{mes}</h2>
		{/if}
		<ol>
			{#each dias.filter((d) => d.mes === mes) as dia (dia.dia)}
				<li>
					<h3>{mayuscula(DIA.format(fechaDelDia(dia.dia)).replace(',', ''))}</h3>
					<p class="tiempo">{tiempo(dia.minutos)}</p>
					<div>
						<p>{textos.frases(...loDelDia(dia, paradaDe))}</p>
						{#if dia.insignias.length > 0 && insignias.size > 0}
							<p>{textos.insigniasConseguidas(dia.insignias.map((id) => insignias.get(id) ?? id))}.</p>
						{/if}
						<details>
							<summary>Ver el día</summary>
							<ul>
								{#each dia.cajas as caja (caja)}<li>{nombreDe(caja)}</li>{/each}
								<li>Ruedas jugadas: {textos.numero(dia.ruedas)}</li>
								<li>
									Botín: {textos.numero(dia.botin_ganado)} ganadas{#if dia.botin_gastado > 0}
										y {textos.numero(dia.botin_gastado)} gastadas{/if}
								</li>
								{#if dia.oficio > 0}<li>Oficio: +{textos.numero(dia.oficio)}</li>{/if}
							</ul>
						</details>
					</div>
				</li>
			{/each}
		</ol>
	{/if}
</Marco>

<style>
	h2 {
		margin: 0 0 var(--esp-4);
		font-size: 1.375rem;
	}
	.mes {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-3);
		margin-bottom: var(--esp-4);
		font-weight: 600;
	}
	select {
		min-height: var(--zona-pulsable);
		padding: 6px var(--esp-3);
		border: 1px solid var(--borde);
		border-radius: var(--radio-boton);
		background: var(--esmalte-alto);
		font-weight: 400;
	}
	ol {
		max-width: 60rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	ol > li {
		display: grid;
		grid-template-columns: 9rem 6rem minmax(0, 1fr);
		gap: 0 var(--esp-4);
		align-items: baseline;
		max-width: none;
		padding: var(--esp-4) 0;
		border-bottom: 1px solid color-mix(in oklab, var(--borde), transparent 55%);
	}
	h3 {
		margin: 0;
		font-size: 1.125rem;
	}
	p {
		margin: 0;
	}
	.tiempo {
		color: var(--texto-tenue);
		font-variant-numeric: tabular-nums;
	}
	summary {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		color: var(--laton);
		text-decoration: underline;
		text-underline-offset: 5px;
		cursor: pointer;
	}
	details ul {
		margin: 0 0 var(--esp-2);
		padding-left: 1.25em;
	}
	@media (max-width: 599px) {
		ol > li {
			grid-template-columns: minmax(0, 1fr) auto;
		}
		ol > li > div {
			grid-column: 1 / -1;
		}
	}
</style>

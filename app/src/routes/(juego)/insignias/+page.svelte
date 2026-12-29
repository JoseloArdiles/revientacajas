<script lang="ts">
	// El estuche de insignias (P18, plan 4.9.3): las conseguidas, clavadas en el terciopelo; las demás, su hueco
	// con lo que hay que hacer. Nunca se dice cuánta gente tiene cada una: el juego no compara a nadie.
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { page } from '$app/state';
	import { forroDe } from '#lib/coleccion/forro.svelte.ts';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import AlLado from '#lib/expediente/AlLado.svelte';
	import FileteDelEstuche from '#lib/expediente/FileteDelEstuche.svelte';
	import Insignia from '#lib/expediente/Insignia.svelte';
	import * as insignias from '#lib/expediente/insignias.ts';
	import { fecha } from '#lib/expediente/llaves.ts';
	import Marco from '#lib/expediente/Marco.svelte';
	import type { Metal, VistaInsignia } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { dondeSeguir, finalSuperado } from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';

	type Filtro = 'todas' | 'conseguidas' | 'faltan';
	const FILTROS: Record<Filtro, string> = {
		todas: 'Todas',
		conseguidas: 'Conseguidas',
		faltan: 'Por conseguir'
	};

	let filtro = $state<Filtro>('todas');
	let elegida = $state(page.url.searchParams.get('ver') ?? undefined);

	const vista = $derived(juego.vista);
	/** El terciopelo que se le ha puesto en la trastienda. */
	const forro = $derived(forroDe(puesto.terciopelo));
	const seguir = $derived(vista && dondeSeguir(vista));
	const todas = $derived.by(() => {
		void juego.vista;
		if (!juego.conColeccion) return [];
		// En la web no se ofrecen las que solo se pueden conseguir en el escritorio.
		return juego.motor
			.estuche()
			.filter((i) => !i.solo_escritorio || i.conseguida !== null || esEscritorio());
	});
	const tenidas = $derived(todas.filter((i) => i.conseguida !== null));
	const insignia = $derived(todas.find((i) => i.id === elegida));
	const apartados = $derived(
		insignias.APARTADOS.map(({ categoria, nombre }) => ({
			nombre,
			suyas: todas.filter((i) => i.categoria === categoria && seVe(i))
		})).filter((a) => a.suyas.length > 0)
	);
	const porMetal = $derived(
		(Object.keys(insignias.METALES) as Metal[]).map((metal) => ({
			metal,
			cuantas: tenidas.filter((i) => i.metal === metal).length
		}))
	);
	/** El título que se lleva puesto, y los que se pueden llevar. */
	const titulos = $derived.by(() => {
		void juego.vista;
		if (!juego.conColeccion) return undefined;
		const { titulo, titulos } = juego.motor.trastienda();
		return { puesto: titulo, ganados: titulos };
	});

	const nombreDeParada = (parada: VistaInsignia['lugar']) =>
		juego.indice?.distritos.find((d) => d.parada === parada)?.nombre;

	const seVe = (i: VistaInsignia) =>
		filtro === 'todas' || (filtro === 'conseguidas') === (i.conseguida !== null);

	// Las que no se habían visto llevan su «Nueva» hasta que se mira su detalle. El núcleo las da por vistas al
	// abrir el estuche, así que aquí se apuntan antes.
	const nuevas = new SvelteSet<string>();
	let abierto = false;
	$effect(() => {
		const llegan = vista?.insignias_nuevas ?? [];
		// La primera vez se le dice siempre: si alguna se ganó antes de descargar la colección, llega ahora.
		if (!juego.conColeccion || (abierto && llegan.length === 0)) return;
		abierto = true;
		untrack(() => {
			for (const id of llegan) nuevas.add(id);
			void juego.jugar({ tipo: 'VerInsignias' }).catch(console.error);
		});
	});

	function elegir(id: string) {
		elegida = id;
		nuevas.delete(id);
	}

	const llevar = (titulo: string | null) => juego.jugar({ tipo: 'PonerTitulo', titulo });
</script>

<Marco titulo="Insignias" actual="/insignias">
	{#if !juego.conColeccion}
		<p role="status">Abriendo el estuche…</p>
	{:else}
		<div class="cabeza">
			<p><strong>{insignias.enElEstuche(tenidas.length, todas.length)}</strong></p>
			<ul class="metales" aria-label="Conseguidas, por metal">
				{#each porMetal as { metal, cuantas } (metal)}
					<li><span class="marca {metal}" aria-hidden="true"></span>{insignias.METALES[metal]}: {cuantas}</li>
				{/each}
			</ul>
		</div>

		{#if tenidas.length === 0}
			<div class="nuevas">
				<p>
					Aún no tienes insignias. La primera se gana al abrir tu primera caja en la Estación del Norte.
				</p>
				{#if seguir}<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>{/if}
			</div>
		{/if}

		<fieldset class="teclas">
			<legend class="solo-lector">Mostrar</legend>
			{#each Object.entries(FILTROS) as [valor, rotulo] (valor)}
				<label>
					<input type="radio" name="filtro" value={valor} bind:group={filtro} />
					<span class="bola" aria-hidden="true"></span>{rotulo}
				</label>
			{/each}
		</fieldset>

		<AlLado titulo={insignia && (insignia.texto?.nombre ?? 'Insignia secreta')} alCerrar={() => (elegida = undefined)}>
			{#snippet lista()}
				<div class="estuche" style:--terciopelo={forro?.color} style:--terciopelo-hueco={forro?.hueco}>
					<FileteDelEstuche />
					{#each apartados as { nombre, suyas } (nombre)}
						<section aria-label={nombre}>
							<h2>{nombre}</h2>
							<ul>
								{#each suyas as i (i.id)}
									<li>
										<button
											aria-label={insignias.enPalabras(i, nuevas.has(i.id))}
											aria-pressed={i.id === elegida}
											onclick={() => elegir(i.id)}
										>
											<Insignia insignia={i} nueva={nuevas.has(i.id)} />
											<strong>{i.texto?.nombre ?? 'Secreta'}</strong>
											<span class="pie">{insignias.pie(i)}</span>
											{#if nuevas.has(i.id)}<span class="nueva">Nueva</span>{/if}
											{#if i.progreso && i.conseguida === null}
												<span class="barra" aria-hidden="true">
													<span style:width="{(100 * i.progreso.cuantas) / i.progreso.total}%"></span>
												</span>
											{/if}
										</button>
									</li>
								{/each}
							</ul>
						</section>
					{:else}
						<p>{filtro === 'conseguidas' ? 'Todavía no hay ninguna clavada.' : 'No te falta ninguna.'}</p>
					{/each}
				</div>
			{/snippet}

			{#snippet detalle()}
				{#if insignia}
					<div class="grande" style:--terciopelo={forro?.color} style:--terciopelo-hueco={forro?.hueco}>
						<Insignia {insignia} tam={112} />
					</div>
					<p class="metal">{insignias.metalYPapel(insignia.metal)}.</p>
					{#if insignia.texto}
						<p><Texto texto={insignia.texto.descripcion} /></p>
						{#if insignia.conseguida !== null}
							<p>{insignias.dondeYCuando(nombreDeParada(insignia.lugar), fecha(insignia.conseguida))}</p>
							{#if insignia.texto.ambiente}<p class="ambiente">«{insignia.texto.ambiente}»</p>{/if}
						{:else if insignias.cuantoFalta(insignia)}
							<p>{insignias.cuantoFalta(insignia)}</p>
						{/if}
						{#if insignia.texto.titulo}
							<p>Con ella puedes presentarte como «{insignia.texto.titulo}».</p>
							{#if titulos?.puesto === insignia.id}
								<button class="boton boton--secundario" onclick={() => llevar(null)}>Dejar de usar el título</button>
							{:else if titulos?.ganados.includes(insignia.id)}
								<button class="boton boton--secundario" onclick={() => llevar(insignia.id)}>Usar el título</button>
							{/if}
						{/if}
					{:else}
						<p>{insignias.loDeUnaSecreta(insignia.id, !!vista && finalSuperado(vista))}</p>
					{/if}
				{/if}
			{/snippet}

			{#snippet vacio()}
				<p class="metal">Elige una insignia para ver cómo se consigue.</p>
			{/snippet}
		</AlLado>
	{/if}
</Marco>

<style>
	.cabeza {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-2) var(--esp-5);
		margin-bottom: var(--esp-4);
	}
	.cabeza p {
		margin: 0;
	}
	.metales {
		display: flex;
		flex-wrap: wrap;
		gap: 4px var(--esp-4);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: 1rem;
	}
	.metales li {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	/* La misma marca del aro, en pequeño: liso, un filete, moleteado y doble filete con punta. */
	.marca {
		width: 16px;
		height: 16px;
		border: 2px solid currentColor;
		border-radius: 50%;
	}
	.marca.laton {
		box-shadow: inset 0 0 0 2px var(--esmalte), inset 0 0 0 3px currentColor;
	}
	.marca.plata {
		border-style: dotted;
		border-width: 3px;
	}
	.marca.pan_de_oro {
		border-style: double;
		border-width: 4px;
		border-radius: 0;
		transform: rotate(45deg) scale(0.85);
	}
	.nuevas {
		margin-bottom: var(--esp-4);
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
	}
	.nuevas p {
		margin: 0 0 var(--esp-4);
	}
	.teclas {
		margin-bottom: var(--esp-5);
	}
	/* Un joyero: oscuro también de día, con su filete de pan de oro. */
	.estuche {
		--foco-anillo: 3px solid #e2bc5e;
		padding: var(--esp-5);
		border: 2px solid var(--pan-de-oro);
		border-radius: var(--radio-puerta);
		background: var(--terciopelo);
		box-shadow:
			inset 0 0 0 5px var(--terciopelo),
			inset 0 0 0 6px rgb(201 162 63 / 0.45),
			inset 0 10px 30px rgb(0 0 0 / 0.45);
		color: var(--marfil-esfera);
	}
	section + section {
		margin-top: var(--esp-5);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.25rem;
	}
	.estuche ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.estuche button {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		width: 100%;
		height: 100%;
		padding: var(--esp-3) var(--esp-2);
		border: 0;
		border-radius: var(--radio-ficha);
		background: none;
		color: inherit;
		font: inherit;
		font-size: 1rem;
		line-height: 1.3;
		text-align: center;
		cursor: pointer;
	}
	.estuche button:hover {
		background: rgb(255 255 255 / 0.06);
	}
	.estuche button[aria-pressed='true'] {
		border: var(--borde-elegido, 0);
		background: rgb(255 255 255 / 0.09);
		box-shadow: inset 0 0 0 2px var(--pan-de-oro);
	}
	.estuche strong {
		font-weight: 600;
		hyphens: auto;
	}
	.pie {
		opacity: 0.85;
	}
	/* Debajo, y no en la esquina: taparía el dibujo que se acaba de ganar. */
	.nueva {
		padding: 1px 8px;
		border-radius: 4px;
		background: var(--placa);
		color: var(--sobre-placa);
		font-size: 0.875rem;
		font-weight: 700;
	}
	.barra {
		width: 5rem;
		height: 6px;
		border-radius: 3px;
		background: rgb(0 0 0 / 0.45);
	}
	.barra span {
		display: block;
		height: 100%;
		border-radius: 3px;
		background: var(--placa);
	}
	/* Con colores forzados no se pintan los fondos. */
	@media (forced-colors: active) {
		.barra {
			outline: 1px solid ButtonText;
		}
		.barra span {
			background: Highlight;
		}
	}
	.grande {
		display: flex;
		justify-content: center;
		padding: var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--terciopelo);
	}
	.metal {
		color: var(--texto-tenue);
	}
	.ambiente {
		font-style: italic;
	}
	@media (max-width: 599px) {
		.estuche {
			padding: var(--esp-4) var(--esp-3);
		}
		.estuche ul {
			grid-template-columns: repeat(3, minmax(0, 1fr));
			gap: var(--esp-2);
		}
	}
	/* Con la letra al 200 %, tres columnas partirían los nombres por la mitad. */
	@media (max-width: 22rem) {
		.estuche ul {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>

<script lang="ts">
	// Banco de las insignias (ART-I01) y de los iconos (A203): todas, en el estado que se elija y en los tres tamaños
	// en que se ven, con lo que pesa cada dibujo; y los iconos a 20, 24 y 40 px con su nombre.
	//
	// `?estado=por-conseguir` abre directamente ese estado: sirve para las fotos.
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { EMBLEMAS } from '#lib/expediente/emblemas.ts';
	import Insignia from '#lib/expediente/Insignia.svelte';
	import { APARTADOS } from '#lib/expediente/insignias.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { ICONOS, type NombreIcono } from '#lib/interfaz/iconos.ts';
	import Placa from '#lib/interfaz/Placa.svelte';
	import Telegrama from '#lib/interfaz/Telegrama.svelte';
	import { cargarColeccion, cargarMotor, descargarContenido, type VistaInsignia } from '#lib/nucleo/motor.ts';

	const ESTADOS = {
		conseguida: 'Conseguida',
		nueva: 'Nueva',
		'por-conseguir': 'Por conseguir',
		secreta: 'Secreta'
	};
	type Estado = keyof typeof ESTADOS;
	const TAMANOS = [96, 64, 28];
	const NOMBRES = Object.keys(ICONOS) as NombreIcono[];

	let todas = $state.raw<VistaInsignia[]>([]);
	let estado = $state((page.url.searchParams.get('estado') ?? 'conseguida') as Estado);
	/** Para que el brillo de las nuevas se pueda volver a ver. */
	let vez = $state(0);

	onMount(async () => {
		const { motor } = await cargarMotor(await descargarContenido('indice.json'));
		await cargarColeccion(motor);
		todas = motor.estuche();
	});

	const texto = (i: VistaInsignia) => i.texto ?? { nombre: i.id, descripcion: '', ambiente: null, titulo: null };
	const conseguida = (i: VistaInsignia): VistaInsignia => ({ ...i, texto: texto(i), conseguida: 100 });
	const puesta = (i: VistaInsignia): VistaInsignia => ({
		...i,
		texto: estado === 'secreta' ? null : texto(i),
		conseguida: estado === 'conseguida' || estado === 'nueva' ? 100 : null
	});
	/** Las que el estuche no enseña todavía, como las de la ronda contrarreloj con el modo apagado. */
	const suelta = (id: string): VistaInsignia => ({
		id,
		categoria: 'exploracion',
		metal: 'laton',
		solo_escritorio: false,
		texto: null,
		conseguida: null,
		lugar: null,
		progreso: null
	});
	const pesa = (id: string) => EMBLEMAS[id]?.length ?? 0;
	const sinDibujo = $derived(todas.filter((i) => !EMBLEMAS[i.id]).map((i) => i.id));
	const sinInsignia = $derived(Object.keys(EMBLEMAS).filter((id) => !todas.some((i) => i.id === id)));
	const apartados = $derived(
		[
			...APARTADOS.map(({ categoria, nombre }) => ({ nombre, suyas: todas.filter((i) => i.categoria === categoria) })),
			{ nombre: 'Fuera del estuche', suyas: sinInsignia.map(suelta) }
		].filter((a) => a.suyas.length > 0)
	);
	const ejemplo = $derived(todas.find((i) => i.id === 'esta_vez_si'));
</script>

<svelte:head><title>Insignias e iconos. Revientacajas</title></svelte:head>

<header><Placa titulo="Insignias e iconos" detalle="Banco de pruebas" /></header>

<main id="contenido">
	<fieldset class="teclas">
		<legend class="solo-lector">Estado</legend>
		{#each Object.entries(ESTADOS) as [valor, rotulo] (valor)}
			<label>
				<input type="radio" name="estado" value={valor} bind:group={estado} />
				<span class="bola" aria-hidden="true"></span>{rotulo}
			</label>
		{/each}
	</fieldset>
	<button class="boton boton--secundario" onclick={() => vez++}>Repetir el brillo</button>

	{#if todas.length > 0}
		<p>
			{todas.length} insignias. Sin dibujo: {sinDibujo.join(', ') || 'ninguna'}. Fuera del estuche:
			{sinInsignia.join(', ') || 'ninguna'}. El que más pesa: {Math.max(...todas.map((i) => pesa(i.id)))} bytes de 3072.
		</p>
	{/if}

	{#key vez}
		<div class="estuche">
			{#each apartados as { nombre, suyas } (nombre)}
				<section aria-label={nombre}>
					<h2>{nombre}</h2>
					<div class="fila">
						{#each suyas as i (i.id)}
							<figure id={i.id}>
								<div class="tres">
									{#each TAMANOS as tam (tam)}
										<Insignia insignia={puesta(i)} {tam} nueva={estado === 'nueva'} />
									{/each}
								</div>
								<figcaption>{texto(i).nombre} <small>{pesa(i.id)}</small></figcaption>
							</figure>
						{/each}
					</div>
				</section>
			{/each}
		</div>
	{/key}

	{#if ejemplo}
		<h2>En un aviso</h2>
		<div class="aviso">
			<Telegrama
				aviso={{ tipo: 'insignia', titulo: 'Insignia conseguida: Esta vez sí', insignias: [conseguida(ejemplo)] }}
				alCerrar={() => {}}
			/>
			<Telegrama
				aviso={{
					tipo: 'insignia',
					titulo: 'Insignias conseguidas: Primer clac, Manos limpias y Una ficha, no una nota',
					insignias: ['primer_clac', 'manos_limpias', 'un_informe_no_una_nota'].flatMap((id) =>
						todas.filter((i) => i.id === id).map(conseguida)
					)
				}}
				alCerrar={() => {}}
			/>
			<Telegrama aviso={{ tipo: 'insignia', titulo: 'Insignia conseguida: Esta vez sí' }} alCerrar={() => {}} />
		</div>
	{/if}

	<h2>Iconos ({NOMBRES.length})</h2>
	<div class="fila iconos">
		{#each NOMBRES as nombre (nombre)}
			<figure>
				<div class="tres"><Icono {nombre} tam={40} /><Icono {nombre} /><Icono {nombre} tam={20} /></div>
				<figcaption>{nombre}</figcaption>
			</figure>
		{/each}
	</div>
</main>

<style>
	header {
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		padding: var(--esp-5);
	}
	.estuche {
		margin-block: var(--esp-4) var(--esp-5);
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--terciopelo);
		color: var(--marfil-esfera);
	}
	h2 {
		margin: 0 0 var(--esp-3);
	}
	.fila {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(14.5rem, 1fr));
		gap: var(--esp-4);
		margin-bottom: var(--esp-5);
	}
	.iconos {
		grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
	}
	figure {
		margin: 0;
	}
	.tres {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
	}
	figcaption {
		margin-top: 4px;
		font-size: 1rem;
	}
	.aviso {
		display: grid;
		gap: var(--esp-3);
		max-width: 26rem;
		margin-bottom: var(--esp-5);
	}
</style>

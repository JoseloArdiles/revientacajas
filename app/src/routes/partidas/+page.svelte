<script lang="ts">
	// ¿Quién juega? (P02, plan 4.4.2): las partidas de este equipo, cada una en su casillero de la misma pared. Se
	// elige una y se juega con ella, se crea otra o se arregla la que no se puede leer.
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import Sello from '#lib/interfaz/Sello.svelte';
	import { almacen, MAXIMO_PARTIDAS, type Copia, type EnLista } from '#lib/partidas/almacen.ts';
	import Borrar from '#lib/partidas/Borrar.svelte';
	import Copias from '#lib/partidas/Copias.svelte';
	import { exportarPartida } from '#lib/partidas/exportar.ts';
	import Importar from '#lib/partidas/Importar.svelte';
	import { cuando, hastaDonde, PARADAS } from '#lib/partidas/textos.ts';
	import { LETRAS, SIN_NOMBRE } from '#lib/perfil/perfil.ts';
	import Silueta from '#lib/perfil/Silueta.svelte';

	let lista = $state.raw<EnLista[]>();
	let cual = $state<string>();
	/** La última copia buena de una que no se puede leer. */
	let buena = $state.raw<Copia>();
	let problema = $state('');
	let ocupado = $state(false);
	let borrando = $state(false);
	let conCopias = $state(false);
	let nombrando = $state(false);
	let alias = $state('');

	const elegida = $derived(lista?.find((p) => p.id === cual));
	const nombre = $derived(elegida?.resumen?.perfil.alias);
	const llena = $derived((lista?.length ?? 0) >= MAXIMO_PARTIDAS);

	onMount(leer);

	async function leer() {
		problema = '';
		try {
			lista = await (await almacen()).lista();
			if (!lista.some((p) => p.id === cual)) cual = juego.abierta?.motor.id ?? lista[0]?.id;
			if (!lista.some((p) => p.id === cual)) cual = lista[0]?.id;
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
			lista = [];
		}
	}

	$effect(() => {
		buena = undefined;
		if (!elegida || elegida.resumen) return;
		const { id } = elegida;
		void (async () => {
			const copias = await (await almacen()).copias(id).catch(() => []);
			if (id === cual) buena = copias.find((c) => c.resumen);
		})();
	});

	async function hacer(que: () => Promise<unknown>) {
		if (ocupado) return;
		ocupado = true;
		problema = '';
		try {
			await que();
		} catch (e) {
			console.error(e);
			problema = e instanceof Error ? e.message : String(e);
		} finally {
			ocupado = false;
		}
	}

	const jugar = (id: string) =>
		hacer(async () => {
			await juego.abrir(id);
			await goto('/');
		});

	const recuperar = (id: string, copia: Copia) =>
		hacer(async () => {
			await (await almacen()).restaurar(id, copia.numero);
			await leer();
		});

	/** El alias lo guarda el núcleo, dentro de la partida: hay que abrirla. Después se vuelve a la que estaba. */
	const renombrar = (id: string) =>
		hacer(async () => {
			const antes = juego.abierta?.motor.id;
			await juego.abrir(id);
			try {
				const perfil = juego.vista!.perfil;
				await juego.jugar({
					tipo: 'CambiarPerfil',
					perfil: { ...perfil, alias: alias.trim() || SIN_NOMBRE }
				});
				await juego.abierta?.guardado.ya();
			} finally {
				if (antes && antes !== id) await juego.abrir(antes);
			}
			nombrando = false;
			await leer();
		});

	function teclas(e: KeyboardEvent) {
		if (!elegida || !(e.target instanceof HTMLInputElement)) return;
		if (e.key === 'Enter' && elegida.resumen) void jugar(elegida.id);
		else if (e.key === 'Delete') borrando = true;
		else return;
		e.preventDefault();
	}
</script>

<svelte:head><title>¿Quién juega? Revientacajas</title></svelte:head>

<header>
	<Placa titulo="¿Quién juega?" />
	<a href="/">Volver a la portada</a>
</header>

<main id="contenido">
	<p>Las partidas se guardan solo en este equipo. No hace falta cuenta.</p>

	{#if !lista}
		<p role="status">Abriendo los casilleros…</p>
	{:else}
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<div class="pared" role="radiogroup" aria-label="Partidas guardadas" onkeydown={teclas} tabindex="-1">
			{#each lista as { id, resumen, guardada } (id)}
				<label
					class="casillero"
					ondblclick={() => {
						if (resumen) void jugar(id);
					}}
				>
					<input type="radio" name="partida" value={id} bind:group={cual} />
					<span class="puerta">
						<Silueta silueta={resumen?.perfil.silueta} panuelo={resumen?.perfil.panuelo} />
						<strong>{resumen?.perfil.alias ?? 'Sin nombre'}</strong>
						{#if resumen}
							<span class="tira" aria-hidden="true">
								{#each { length: PARADAS }, i (i)}
									<i class={{ retirado: resumen.pestillos.includes(i + 1) }}></i>
								{/each}
							</span>
							<span class="tenue">{hastaDonde(resumen)}</span>
						{:else}
							<Sello texto="Dañada" />
						{/if}
						<small class="tenue">{cuando(guardada)}</small>
					</span>
				</label>
			{/each}
			<div class="casillero vacio">
				<div class="puerta">
					{#if llena}
						<p>Pared llena: borra una partida para crear otra.</p>
					{:else}
						<p>Casillero vacío.</p>
						<a class="boton boton--secundario" href="/bienvenida?nueva=si">Nueva partida</a>
					{/if}
				</div>
			</div>
			<!-- Las demás puertas, cerradas: la pared es siempre la misma. -->
			{#each { length: Math.max(0, MAXIMO_PARTIDAS - lista.length - 1) }, i (i)}
				<div class="cerrado" aria-hidden="true"></div>
			{/each}
		</div>

		{#if problema && !nombrando}<p class="problema" role="alert">{problema}</p>{/if}

		{#if elegida && nombre}
			<div class="acciones">
				<button
					class="boton boton--principal"
					aria-disabled={ocupado}
					onclick={() => void jugar(elegida.id)}
				>
					Jugar como {nombre}
				</button>
				<button
					class="boton boton--texto"
					onclick={() => {
						alias = nombre;
						nombrando = true;
					}}
				>
					<Icono nombre="lapiz" />Cambiar el alias
				</button>
				<button class="boton boton--texto" onclick={() => void exportarPartida(elegida.id, nombre)}>
					<Icono nombre="exportar" />Exportar progreso
				</button>
				<button class="boton boton--texto" onclick={() => (conCopias = true)}>
					<Icono nombre="reloj" />Copias guardadas
				</button>
				<button class="boton boton--texto" onclick={() => (borrando = true)}>
					<Icono nombre="papelera" />Borrar esta partida
				</button>
			</div>
		{:else if elegida}
			<Problema cual="P28-4" titulo="Esta partida guardada no se puede leer">
				<p>{elegida.problema ?? 'Puede que el archivo se cortara al guardar.'}</p>
				{#if buena}
					<p>Hay una copia buena de {cuando(buena.guardada)}.</p>
				{:else}
					<p>Si tienes una copia exportada, impórtala. Si no, puedes empezar otra.</p>
				{/if}
				{#snippet botones()}
					{#if buena}
						{@const copia = buena}
						<button
							class="boton boton--principal"
							aria-disabled={ocupado}
							onclick={() => void recuperar(elegida.id, copia)}
						>
							Recuperar la última copia buena
						</button>
					{/if}
					<button class="boton boton--secundario" onclick={() => (borrando = true)}>
						Borrar esta partida
					</button>
				{/snippet}
			</Problema>
		{/if}

		<p><Importar alImportar={() => void goto('/')} /></p>
	{/if}
</main>

{#if elegida}
	<Borrar bind:abierto={borrando} partida={elegida} alBorrar={leer} />
	<Dialogo bind:abierto={conCopias} titulo="Copias guardadas de {nombre}" ancho="medio">
		<Copias id={elegida.id} alRestaurar={leer} />
		{#snippet botones()}
			<button class="boton boton--secundario" onclick={() => (conCopias = false)}>Cerrar</button>
		{/snippet}
	</Dialogo>
	<Dialogo bind:abierto={nombrando} titulo="Cambiar el alias">
		<form
			id="alias"
			onsubmit={(e) => {
				e.preventDefault();
				void renombrar(elegida.id);
			}}
		>
			<label for="alias-nuevo">Alias</label>
			<!-- svelte-ignore a11y_autofocus -->
			<input
				autofocus
				id="alias-nuevo"
				class="campo"
				type="text"
				bind:value={alias}
				maxlength={LETRAS}
				autocomplete="nickname"
				aria-describedby="alias-ayuda"
			/>
			<p id="alias-ayuda" class="tenue">Hasta {LETRAS} letras.</p>
			{#if problema}<p class="problema" role="alert">{problema}</p>{/if}
		</form>
		{#snippet botones()}
			<button class="boton boton--secundario" onclick={() => (nombrando = false)}>
				Dejarlo como está
			</button>
			<button class="boton boton--principal" form="alias" aria-disabled={ocupado}>Cambiar el alias</button>
		{/snippet}
	</Dialogo>
{/if}

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-5);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	header a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	main {
		display: grid;
		gap: var(--esp-5);
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	main > p {
		margin: 0;
	}
	/* Una sola pared con huecos, no tarjetas sueltas. */
	.pared {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 6px;
		padding: 6px;
		/* La puerta entreabierta sobresale un poco: que no ensanche la página. */
		overflow: clip;
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta);
	}
	.pared:focus {
		outline: none;
	}
	.casillero {
		position: relative;
		display: block;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	/* Una puerta sin etiqueta: solo la cerradura. */
	.cerrado {
		min-height: 13.5rem;
		border-radius: var(--radio-ventanilla);
		background:
			radial-gradient(circle at 88% 50%, var(--laton) 0 5px, transparent 6px),
			var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		opacity: 0.7;
	}
	.casillero input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
	.puerta {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: var(--esp-2);
		height: 100%;
		min-height: 13.5rem;
		padding: var(--esp-4) var(--esp-3);
		border-radius: inherit;
		text-align: center;
	}
	label .puerta {
		background: var(--grano), var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto);
		transform-origin: 0 50%;
		transition: transform var(--dur-base) var(--curva-salida);
	}
	label .puerta > :global(svg) {
		color: var(--texto-tenue);
	}
	/* La elegida está entreabierta: se ve el fondo del casillero por la derecha. */
	.casillero:has(input:checked) .puerta {
		border: var(--borde-elegido, 0);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
		/* Desde lejos: así el giro la estrecha más de lo que la agranda acercarse. */
		transform: perspective(200rem) rotateY(-30deg);
	}
	.casillero:has(input:checked) .puerta > :global(svg) {
		color: var(--texto);
	}
	.casillero:has(input:checked) {
		z-index: 1;
	}
	.casillero:has(input:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	:global(:root[data-movimiento='reducido']) .puerta {
		transition: none;
	}
	strong {
		max-width: 100%;
		overflow-wrap: anywhere;
		font-family: var(--fuente-titulos);
		font-size: 1.375rem;
		line-height: 1.2;
	}
	.tira {
		display: flex;
		gap: 2px;
	}
	.tira i {
		width: 7px;
		height: 14px;
		border-radius: 1px;
		background: var(--pizarra);
		box-shadow: inset 0 0 0 1px var(--borde);
	}
	.tira .retirado {
		background: var(--laton);
	}
	.tenue {
		color: var(--texto-tenue);
	}
	small {
		font-size: 1rem;
	}
	small::first-letter {
		text-transform: uppercase;
	}
	.vacio p {
		margin: 0;
		color: var(--texto-tenue);
	}
	.acciones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
	}
	.problema {
		color: var(--error);
		font-weight: 600;
	}
	form label {
		display: block;
		margin-bottom: var(--esp-1);
		font-weight: 600;
	}
	form .campo {
		width: 100%;
	}
	form p {
		margin: var(--esp-1) 0 0;
	}
	@media (max-width: 899px) {
		.pared {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
	@media (max-width: 599px) {
		.pared {
			grid-template-columns: minmax(0, 1fr);
		}
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.puerta {
			min-height: 0;
		}
		.cerrado {
			display: none;
		}
		.acciones .boton--principal {
			width: 100%;
		}
	}
</style>

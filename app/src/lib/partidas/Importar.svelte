<script lang="ts">
	// «Importar progreso» (P26, plan 4.11.2): se elige un archivo, se enseña de quién es y se decide si entra
	// como partida nueva o en el sitio de la de ahora. Lo valida siempre el núcleo.
	import { errorVisto } from '#lib/diario/errores.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { PartidaImportada, ResumenPartida } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';
	import { almacen } from './almacen.ts';
	import { crearImportada, sustituir } from './partida.ts';

	/** Ya se está jugando con ella. */
	let { alImportar }: { alImportar: () => void } = $props();

	const id = $props.id();
	let importada = $state.raw<PartidaImportada>();
	let como = $state<'nueva' | 'sustituir'>('nueva');
	let abierto = $state(false);
	let problema = $state('');
	let ocupado = $state(false);
	/** La que ya está guardada, si después no se ha podido abrir: al repetirlo no se guarda otra vez. */
	let guardada: string | undefined;

	const actual = $derived(juego.vista?.perfil.alias);

	const cuenta = ({ pestillos, insignias, llaves }: ResumenPartida) =>
		`${textos.cuantos(pestillos.length, 'distrito terminado', 'distritos terminados')}, ${textos.insignias(insignias)} y ${textos.llaves(llaves)}`;

	async function hacer(que: () => Promise<void>) {
		if (ocupado) return;
		ocupado = true;
		problema = '';
		try {
			await que();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
			if (problema.includes('no es una partida')) errorVisto('P28-7');
			else if (problema.includes('versión más nueva')) errorVisto('P28-8');
		} finally {
			ocupado = false;
		}
	}

	const elegir = () =>
		hacer(async () => {
			const elegida = await (await almacen()).importar();
			if (!elegida) return;
			importada = elegida;
			guardada = undefined;
			como = 'nueva';
			abierto = true;
		});

	const importar = () =>
		hacer(async () => {
			const antes = juego.abierta?.motor.id;
			if (!importada) return;
			if (!guardada && como === 'sustituir' && antes) {
				await juego.cerrar();
				try {
					guardada = await sustituir(antes, importada);
				} catch (e) {
					// Sigue siendo la de ahora: así se puede repetir.
					await juego.abrir(antes);
					throw e;
				}
			}
			guardada ??= await crearImportada(importada);
			await juego.abrir(guardada);
			abierto = false;
			alImportar();
		});
</script>

<button class="boton boton--texto" onclick={() => void elegir()}>
	<Icono nombre="importar" />Importar progreso
</button>
{#if problema && !abierto}<p class="problema" role="alert">{problema}</p>{/if}

<Dialogo bind:abierto titulo="Importar progreso">
	{#if importada}
		<p>
			<strong>Partida de {importada.resumen.perfil.alias}</strong><br />{cuenta(importada.resumen)}.
		</p>
		{#if actual !== undefined}
			<fieldset>
				<legend class="solo-lector">Qué hacer con ella</legend>
				<label>
					<input type="radio" name="{id}-como" value="nueva" bind:group={como} />
					Importar como partida nueva
				</label>
				<label>
					<input type="radio" name="{id}-como" value="sustituir" bind:group={como} />
					Sustituir la partida actual ({actual})
				</label>
			</fieldset>
			{#if como === 'sustituir'}
				<p>La de ahora irá a las partidas borradas: se puede recuperar durante 30 días.</p>
			{/if}
		{/if}
		{#if problema}<p class="problema" role="alert">{problema}</p>{/if}
	{/if}
	{#snippet botones()}
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (abierto = false)}>
			No importar
		</button>
		<button
			class={['boton', como === 'sustituir' ? 'boton--peligro' : 'boton--principal']}
			aria-disabled={ocupado}
			onclick={() => void importar()}
		>
			{como === 'sustituir' ? 'Sustituir mi partida' : 'Importar progreso'}
		</button>
	{/snippet}
</Dialogo>

<style>
	p {
		margin: 0 0 var(--esp-3);
	}
	fieldset {
		margin: 0 0 var(--esp-3);
		padding: 0;
		border: 0;
	}
	label {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
	}
	input {
		flex: none;
		width: 1.25rem;
		height: 1.25rem;
		accent-color: var(--laton);
	}
	.problema {
		color: var(--error);
		font-weight: 600;
	}
</style>

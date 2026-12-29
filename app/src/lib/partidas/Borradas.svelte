<script lang="ts">
	// «Partidas borradas»: esperan 30 días. Se pueden recuperar o vaciar para siempre (P27-10).
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import * as textos from '#lib/textos.ts';
	import { almacen, type Borrada } from './almacen.ts';
	import { loQueTiene } from './textos.ts';

	let { alRecuperar }: { alRecuperar?: () => unknown } = $props();

	let borradas = $state.raw<Borrada[]>();
	let dicho = $state('');
	let problema = $state('');
	let vaciando = $state(false);
	let tambien = $state<{ borrar: () => Promise<void> }>();
	/** Solo se descarga si esta compilación trae los datos de uso. */
	const cargarCasilla = import.meta.env.PUBLIC_DATOS_USO
		? () => import('#lib/datos-uso/TambienLoEnviado.svelte')
		: undefined;

	const cuantas = $derived(textos.cuantos(borradas?.length ?? 0, 'partida', 'partidas'));

	/** Vuelve a leer la lista: hace falta después de borrar otra. */
	export async function leer() {
		try {
			borradas = await (await almacen()).borradas();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		}
	}
	$effect(() => void leer());

	async function hacer(que: () => Promise<string>) {
		problema = '';
		dicho = '';
		try {
			dicho = await que();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		}
		await leer();
	}

	const recuperar = ({ id, resumen }: Borrada) =>
		hacer(async () => {
			await (await almacen()).recuperar(id);
			await alRecuperar?.();
			return `La partida de ${resumen?.perfil.alias ?? 'ese archivo'} vuelve a estar entre las tuyas.`;
		});

	const vaciar = () =>
		hacer(async () => {
			await tambien?.borrar();
			vaciando = false;
			const n = await (await almacen()).vaciarBorradas();
			return `${textos.cuantos(n, 'partida borrada', 'partidas borradas')} para siempre.`;
		});
</script>

{#if borradas?.length === 0}
	<p>Ninguna. Si borras una partida, espera aquí 30 días por si cambias de idea.</p>
{:else if borradas}
	<ul>
		{#each borradas as borrada (borrada.id)}
			{@const alias = borrada.resumen?.perfil.alias}
			<li>
				<span>
					<strong>{alias ?? 'Partida que no se puede leer'}</strong>
					<small>
						{#if borrada.resumen}{loQueTiene(borrada.resumen)}.{/if}
						{borrada.dias === 1 ? 'Queda 1 día' : `Quedan ${borrada.dias} días`} para recuperarla.
					</small>
				</span>
				<button class="boton boton--secundario" onclick={() => void recuperar(borrada)}>
					Recuperar{#if alias}<span class="solo-lector">la partida de {alias}</span>{/if}
				</button>
			</li>
		{/each}
	</ul>
	<button class="boton boton--texto" onclick={() => (vaciando = true)}>Vaciar para siempre</button>
{/if}
<p class="dicho" role="status">{dicho}</p>
{#if problema}<p class="problema" role="alert">{problema}</p>{/if}

<Dialogo bind:abierto={vaciando} titulo="¿Vaciar las partidas borradas?">
	<p>
		{borradas?.length === 1 ? 'Se borrará' : 'Se borrarán'} para siempre {cuantas}
		{borradas?.length === 1 ? 'que espera' : 'que esperan'} aquí. No se puede deshacer.
	</p>
	{#if cargarCasilla && borradas}
		{@const partidas = borradas.map((b) => b.id)}
		{#await cargarCasilla() then { default: TambienLoEnviado }}
			<TambienLoEnviado bind:this={tambien} {partidas} />
		{/await}
	{/if}
	{#snippet botones()}
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (vaciando = false)}>
			Mantenerlas 30 días
		</button>
		<button class="boton boton--peligro" onclick={() => void vaciar()}>Vaciar para siempre</button>
	{/snippet}
</Dialogo>

<style>
	p {
		margin: 0;
	}
	ul {
		display: grid;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-2) var(--esp-4);
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.dicho:empty {
		display: none;
	}
	.problema {
		color: var(--error);
		font-weight: 600;
	}
</style>

<script lang="ts">
	// Las copias automáticas de una partida: hasta tres en el escritorio y una en la web. Al volver a una, la de ahora
	// pasa a ser la copia, así que también se puede volver de ahí.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import { almacen, type Copia } from './almacen.ts';
	import { conLaPartida } from './partida.ts';
	import { cuando, loQueTiene } from './textos.ts';

	let { id, alRestaurar }: { id: string; alRestaurar?: () => unknown } = $props();

	let copias = $state.raw<Copia[]>();
	let problema = $state('');
	let ocupado = $state(false);

	$effect(() => {
		void leer(id);
	});

	async function leer(de: string) {
		problema = '';
		try {
			copias = await (await almacen()).copias(de);
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		}
	}

	async function restaurar(copia: Copia) {
		if (ocupado) return;
		ocupado = true;
		problema = '';
		try {
			const abierta = juego.abierta?.motor.id === id;
			// Se cierra antes: si no, al guardar la de ahora se perdería lo restaurado.
			if (abierta) await juego.cerrar();
			try {
				await conLaPartida(id, async () => (await almacen()).restaurar(id, copia.numero));
			} finally {
				if (abierta) await juego.abrir(id);
			}
			avisos.poner({ tipo: 'exito', titulo: `Has vuelto a la copia de ${cuando(copia.guardada)}.` });
			await leer(id);
			await alRestaurar?.();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		} finally {
			ocupado = false;
		}
	}
</script>

{#if copias?.length === 0}
	<p>Todavía no hay ninguna. Se guarda una sola cada 30 minutos de juego.</p>
{:else if copias}
	<ul>
		{#each copias as copia (copia.numero)}
			<li>
				<span>
					<strong>{cuando(copia.guardada)}</strong>
					{#if copia.resumen}<small>{loQueTiene(copia.resumen)}</small>{/if}
				</span>
				<button
					class="boton boton--secundario"
					aria-disabled={ocupado}
					onclick={() => void restaurar(copia)}
				>
					Volver a esta copia
				</button>
			</li>
		{/each}
	</ul>
{/if}
{#if problema}<p class="problema" role="alert">{problema}</p>{/if}

<style>
	p {
		margin: 0;
		color: var(--texto-tenue);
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
	strong::first-letter {
		text-transform: uppercase;
	}
	strong {
		display: inline-block;
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.problema {
		color: var(--error);
		font-weight: 600;
	}
</style>

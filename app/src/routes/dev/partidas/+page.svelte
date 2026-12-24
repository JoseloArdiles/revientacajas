<script lang="ts">
	// Banco de pruebas del guardado (plan 6.5.7): las partidas de este equipo, sin las pantallas del
	// juego. Las pruebas de extremo a extremo usan el almacén de verdad desde `window.partidas`.
	import { onMount } from 'svelte';
	import { descargar, nombreDeArchivo } from '#lib/archivos.ts';
	import * as diario from '#lib/diario/diario.ts';
	import { diarioEntero } from '#lib/diario/exportar.ts';
	import { almacen, type EnLista } from '#lib/partidas/almacen.ts';
	import * as partida from '#lib/partidas/partida.ts';
	import type { PartidaAbierta } from '#lib/partidas/partida.ts';

	let lista = $state<EnLista[]>([]);
	let abierta = $state.raw<PartidaAbierta | undefined>();
	let estado = $state('');
	let mensaje = $state('');

	async function hacer(trabajo: () => Promise<unknown>) {
		mensaje = '';
		try {
			await trabajo();
		} catch (e) {
			mensaje = e instanceof Error ? e.message : String(e);
		}
		lista = await (await almacen()).lista();
	}

	async function usar(nueva: PartidaAbierta) {
		abierta = nueva;
		estado = nueva.guardado.estado;
		nueva.guardado.alCambiar = () => (estado = nueva.guardado.estado);
		await nueva.jugar({ tipo: 'Entrar' });
	}

	async function cerrar() {
		await abierta?.cerrar();
		abierta = undefined;
	}

	async function importar() {
		const importada = await (await almacen()).importar();
		if (importada) await partida.crearImportada(importada);
	}

	const exportar = async (id: string) =>
		(await almacen()).exportar(id, nombreDeArchivo(abierta?.motor.vista().perfil.alias ?? id));

	async function exportarDiario() {
		const { motor, diario } = abierta!;
		const nombre = nombreDeArchivo(motor.vista().perfil.alias);
		await descargar(`diario-${nombre}`, await diarioEntero(diario));
	}

	onMount(async () => {
		Object.assign(window, { partidas: { almacen: await almacen(), ...partida, ...diario } });
		await hacer(async () => {});
	});
</script>

<main id="contenido">
	<h1>Partidas guardadas</h1>
	<p>
		{#if abierta}
			Abierta: <strong>{abierta.motor.id}</strong> (<span data-testid="estado">{estado}</span>)
			<button class="boton boton--secundario" onclick={() => hacer(cerrar)}>Cerrar</button>
			<button class="boton boton--secundario" onclick={() => hacer(exportarDiario)}>
				Exportar diario
			</button>
		{:else}
			<button
				class="boton boton--principal"
				onclick={() => hacer(async () => usar(await partida.nuevaPartida()))}
			>
				Nueva partida
			</button>
			<button class="boton boton--secundario" onclick={() => hacer(importar)}>Importar</button>
		{/if}
	</p>
	<ul>
		{#each lista as { id, resumen, problema, guardada } (id)}
			<li>
				{id}: {resumen?.perfil.alias ?? problema} · {new Date(guardada).toLocaleString('es')}
				<button
					class="boton boton--secundario"
					disabled={!!abierta}
					onclick={() => hacer(async () => usar(await partida.abrirPartida(id)))}
				>
					Abrir
				</button>
				<button class="boton boton--secundario" onclick={() => hacer(() => exportar(id))}>
					Exportar
				</button>
			</li>
		{:else}
			<li>No hay ninguna.</li>
		{/each}
	</ul>
	<p role="status">{mensaje}</p>
</main>

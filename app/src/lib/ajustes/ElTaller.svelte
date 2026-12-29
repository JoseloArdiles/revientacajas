<script lang="ts">
	// El taller: escribir y compilar Rust de verdad. Solo en la aplicación de escritorio, que es la que puede usar el
	// compilador del equipo.
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { cuantasPropuestas, estadoTaller, exportarPropuestas, type EstadoTaller } from '#lib/taller.ts';
	import Ajuste from './Ajuste.svelte';
	import { FICHAS } from './fichas.ts';

	const QUE_HAY: Record<EstadoTaller['tipo'], string> = {
		Listo: 'Preparado: puedes escribir, compilar y probar.',
		SinRust: 'No se ha encontrado Rust en este equipo. En el taller te decimos cómo instalarlo.',
		RustAntiguo: 'Tu Rust es anterior a la 1.85: hay que actualizarlo con `rustup update`.',
		FaltaObjetivo: 'Rust está instalado, pero falta preparar el taller. Se hace allí, con un botón.'
	};

	let estado = $state.raw<EstadoTaller>();
	let problema = $state('');
	/** Las respuestas que funcionan y el juego no conocía (2.4.5). */
	let propuestas = $state(0);
	const lasQueHay = $derived(
		propuestas === 1 ? '1 respuesta que funciona' : `${propuestas} respuestas que funcionan`
	);
	if (esEscritorio()) {
		cuantasPropuestas().then((n) => (propuestas = n), console.error);
		estadoTaller().then(
			(e) => (estado = e),
			(e) => (problema = String(e instanceof Error ? e.message : e))
		);
	}

	async function exportar() {
		try {
			if ((await exportarPropuestas()) === 'guardado') avisos.poner({ tipo: 'exito', titulo: 'Propuestas exportadas' });
		} catch (e) {
			console.error(e);
			avisos.poner({
				tipo: 'aviso',
				titulo: 'No se han podido exportar.',
				texto: 'Comprueba que hay espacio en la carpeta elegida y vuelve a intentarlo.'
			});
		}
	}
</script>

{#if !esEscritorio()}
	<p>
		En el taller se escribe Rust y se compila de verdad, con el compilador de tu equipo. Solo está en la
		aplicación de escritorio: el navegador no puede compilar.
	</p>
	<p><a class="boton boton--secundario" href="/escritorio">Ver la versión de escritorio</a></p>
{:else}
	<p role="status">
		{#if problema}{problema}{:else if estado}{QUE_HAY[estado.tipo]}{:else}Mirando qué hay instalado…{/if}
	</p>
	<p><a class="boton boton--secundario" href="/taller">Ir al taller</a></p>
{/if}

{#each FICHAS.taller ?? [] as { fichas }, i (i)}
	{#each fichas as ficha (ficha.id)}
		{#if ficha.haceFalta?.() !== false}<Ajuste {ficha} />{/if}
	{/each}
{/each}

{#if propuestas > 0}
	<h3>Respuestas que el juego no conocía</h3>
	<p>
		Has encontrado {lasQueHay} y que no está{propuestas === 1 ? '' : 'n'} en los planos. Se quedan en este equipo: si
		quieres que se añadan al juego, expórtalas y envía el archivo a quien lo mantiene.
	</p>
	<p>
		<button class="boton boton--secundario" onclick={() => void exportar()}>
			<Icono nombre="exportar" />Exportar propuestas
		</button>
	</p>
{/if}

<style>
	p {
		max-width: 60ch;
	}
</style>

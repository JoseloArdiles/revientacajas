<script lang="ts">
	// El taller: escribir y compilar Rust de verdad. Solo en la aplicación de escritorio, que es la que puede usar el
	// compilador del equipo.
	import { esEscritorio } from '#lib/plataforma.ts';
	import { estadoTaller, type EstadoTaller } from '#lib/taller.ts';

	const QUE_HAY: Record<EstadoTaller['tipo'], string> = {
		Listo: 'Preparado: puedes escribir, compilar y probar.',
		SinRust: 'No se ha encontrado Rust en este equipo. En el taller te decimos cómo instalarlo.',
		RustAntiguo: 'Tu Rust es anterior a la 1.85: hay que actualizarlo con `rustup update`.',
		FaltaObjetivo: 'Rust está instalado, pero falta preparar el taller. Se hace allí, con un botón.'
	};

	let estado = $state.raw<EstadoTaller>();
	let problema = $state('');
	if (esEscritorio()) {
		estadoTaller().then(
			(e) => (estado = e),
			(e) => (problema = String(e instanceof Error ? e.message : e))
		);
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

<style>
	p {
		max-width: 60ch;
	}
</style>

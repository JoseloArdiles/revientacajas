<script lang="ts">
	// Información: qué versión es, de quién es cada cosa y, en el escritorio, si hay otra más nueva.
	import { buscarActualizacion, instalarAlCerrar, type VersionNueva } from '#lib/actualizaciones.ts';
	import { errorVisto } from '#lib/diario/errores.ts';
	import { INFORMAR, REPOSITORIO } from '#lib/enlaces.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { cargarWasm } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { VERSION_TEMPRANA } from '#lib/version.ts';

	let nucleo = $state('');
	void cargarWasm().then((version) => (nucleo = version));

	const datosDeUso = $derived(juego.abierta?.datosDeUso);

	let nueva = $state.raw<VersionNueva | null>();
	let busqueda = $state('');
	let ocupado = $state(false);

	async function hacer(que: () => Promise<string>) {
		if (ocupado) return;
		ocupado = true;
		busqueda = '';
		try {
			busqueda = await que();
		} catch (e) {
			busqueda = e instanceof Error ? e.message : String(e);
			errorVisto('P28-12');
		} finally {
			ocupado = false;
		}
	}

	const buscar = () =>
		hacer(async () => {
			nueva = await buscarActualizacion();
			return nueva ? `Hay una versión nueva: ${nueva.version}.` : 'Tienes la última versión.';
		});

	const instalar = () =>
		hacer(async () => {
			await instalarAlCerrar();
			nueva = null;
			return 'Descargada. Se instalará al cerrar el juego.';
		});
</script>

<dl>
	<div>
		<dt>Versión</dt>
		<dd>{VERSION_TEMPRANA ? `Versión temprana ${VERSION_TEMPRANA}` : 'Revientacajas'}{nucleo ? `. Núcleo ${nucleo}` : ''}</dd>
	</div>
	<div>
		<dt>Compilador de referencia</dt>
		<dd>rustc 1.100.0: los errores y las salidas del juego son los suyos.</dd>
	</div>
	<div>
		<dt>Privacidad</dt>
		<dd>
			Sin cuentas. Tu partida se guarda solo en este equipo.
			{#if datosDeUso}
				Los datos de uso solo se comparten si tú lo eliges (ahora: {datosDeUso.estado.comparte ? 'Sí' : 'No'}).
			{/if}
			<a href="/privacidad">Leer la política de privacidad</a>
		</dd>
	</div>
	<div>
		<dt>Licencia</dt>
		<dd>
			El código, MIT o Apache-2.0. Los textos y los retos, CC BY-SA 4.0, con sus fragmentos de código bajo la
			licencia del código.
		</dd>
	</div>
</dl>

{#if esEscritorio()}
	<p class="botones">
		<button class="boton boton--secundario" aria-disabled={ocupado} onclick={() => void buscar()}>
			Buscar actualizaciones
		</button>
		{#if nueva}
			<button class="boton boton--principal" aria-disabled={ocupado} onclick={() => void instalar()}>
				Instalar al cerrar
			</button>
		{/if}
	</p>
	<p role="status">{busqueda}</p>
{/if}

<ul>
	<li><a href="/creditos">Créditos y licencias</a></li>
	<li><a href={INFORMAR} rel="external">Informar de un problema</a></li>
	<li><a href={REPOSITORIO} rel="external">Cómo está hecho: el código del juego</a></li>
</ul>

<style>
	dl {
		display: grid;
		gap: var(--esp-4);
		margin: var(--esp-4) 0;
	}
	dt {
		font-weight: 600;
	}
	dd {
		max-width: 60ch;
		margin: 0;
		color: var(--texto-tenue);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	ul {
		display: grid;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
</style>

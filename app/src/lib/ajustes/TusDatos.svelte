<script lang="ts">
	// Tus datos (plan 3.12.11): llevarse una copia, volver a otra, borrar y recuperar. Todo está en este equipo.
	import { goto } from '$app/navigation';
	import { descargar, nombreDeArchivo } from '#lib/archivos.ts';
	import { guardarSesiones, seGuarda } from '#lib/diario/diario.ts';
	import { diarioEntero } from '#lib/diario/exportar.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Interruptor from '#lib/interfaz/Interruptor.svelte';
	import Borradas from '#lib/partidas/Borradas.svelte';
	import Borrar from '#lib/partidas/Borrar.svelte';
	import Copias from '#lib/partidas/Copias.svelte';
	import { exportarPartida } from '#lib/partidas/exportar.ts';
	import Importar from '#lib/partidas/Importar.svelte';
	import type { Permanencia } from '#lib/partidas/navegador.ts';
	import { almacen, type EnLista } from '#lib/partidas/almacen.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { cabeServiceWorker } from '#lib/sin-conexion.ts';
	import { cambios } from './cambios.svelte.ts';

	const id = $derived(juego.abierta?.motor.id);
	const alias = $derived(juego.vista?.perfil.alias ?? '');

	let permanencia = $state<Permanencia>();
	let actual = $state.raw<EnLista>();
	let borrando = $state(false);
	let borradas: Borradas;
	/** Solo se descarga si esta compilación trae los datos de uso (`PUBLIC_DATOS_USO`). */
	const cargarUso = import.meta.env.PUBLIC_DATOS_USO
		? () => import('#lib/datos-uso/EnAjustes.svelte')
		: undefined;
	const datosDeUso = $derived(juego.abierta?.datosDeUso);
	/**
	 * Lo mismo, con el service worker. La bandera es la de `conServiceWorker` y va escrita aquí a propósito: así, en una
	 * compilación que no lo lleva, este trozo no llega ni a publicarse.
	 */
	const cargarGuardarElJuego =
		import.meta.env.VITE_SERVICE_WORKER === 'si' && cabeServiceWorker()
			? () => import('./GuardarElJuego.svelte')
			: undefined;

	const COMO_SE_GUARDA: Record<Permanencia, string> = {
		permanente: 'Este navegador guarda tus partidas de forma permanente.',
		puede_borrarse:
			'Tu navegador puede borrar las partidas si se queda sin espacio. Guarda una copia de vez en cuando.',
		sin_almacenamiento:
			'Este navegador no deja guardar partidas en esta ventana (pasa en modo incógnito). Abre el juego en una ventana normal.'
	};

	// En el escritorio, las partidas son archivos: nadie los borra por su cuenta.
	if (!esEscritorio()) {
		void import('#lib/partidas/navegador.ts').then(async (m) => (permanencia = await m.permanencia()));
	}

	const pedir = () =>
		cambios.hacer(async () => {
			const { pedirPermanencia } = await import('#lib/partidas/navegador.ts');
			permanencia = await pedirPermanencia();
			if (permanencia !== 'permanente') {
				throw new Error('El navegador ha preferido no prometerlo. Exporta una copia de vez en cuando.');
			}
		}, 'Hecho: este navegador ya no borrará tus partidas.');

	async function preguntarSiBorrar() {
		await juego.abierta?.guardado.ya().catch(() => {});
		actual = (await (await almacen()).lista()).find((p) => p.id === id);
		borrando = actual !== undefined;
	}

	// Lo que dice el interruptor se lee una vez por partida: solo se cambia aquí.
	let conDiario = $derived(id !== undefined && seGuarda(id));
	const guardarElDiario = (si: boolean) =>
		cambios.hacer(
			async () => {
				if (!juego.abierta) return;
				if (!(await guardarSesiones(juego.abierta.motor.id, si))) {
					throw new Error('El navegador no deja guardarlo.');
				}
				conDiario = si;
				// Lo que ya se ha jugado en esta sesión también cuenta.
				if (si) await juego.abierta.diario.guardar();
			},
			si ? 'El diario se guarda desde ahora.' : 'El diario ya no se guarda, y lo que había se ha borrado.'
		);

	const exportarDiario = () =>
		cambios.hacer(async () => {
			if (!juego.abierta) return;
			const archivo = await diarioEntero(juego.abierta.diario);
			await descargar(`diario-${nombreDeArchivo(alias)}`, archivo);
		}, 'Diario exportado.');
</script>

<div class="partes">
	<section aria-labelledby="t-copia">
		<h3 id="t-copia">Llévate una copia</h3>
		<p>Tu partida se guarda sola en este equipo. Con un archivo puedes seguirla en otro.</p>
		<p class="botones">
			{#if id}
				<button class="boton boton--secundario" onclick={() => void exportarPartida(id, alias)}>
					<Icono nombre="exportar" />Exportar progreso
				</button>
			{/if}
			<Importar alImportar={() => void goto('/')} />
		</p>
		{#if permanencia}
			<p class="tenue">{COMO_SE_GUARDA[permanencia]}</p>
			{#if permanencia === 'puede_borrarse'}
				<p>
					<button class="boton boton--texto" onclick={() => void pedir()}>
						Pedir al navegador que guarde la partida
					</button>
				</p>
			{/if}
		{/if}
	</section>

	{#if id}
		<section aria-labelledby="t-copias">
			<h3 id="t-copias">Copias automáticas</h3>
			<Copias {id} />
		</section>
	{/if}

	{#if cargarGuardarElJuego}
		{#await cargarGuardarElJuego() then { default: GuardarElJuego }}
			<section aria-labelledby="t-juego">
				<h3 id="t-juego">Guardar el juego en este equipo</h3>
				<GuardarElJuego bind:permanencia />
			</section>
		{/await}
	{/if}

	{#if cargarUso && datosDeUso}
		{#await cargarUso() then { default: EnAjustes }}
			<section aria-labelledby="t-uso">
				<h3 id="t-uso">Datos de uso</h3>
				<EnAjustes datos={datosDeUso} />
			</section>
		{/await}
	{/if}

	<section aria-labelledby="t-partidas">
		<h3 id="t-partidas">Partidas</h3>
		<p class="botones">
			<a class="boton boton--secundario" href="/partidas">Cambiar de partida</a>
			{#if id}
				<button class="boton boton--texto" onclick={() => void preguntarSiBorrar()}>
					<Icono nombre="papelera" />Borrar mi progreso
				</button>
			{/if}
		</p>
	</section>

	<section aria-labelledby="t-borradas">
		<h3 id="t-borradas">Partidas borradas</h3>
		<Borradas bind:this={borradas} />
	</section>

	{#if id}
		<section aria-labelledby="t-diario">
			<h3 id="t-diario">Diario de sesión</h3>
			<p class="tenue">
				Todo lo que haces mientras juegas, también lo que escribes, para estudiar después cómo ha ido. No sale de
				este equipo si no se lo das a alguien.
			</p>
			<div class="fila">
				<div class="texto">
					<span class="titulo" id="diario-guardar">Guardar el diario</span>
					<span class="tenue" id="diario-guardar-ayuda">
						Las 10 últimas sesiones. Sin esto solo existe la de ahora, y se pierde al recargar o al cerrar.
					</span>
				</div>
				<Interruptor
					aria-labelledby="diario-guardar"
					aria-describedby="diario-guardar-ayuda"
					bind:activo={() => conDiario, (si) => void guardarElDiario(si)}
				/>
			</div>
			<p>
				<button class="boton boton--texto" onclick={() => void exportarDiario()}>
					<Icono nombre="descargar" />Exportar diario de sesión
				</button>
			</p>
		</section>
	{/if}
</div>

{#if actual}
	<Borrar
		bind:abierto={borrando}
		partida={actual}
		alBorrar={async () => {
			await borradas.leer();
			await goto('/partidas');
		}}
	/>
{/if}

<style>
	.partes {
		display: grid;
		gap: var(--esp-5);
		margin-top: var(--esp-4);
	}
	section {
		display: grid;
		gap: var(--esp-3);
	}
	section + section {
		padding-top: var(--esp-5);
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	h3 {
		margin: 0;
		font-size: 1.25rem;
	}
	p {
		max-width: 60ch;
		margin: 0;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		max-width: none;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-6);
	}
	.texto {
		display: grid;
		gap: 2px;
		flex: 1 1 16rem;
		min-width: 0;
		max-width: 60ch;
	}
	.titulo {
		font-weight: 600;
		font-size: 1.125rem;
	}
</style>

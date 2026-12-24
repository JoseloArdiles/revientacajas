<script lang="ts">
	// «Ver cómo está hecho» (plan 6.5.11): el código de Rust que acaba de corregir la respuesta. Es el de verdad, sacado
	// del núcleo al compilar, así que lo que se aprende jugando se ve funcionando en el propio juego.
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import { leido } from '#lib/estado/lecturas.ts';
	import { comoEstaHecho, enGitHub, type Trozo } from '#lib/nucleo/como-esta-hecho.ts';
	import { cargarWasm, type TipoReto, type VistaCuerpo } from '#lib/nucleo/motor.ts';

	let { tipo }: { tipo: VistaCuerpo['tipo'] } = $props();

	/** Cómo se llama cada tipo en el contenido, que es como está apuntado su código. */
	const TIPOS: Record<VistaCuerpo['tipo'], TipoReto | undefined> = {
		OpcionMultiple: 'opcion_multiple',
		PredecirSalida: 'predecir_salida',
		Compila: 'compila',
		Hueco: 'rellenar_hueco',
		Ordenar: 'ordenar_lineas',
		Arreglar: 'arreglar_error',
		ElegirTipo: 'elegir_tipo',
		EncontrarBug: 'encontrar_bug',
		CompletarMatch: 'completar_match',
		Traza: 'traza',
		LeerFicha: 'leer_ficha',
		Senalar: 'senalar',
		Escribir: 'escribir_codigo',
		Pendiente: undefined
	};
	const cual = $derived(TIPOS[tipo]);

	let trozos = $state.raw<Trozo[]>();
	let version = $state('');
	let error = $state('');

	/** La función que hay dentro. Si no hay ninguna, es la rama de un `match`: la que recoge este tipo de reto. */
	const funcion = (trozo: Trozo) => /\bfn (\w+)/.exec(trozo.codigo)?.[1];

	/** Sin los espacios que lleva por estar dentro de otra cosa. */
	function sinSangria({ codigo }: Trozo): string {
		const lineas = codigo.split('\n');
		const sobran = Math.min(...lineas.filter((l) => l.trim()).map((l) => l.search(/\S/)));
		return lineas.map((l) => l.slice(sobran)).join('\n');
	}

	async function alAbrir(e: Event & { currentTarget: HTMLDetailsElement }) {
		if (!e.currentTarget.open || trozos || !cual) return;
		error = '';
		try {
			[trozos, version] = await Promise.all([comoEstaHecho(cual), cargarWasm()]);
			for (const trozo of trozos) leido({ tipo: 'FuncionNucleo', funcion: funcion(trozo) ?? cual });
		} catch (e) {
			console.error(e);
			error = 'No se ha podido descargar. Ciérralo y vuelve a abrirlo para intentarlo otra vez.';
		}
	}
</script>

{#if cual}
	<details ontoggle={alAbrir}>
		<summary>Ver cómo está hecho</summary>
		{#if error}
			<p role="alert">{error}</p>
		{:else if !trozos}
			<p role="status">Buscando el código…</p>
		{:else}
			<p>
				El juego también está escrito en Rust. Esto es lo que ha corregido tu respuesta; no hace falta entenderlo
				entero.
			</p>
			{#each trozos as trozo (trozo.archivo + trozo.desde)}
				{@const nombre = funcion(trozo)}
				<h4>
					{#if nombre}La función <code>{nombre}</code>{:else}La rama del <code>match</code> para este tipo de reto{/if}
				</h4>
				<CodigoLeible codigo={sinSangria(trozo)} etiqueta={`Código del juego: ${nombre ?? 'match'}`} />
				<p class="donde">
					<a href={enGitHub(trozo, version)} rel="external">
						{trozo.archivo}, líneas {trozo.desde} a {trozo.hasta}, en GitHub
					</a>
				</p>
			{/each}
		{/if}
	</details>
{/if}

<style>
	details {
		margin-top: var(--esp-3);
	}
	summary {
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) 0;
		color: var(--laton);
		font-weight: 600;
		cursor: pointer;
	}
	p {
		max-width: var(--medida);
		margin: var(--esp-1) 0 0;
	}
	h4 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1rem;
	}
	.donde {
		margin: var(--esp-2) 0 0;
		font-size: 1rem;
		overflow-wrap: anywhere;
	}
</style>

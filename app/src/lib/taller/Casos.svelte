<script lang="ts">
	// Los casos de ejemplo de un reto: lo que se llama o cómo se ejecuta el programa, y qué se espera. Un programa puede
	// recibir argumentos, leer archivos y variables de entorno, y avisar por la salida de error.
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import type { ProgramaVisible, PruebaVisible } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { cuantos, lista } from '#lib/textos.ts';
	import { comoSeTeclean } from './textos.ts';

	let { casos }: { casos: readonly PruebaVisible[] } = $props();

	/** El mismo archivo suele valer para varios casos: solo la primera vez está abierto. */
	const esNuevo = (i: number, [ruta, texto]: ProgramaVisible['archivos'][number]): boolean =>
		!casos
			.slice(0, i)
			.some((c) => c.programa?.archivos.some(([otra, suyo]) => otra === ruta && suyo === texto));
	const conArgumentos = $derived(casos.some((c) => c.programa?.argumentos.length));
	const lineas = (texto: string) => cuantos(texto.replace(/\n$/, '').split('\n').length, 'línea', 'líneas');
	/** Cada línea del código, con su sangría aparte. Si no cabe, se parte antes de un punto o tras un `(` o un `::`. */
	const lineasDeCodigo = (codigo: string) =>
		codigo
			.trim()
			.split('\n')
			.map((linea) => ({
				sangria: linea.search(/\S|$/),
				trozos: linea.trimStart().split(/(?<=\(|::)(?!\))|(?=\.\p{L})/u)
			}));
	const enCodigo = (textos: readonly string[]) => lista(textos.map((t) => `\`${t}\``));
</script>

<ul>
	{#each casos as { nombre, codigo, programa }, i (i)}
		<li>
			<Texto texto={nombre} />
			{#if codigo}
				<code class="llamada" translate="no">
					{#each lineasDeCodigo(codigo) as { sangria, trozos }, j (j)}
						<span style:--sangria="{sangria}ch"
							>{#each trozos as trozo, k (k)}{#if k > 0}<wbr />{/if}{trozo}{/each}</span
						>
					{/each}
				</code>
			{/if}
			{#if programa}
				{@const { argumentos, archivos, entorno, entrada, salida, errores_contienen, codigo_de_salida } = programa}
				{#if argumentos.length > 0}
					<span class="tenue">Se ejecuta con: <code translate="no">{comoSeTeclean(argumentos)}</code></span>
				{:else if conArgumentos}
					<span class="tenue">Se ejecuta sin argumentos.</span>
				{/if}
				{#if entorno.length > 0}
					<span class="tenue">
						{entorno.length === 1 ? 'Con la variable de entorno' : 'Con las variables de entorno'}
						<Texto texto={enCodigo(entorno.map(([nombre, valor]) => `${nombre}=${valor}`))} />
					</span>
				{/if}
				{#each archivos as archivo (archivo[0])}
					<details open={esNuevo(i, archivo)}>
						<summary>Puede leer <code translate="no">{archivo[0]}</code>: {lineas(archivo[1])}</summary>
						<SalidaTerminal salida={{ texto: archivo[1], panico: false }} />
					</details>
				{/each}
				{#if entrada}
					<span class="tenue">Se teclea:</span>
					<SalidaTerminal salida={{ texto: entrada, panico: false }} />
				{/if}
				{#if salida}
					<span class="tenue">Tiene que salir:</span>
					<SalidaTerminal salida={{ texto: salida, panico: false }} />
				{:else if salida === ''}
					<span class="tenue">Por la salida normal, nada.</span>
				{/if}
				{#if errores_contienen.length > 0}
					<span class="tenue">
						Por la salida de error, un texto que lleve <Texto texto={enCodigo(errores_contienen)} />.
					</span>
				{/if}
				{#if codigo_de_salida !== 0}
					<span class="tenue">Código de salida: <code translate="no">{codigo_de_salida}</code></span>
				{/if}
			{/if}
		</li>
	{/each}
</ul>

<style>
	ul {
		display: grid;
		gap: var(--esp-4);
		margin: 0 0 var(--esp-4);
		padding-left: 1.5rem;
	}
	.llamada {
		display: block;
		margin-top: var(--esp-1);
		overflow-wrap: anywhere;
	}
	/* Lo que no cabe sigue debajo, más adentro que el principio de su línea. */
	.llamada > span {
		display: block;
		padding-left: calc(var(--sangria) + 2ch);
		text-indent: -2ch;
	}
	.tenue {
		display: block;
		margin-top: var(--esp-1);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	details {
		margin-top: var(--esp-1);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		color: var(--texto-tenue);
		font-size: 1rem;
		cursor: pointer;
	}
</style>

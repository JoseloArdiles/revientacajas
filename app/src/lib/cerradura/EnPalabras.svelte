<script lang="ts" module>
	import type { Ficha, Respuesta, VistaCuerpo } from '#lib/nucleo/motor.ts';

	/** ¿Se puede leer aquí? Las líneas y el orden se ven mejor en su sitio, con su marca. */
	export const seDice = (respuesta: Respuesta): boolean =>
		[
			'Opcion',
			'Opciones',
			'Compila',
			'NoCompila',
			'Texto',
			'Huecos',
			'Zonas',
			'Bug',
			'Brazos',
			'Tipos',
			'Programa'
		].includes(respuesta.tipo);
</script>

<script lang="ts">
	// Una respuesta escrita con palabras: «La respuesta» del resultado, y la que se eligió.
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import { conEnsayo } from './ensayo.ts';
	import { lineaDeFicha } from './huecos.ts';
	import SalidaTerminal from './SalidaTerminal.svelte';

	interface Props {
		cuerpo: VistaCuerpo;
		/** El código del reto, para decir en qué línea va cada cosa. */
		fichas: readonly Ficha[];
		respuesta: Respuesta;
	}
	let { cuerpo, fichas, respuesta }: Props = $props();

	const esEnsayo = conEnsayo();

	const opciones = $derived.by((): string[] => {
		if (cuerpo.tipo !== 'OpcionMultiple') return [];
		const cuales =
			respuesta.tipo === 'Opcion'
				? [respuesta.indice]
				: respuesta.tipo === 'Opciones'
					? respuesta.indices
					: [];
		return cuales.flatMap((i) => cuerpo.opciones[i] ?? []);
	});
	/** Lo que va en cada hueco o en cada zona. Un arreglo que se elige también son zonas. */
	const zonas = $derived.by((): string[] => {
		if (respuesta.tipo === 'Huecos' || respuesta.tipo === 'Zonas') return respuesta.valores;
		if (respuesta.tipo === 'Brazos') return respuesta.patrones;
		if (cuerpo.tipo !== 'Arreglar' || respuesta.tipo !== 'Opcion') return [];
		return cuerpo.arreglos[respuesta.indice] ?? [];
	});
	/** Cómo se llama cada una. En un arreglo, por su línea, que es lo que se ve en el código. */
	const nombreDe = (i: number): string =>
		cuerpo.tipo === 'Arreglar'
			? `Línea ${lineaDeFicha(fichas, cuerpo.zonas[i]?.desde ?? 0)}`
			: `${respuesta.tipo === 'Brazos' ? 'Brazo' : 'Hueco'} ${i + 1}`;
	/** Con qué mensaje se detiene, si se preguntaba. */
	const mensaje = $derived(
		cuerpo.tipo === 'PredecirSalida' && respuesta.tipo === 'Texto' && respuesta.mensaje !== undefined
			? cuerpo.mensajes[respuesta.mensaje]
			: undefined
	);
	const salida = $derived.by(() => {
		if (respuesta.tipo === 'Texto') return respuesta;
		if (cuerpo.tipo === 'PredecirSalida' && respuesta.tipo === 'Opcion') {
			return cuerpo.salidas[respuesta.indice];
		}
		if (cuerpo.tipo === 'Compila' && respuesta.tipo === 'Compila') {
			return cuerpo.salidas[respuesta.salida];
		}
		return undefined;
	});
	/** Los tipos se leen donde se escriben: en su `let`. */
	const conTipos = $derived(
		cuerpo.tipo === 'ElegirTipo' && respuesta.tipo === 'Tipos'
			? cuerpo.filas.map((f, i) => `let ${f.variable}: ${respuesta.por_fila[i]} = ${f.valor};`).join('\n')
			: ''
	);
	const motivo = $derived(
		cuerpo.tipo === 'Compila' && respuesta.tipo === 'NoCompila'
			? cuerpo.motivos[respuesta.motivo]
			: undefined
	);
</script>

{#each zonas as valor, i (i)}
	<p>
		{zonas.length > 1 ? `${nombreDe(i)}: ` : ''}{#if valor.trim()}<code
				translate="no">{valor}</code
			>{:else}nada{/if}
	</p>
{/each}
{#if respuesta.tipo === 'Bug'}
	<p>Línea {respuesta.linea}: <code translate="no">{respuesta.arreglo.trim()}</code></p>
{/if}
{#if conTipos}<CodigoLeible codigo={conTipos} etiqueta="Cada dato con su tipo" />{/if}
{#if respuesta.tipo === 'Programa'}
	<CodigoLeible codigo={respuesta.texto} etiqueta="Un programa que vale" />
{/if}
{#each opciones as opcion (opcion)}
	<p><strong><Texto texto={opcion} /></strong></p>
{/each}
{#if motivo !== undefined}
	<p>
		<strong>No compila</strong>{respuesta.tipo === 'NoCompila' && respuesta.linea
			? `, por la línea ${respuesta.linea}`
			: ''}: <Texto texto={motivo} />
	</p>
{:else if salida}
	<p>
		{#if cuerpo.tipo === 'Compila'}<strong>Sí, compila</strong>, y esto{:else}Esto{/if} es lo que
		{esEnsayo() ? 'dice cargo test' : 'imprime'}:
	</p>
	<SalidaTerminal {salida} />
	{#if mensaje}<p>Y se detiene con <code lang="en" translate="no">{mensaje}</code></p>{/if}
{/if}

<style>
	p {
		margin: 0 0 var(--esp-1);
	}
	code {
		overflow-wrap: anywhere;
	}
</style>

<script lang="ts">
	// Los sonidos del juego, los de verdad, uno a uno: con lo que tienen que parecer escrito al lado.
	//
	// Lleva su propio camino hasta los altavoces, con los volúmenes por defecto, y no lo abre hasta que se le da a un botón:
	// el motor de la página es el que miden las pruebas.
	import { SONIDO_POR_DEFECTO } from '#lib/audio/ajustes-sonido.ts';
	import { cargar, elegirFormato } from '#lib/audio/formato.ts';
	import { Grafo } from '#lib/audio/grafo.ts';
	import { MANIFIESTO } from '#lib/audio/manifiesto.ts';
	import { mezclar } from '#lib/audio/mezcla.ts';
	import type { Capa } from '#lib/audio/musica.ts';
	import { SONIDOS } from '#lib/audio/sonidos.ts';
	import type { Archivos, Bus, Formato, IdEfecto, Trozo } from '#lib/audio/tipos.ts';
	import { DE_VEZ_EN_CUANDO, DEL_DIAL, EFECTOS_NUEVOS, REMATE } from './descripciones.ts';

	let { lugares }: { lugares: Record<string, string> } = $props();

	let abierto: Promise<{ contexto: AudioContext; grafo: Grafo; formato: Formato }> | undefined;
	const sonidos = new Map<Archivos, Promise<AudioBuffer | undefined>>();

	function abrir() {
		abierto ??= (async () => {
			const contexto = new AudioContext();
			const grafo = new Grafo(contexto);
			grafo.mezclar(mezclar(SONIDO_POR_DEFECTO, { silenciado: false, delante: true, leyendo: false }), 0);
			return { contexto, grafo, formato: await elegirFormato(contexto) };
		})();
		return abierto;
	}

	async function oir(archivos: Archivos, bus: Bus, trozos: Trozo[], cual: number) {
		const { contexto, grafo, formato } = await abrir();
		if (!sonidos.has(archivos)) sonidos.set(archivos, cargar(contexto, archivos, formato));
		const sonido = await sonidos.get(archivos);
		if (sonido) grafo.tocar(sonido, bus, trozos[cual]!);
	}

	const efecto = (id: IdEfecto) => {
		const paquete = MANIFIESTO.paquetes.find((p) => p.efectos[id])!;
		return { archivos: paquete.archivos, trozos: paquete.efectos[id]! };
	};
	const remate = MANIFIESTO.lugares.p00?.musica?.capas?.remate;
	const deSerie = efecto('dial_trinquete');
	const delDial = (id: string) => {
		const trozos = MANIFIESTO.dial?.sonidos[id];
		return trozos ? { archivos: MANIFIESTO.dial!.archivos, trozos } : deSerie;
	};
</script>

{#snippet fila(nombre: string, que: string, archivos: Archivos, bus: Bus, trozos: Trozo[])}
	<li>
		<p><strong>{nombre}</strong>. {que}</p>
		{#each trozos as trozo, cual (cual)}
			{@const visible = `${cual + 1} · ${trozo.duracion.toLocaleString('es', { maximumFractionDigits: 2 })} s`}
			<button
				class="boton boton--secundario"
				aria-label="Oír {nombre}, grabación {visible}"
				onclick={() => void oir(archivos, bus, trozos, cual)}
			>
				{visible}
			</button>
		{/each}
	</li>
{/snippet}

<section>
	<h2>Los del juego, uno a uno</h2>
	<p>Estos son los de verdad, con los volúmenes por defecto. Al lado está escrito lo que tienen que parecer.</p>
	<h3>Efectos que faltaban por poner</h3>
	<ul>
		{#each Object.entries(EFECTOS_NUEVOS) as [id, que] (id)}
			{@const { archivos, trozos } = efecto(id as IdEfecto)}
			{@render fila(id, que, archivos, SONIDOS[id as IdEfecto].bus, trozos)}
		{/each}
	</ul>
	<h3>El dial</h3>
	<ul>
		{#each Object.entries(DEL_DIAL) as [id, que] (id)}
			{@const { archivos, trozos } = delDial(id)}
			{@render fila(id, que, archivos, SONIDOS.dial_trinquete.bus, trozos)}
		{/each}
	</ul>
	<h3>La música, por capas</h3>
	<p>
		Se oye arriba, en «Lugar y música»: elige un lugar del juego y ve de «Plano» a «Caja, 0 de 4» y a «Caja, 2 de 4». Cada
		instrumento entra al empezar un compás, sin saltos. Con «Apertura» se calla todo, y con el efecto <code>cerca_cae</code> suena
		el remate. Para compararla con la pieza entera, quita «Música que crece con las ruedas».
	</p>
	<ul>
		{#if remate}{@render fila('El remate de la apertura', REMATE, remate, 'musica', [{ inicio: 0, duracion: 8 }])}{/if}
	</ul>
	<p>Lo primero que suena en cada lugar, lo que entra con la primera rueda y lo que entra a mitad de la caja:</p>
	<ul>
		{#each Object.entries(MANIFIESTO.lugares).filter(([, l]) => l.musica?.capas?.base) as [lugar, { musica }] (lugar)}
			<li>
				<strong>{lugares[lugar] ?? lugar}</strong>.
				{['base', 'armonia', 'melodia'].map((capa) => musica!.entradas![capa as Capa]).filter(Boolean).join('; ')}.
			</li>
		{/each}
	</ul>
	<h3>Lo que se oye de vez en cuando</h3>
	<p>En el juego sale uno cada 8 a 25 segundos por encima del ambiente, más cerca o más lejos y por un lado o por el otro.</p>
	{#each Object.entries(DE_VEZ_EN_CUANDO) as [lugar, suyos] (lugar)}
		{@const sueltos = MANIFIESTO.lugares[lugar]!.sueltos!}
		<h4>{lugares[lugar] ?? lugar}</h4>
		<ul>
			{#each sueltos.sonidos as { id, trozos } (id)}
				{@render fila(id, suyos[id] ?? 'Sin describir.', sueltos.archivos, 'ambiente', trozos)}
			{/each}
		</ul>
	{/each}
</section>

<style>
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		margin-bottom: 1rem;
	}
	p {
		max-width: 42rem;
		margin: 0 0 0.25rem;
	}
	button {
		margin: 0 0.25rem 0.25rem 0;
	}
</style>

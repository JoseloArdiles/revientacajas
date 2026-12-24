<script lang="ts">
	// Los atajos de teclado (P31, plan 4.2.6 y 4.11.4), agrupados por dónde funcionan. Se abre con `?` o con F1.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import Dialogo from './Dialogo.svelte';
	import Interruptor from './Interruptor.svelte';
	import { paneles } from './paneles.svelte.ts';

	/** Las teclas de cada uno: una lista son teclas que hacen lo mismo; con `+`, a la vez. */
	const GRUPOS: { donde: string; atajos: [string[], string][] }[] = [
		{
			donde: 'En todo el juego',
			atajos: [
				[['Escape'], 'Cerrar lo que está abierto o, si no hay nada, abrir la pausa'],
				[['?', 'F1'], 'Ver estos atajos'],
				[['M'], 'Silenciar o devolver el sonido']
			]
		},
		{
			donde: 'En la cerradura',
			atajos: [
				[['1', '6'], 'Elegir esa opción, de la primera a la sexta'],
				[['Intro'], 'Probar la combinación'],
				[['N'], 'No lo sé todavía'],
				[['P'], 'Pedir una pista al Tuerto'],
				[['S'], 'Cambiar la seguridad'],
				[['L'], 'Ver la lámina paso a paso, o cerrarla'],
				[['C'], 'Abrir el Cuaderno']
			]
		},
		{
			donde: 'En la lámina',
			atajos: [
				[['←', '→'], 'Paso atrás y paso adelante'],
				[['Espacio'], 'Reproducir o pausar. Sobre un botón, lo pulsa'],
				[['T'], 'Cambiar entre el dibujo y la tabla'],
				[['Inicio', 'Fin'], 'Ir al principio o hasta el final']
			]
		},
		{
			donde: 'En otras pantallas',
			atajos: [
				[['←', '→'], 'Pasar las páginas del plan del Jefe'],
				[['T'], 'Ver el llavero como tabla'],
				[['/'], 'Buscar en el Cuaderno'],
				[['Escape'], 'Saltar la animación de la apertura: sirve cualquier tecla']
			]
		},
		{
			donde: 'Al escribir código',
			atajos: [
				[['Ctrl+Intro'], 'Compilar y probar'],
				[['Escape', 'Tab'], 'Salir del editor: primero una y después la otra']
			]
		}
	];
</script>

{#snippet tecla(nombre: string)}
	{#each nombre.split('+') as parte, i (i)}
		{#if i > 0}{' + '}{/if}<kbd>{parte}</kbd>
	{/each}
{/snippet}

<Dialogo
	bind:abierto={() => paneles.abierto === 'atajos', (v) => (paneles.abierto = v ? 'atajos' : undefined)}
	titulo="Atajos de teclado"
	ancho="largo"
>
	<div class="interruptor">
		<div>
			<strong id="una-tecla">Atajos de una tecla</strong>
			<p id="una-tecla-ayuda">
				Desactívalos si chocan con tu lector de pantalla o con tu programa de voz. Escape, Intro, las flechas y F1
				funcionan siempre.
			</p>
		</div>
		<Interruptor
			activo={ajustes.valores.atajos}
			aria-labelledby="una-tecla"
			aria-describedby="una-tecla-ayuda"
			alCambiar={(atajos) => ajustes.cambiar({ atajos })}
		/>
	</div>
	<div class="grupos">
		{#each GRUPOS as { donde, atajos } (donde)}
			<section>
				<h3>{donde}</h3>
				<dl>
					{#each atajos as [teclas, que] (que)}
						<div>
							<dt>
								{#each teclas as nombre, i (i)}
									{#if i > 0}<span>{nombre === '6' ? 'a' : nombre === 'Tab' ? 'y' : 'o'}</span>{/if}
									{@render tecla(nombre)}
								{/each}
							</dt>
							<dd>{que}</dd>
						</div>
					{/each}
				</dl>
			</section>
		{/each}
	</div>
	{#snippet botones()}
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (paneles.abierto = undefined)}>
			Cerrar
		</button>
	{/snippet}
</Dialogo>

<style>
	.interruptor {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-2) var(--esp-5);
	}
	.interruptor > div {
		flex: 1 1 18rem;
	}
	p {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.grupos {
		columns: 22rem 2;
		column-gap: var(--esp-6);
	}
	section {
		margin-top: var(--esp-5);
		break-inside: avoid;
	}
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	dl {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
	}
	dl > div {
		display: grid;
		grid-template-columns: 8.5rem minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-3);
	}
	dt {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}
	dd {
		margin: 0;
	}
	/* Una tecla de baquelita. */
	kbd {
		display: inline-grid;
		place-items: center;
		min-width: 2rem;
		min-height: 2rem;
		padding: 0 0.5rem;
		border-radius: 6px;
		background: linear-gradient(var(--baquelita-luz), var(--baquelita) 30%);
		box-shadow: 0 3px 0 var(--sombra-chapa);
		color: var(--marfil-esfera);
		font-family: var(--fuente-texto);
		font-size: 1rem;
		font-weight: 600;
		line-height: 1.2;
	}
	:global(:root[data-contraste='alto']) kbd {
		border: 2px solid var(--texto);
		background: var(--esmalte);
		color: var(--texto);
		box-shadow: none;
	}
</style>

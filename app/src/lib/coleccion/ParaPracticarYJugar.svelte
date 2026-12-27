<script lang="ts">
	// «Para practicar y jugar», en la trastienda (P35, plan 4.10.1): la entrada a lo que no es la historia. Cada fila dice
	// qué hay y, si ya se puede entrar, tiene su botón.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { NombreIcono } from '#lib/interfaz/iconos.ts';
	import { esEscritorio } from '#lib/plataforma.ts';

	interface Fila {
		icono: NombreIcono;
		titulo: string;
		nota: string;
		/** Sin él, la nota dice qué falta para poder entrar. */
		boton?: [texto: string, ruta: string];
	}

	const sereno = $derived(juego.vista?.hoy.contrarreloj);
	const hayLlaves = $derived.by(() => {
		void juego.vista;
		return juego.motor.llavero().some((ll) => ll.se_practica);
	});

	const filas = $derived.by((): Fila[] => {
		const todas: Fila[] = [
			{
				icono: 'llave',
				titulo: 'La mesa de trabajo',
				...(hayLlaves
					? {
							nota: 'Practica una llave, o las de una parada, sin alarmas ni botín.',
							boton: ['Practicar una llave', '/practica']
						}
					: { nota: 'La primera llave se talla en la Estación del Norte.' })
			},
			{
				icono: 'cuaderno',
				titulo: 'Láminas del Cuaderno',
				nota: 'Vuelve a ver las que ya conoces, paso a paso.',
				boton: ['Ver las láminas', '/cuaderno/laminas']
			},
			{
				icono: 'taquilla',
				titulo: 'La máquina del Tuerto',
				nota: 'Una noche con las reglas del juego de terminal.',
				boton: ['Jugar en la máquina', '/clasico']
			}
		];
		if (sereno) {
			const faltan = sereno.llaves_que_faltan;
			todas.push({
				icono: 'luna',
				titulo: 'La ronda del sereno',
				...(faltan > 0
					? { nota: `La ronda usa llaves pulidas. ${faltan === 1 ? 'Te falta' : 'Te faltan'} ${faltan}.` }
					: { nota: 'Diez ruedas a la luz de un farol.', boton: ['Empezar una ronda', '/contrarreloj'] })
			});
		}
		todas.push(
			esEscritorio()
				? {
						icono: 'lapiz',
						titulo: 'El taller',
						nota: 'Escribe y compila tu código.',
						boton: ['Ir al taller', '/taller']
					}
				: {
						icono: 'candado',
						titulo: 'El taller',
						nota: 'El taller compila tu código en tu ordenador. Está en la versión de escritorio. Mientras tanto, cada reto tiene «Abrir en el Playground oficial».',
						boton: ['Ver la versión de escritorio', '/escritorio']
					}
		);
		return todas;
	});
</script>

<section aria-labelledby="titulo-jugar">
	<h2 id="titulo-jugar">Para practicar y jugar</h2>
	<ul>
		{#each filas as { icono, titulo, nota, boton } (titulo)}
			<li>
				<Icono nombre={icono} />
				<div>
					<h3>{titulo}</h3>
					<p>{nota}</p>
				</div>
				{#if boton}<a class="boton boton--secundario" href={boton[1]}>{boton[0]}</a>{/if}
			</li>
		{/each}
	</ul>
</section>

<style>
	section {
		display: grid;
		gap: var(--esp-3);
		container-type: inline-size;
	}
	h2,
	h3,
	p,
	ul {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
	}
	h3 {
		font-size: 1.125rem;
	}
	ul {
		display: grid;
		gap: var(--esp-3);
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		max-width: none;
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	li > :global(svg) {
		color: var(--laton);
	}
	p {
		color: var(--texto-tenue);
	}
	/* Sin sitio al lado, el botón va debajo y a lo ancho. */
	@container (max-width: 38rem) {
		li {
			grid-template-columns: auto minmax(0, 1fr);
		}
		li > a {
			grid-column: 1 / -1;
			margin-top: var(--esp-1);
			justify-content: center;
		}
	}
</style>

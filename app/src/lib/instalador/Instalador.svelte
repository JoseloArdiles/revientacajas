<script lang="ts">
	// Descargar e instalar la versión de Windows (P33): el botón, la huella y qué hacer cuando Windows avisa. Mientras no
	// haya instalador publicado, lo dice y la guía se queda en general.
	import Icono from '#lib/interfaz/Icono.svelte';
	import Orden from '#lib/taller/Orden.svelte';
	import type { Descarga } from './instalador.ts';

	let { descarga }: { descarga?: Descarga | undefined } = $props();
</script>

<section aria-labelledby="titulo-llevarsela">
	<h2 id="titulo-llevarsela">Cómo conseguirla</h2>
	<p>Es para Windows 10 y 11, y ocupa como mucho 60 MB.</p>
	{#if descarga}
		<p>
			<a class="boton boton--principal" href={descarga.url} rel="external">
				<Icono nombre="descargar" />Descargar para Windows
				<span class="solo-lector">({descarga.archivo}, 60 MB como mucho)</span>
			</a>
		</p>
	{:else}
		<p>Todavía no se puede descargar: cuando esté, el botón saldrá aquí.</p>
	{/if}
	<ul>
		<li>Hace falta un Windows de 64 bits. En Mac, en Linux y en el móvil se juega en la web.</li>
		<li>No hace falta ser administrador: se instala solo para tu usuario.</li>
		<li>
			Para el taller, además, Rust 1.85 o posterior. Es gratis y, si no lo tienes, el juego te dice cómo ponerlo. Para
			todo lo demás no hace falta.
		</li>
	</ul>
</section>

<section aria-labelledby="titulo-huella">
	<h2 id="titulo-huella">Comprueba la descarga</h2>
	<p>
		La huella (en inglés, <i lang="en">hash</i>) SHA-256 es un número de 64 cifras y letras que sale de leer el archivo
		entero. Si cambia un solo byte, sale otra muy distinta. Por eso, si la de tu archivo es la que se publica aquí, ha
		llegado entero y nadie lo ha cambiado por el camino.
	</p>
	{#if descarga}
		<p>La huella de <b translate="no">{descarga.archivo}</b> es:</p>
		<p><code class="huella" translate="no">{descarga.huella}</code></p>
	{/if}
	<ol>
		<li>Descarga el instalador, pero no lo abras todavía.</li>
		<li>Abre el menú Inicio, escribe «PowerShell» y pulsa Intro.</li>
		{#if descarga}
			<li>
				Copia esta orden, pégala allí y pulsa Intro:
				<Orden orden={descarga.orden} />
			</li>
			<li>
				Si contesta <code lang="en">True</code>, es el mismo archivo y puedes abrirlo. Si contesta
				<code lang="en">False</code>, bórralo y descárgalo otra vez desde aquí.
			</li>
		{:else}
			<li>
				Escribe esta orden con el nombre de tu archivo y pulsa Intro:
				<Orden orden={'Get-FileHash "$HOME\\Downloads\\nombre-del-instalador.exe"'} />
			</li>
			<li>
				Compara lo que sale debajo de <code lang="en">Hash</code> con la huella que se publicará aquí. Da igual que las
				letras vayan en mayúscula. Si no son iguales, borra el archivo y descárgalo otra vez.
			</li>
		{/if}
	</ol>
	<p>Si lo guardaste en otra carpeta, cambia lo que va entre comillas en <code>Get-FileHash</code>.</p>
	{#if descarga}
		<p>
			La misma huella está en <a href={descarga.version} rel="external">la página de esta versión en GitHub</a>.
		</p>
	{/if}
</section>

<section aria-labelledby="titulo-aviso">
	<h2 id="titulo-aviso">Si Windows avisa al abrirla</h2>
	<p>
		El instalador no lleva todavía un certificado, que es donde Windows mira quién publica un programa. Al abrirlo puede
		salir una ventana azul, «Windows protegió su PC». La pone <span class="entera">SmartScreen</span>, y no quiere decir
		que haya encontrado un virus: dice que no conoce el programa.
	</p>
	<ol>
		<li>Comprueba antes la huella. Si no coincide, no sigas.</li>
		<li>En la ventana azul, pulsa «Más información».</li>
		<li>
			Mira el nombre de la aplicación: tiene que ser el del archivo que has descargado{#if descarga},
				<b translate="no">{descarga.archivo}</b>{/if}. Como editor pondrá «Editor desconocido».
		</li>
		<li>Pulsa «Ejecutar de todas formas».</li>
	</ol>
	<p>
		El navegador también puede avisar al descargar. En Edge, abre el menú del archivo, el de los tres puntos, y elige
		«Conservar».
	</p>
	<p>
		Si no sale «Ejecutar de todas formas», tu Windows solo deja abrir programas con certificado. No apagues esa
		protección por un juego: en la web se juega igual, menos el taller.
	</p>
</section>

<style>
	section {
		margin-top: var(--esp-5);
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.375rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	:is(ul, ol) {
		display: grid;
		gap: var(--esp-2);
		margin: 0 0 var(--esp-3);
		padding-left: 1.5rem;
	}
	/* Son palabras larguísimas, de 64 letras la huella: se parten donde haga falta para que quepan en un móvil. */
	:is(.huella, b) {
		overflow-wrap: anywhere;
	}
	.entera {
		hyphens: none;
	}
</style>

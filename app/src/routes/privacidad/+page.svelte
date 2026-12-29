<script lang="ts">
	// La política de privacidad (P37; esquema en el plan, 6.11.6). Primero un resumen, después los apartados y dentro de
	// ellos el detalle. Lleva el mismo número de versión que la pregunta: si cambia lo que se comparte, se vuelve a
	// preguntar.
	//
	// BORRADOR: falta la dirección de contacto (`enlaces.ts`) y la revisión de DO07. Sin las dos cosas no se compila con
	// `PUBLIC_DATOS_USO`.
	import { CONSENTIMIENTO } from '#lib/datos-uso/consentimiento.ts';
	import { PRIVACIDAD_FACIL } from '#lib/datos-uso/privacidad-facil.ts';
	import { CONTACTO_PRIVACIDAD, REPOSITORIO } from '#lib/enlaces.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';

	const FECHA = '27 de diciembre de 2026';
	const CON_DATOS = !!import.meta.env.PUBLIC_DATOS_USO;

	const SE_COMPARTE: [string, string][] = [
		['Al empezar', 'Si la pantalla es estrecha, media o ancha, la dificultad y los ajustes que cambian las reglas, y por dónde vas, en tramos: «de 1 a 2 paradas».'],
		['Las ruedas', 'Qué reto era, si encajó, qué respuesta conocida elegiste, tu seguridad si la dijiste, qué pistas pediste y cuánto tardaste.'],
		['Las explicaciones y las láminas', 'Si leíste la ficha del Escribano y cuánto la tuviste delante, qué lámina abriste y desde dónde, cuántos pasos viste y si abriste el mensaje original.'],
		['Las cajas y las paradas', 'Cuándo empiezan y terminan, las alarmas, y el botín en tramos.'],
		['El resto del juego', 'Los planes del Jefe, los repasos, las insignias, las compras en el mercado y las ayudas que aceptas.'],
		['El taller, en el escritorio', 'Qué encargo era, cuántas veces compilaste, si pasó las pruebas y los códigos de los errores, como E0382. Nunca tu código.'],
		['Los fallos del juego', 'El número del error y en qué pantalla salió, y cuánto tardó el juego en estar listo.']
	];

	const NUNCA: [string, string][] = [
		['Quién eres', 'Tu alias, tu trato, tu silueta, tu pañuelo o tu título.'],
		['Lo que escribes', 'Respuestas tecleadas, código, búsquedas del Cuaderno. De una respuesta tecleada solo se sabe si encajó.'],
		['Lo que sale de tus programas', 'Mensajes de rustc, resultados o rutas de tus archivos.'],
		['Tu partida', 'Ni el archivo, ni su número, ni nada con lo que se pueda reconstruir.'],
		['Tus ajustes de presentación y de accesibilidad', 'Tamaño del texto, contraste, animaciones, subtítulos, sonido y los demás.'],
		['Si has programado antes', 'La respuesta de «Antes de subir al tren» solo sirve para recomendarte una dificultad.'],
		['Cuándo juegas', 'Ni la fecha ni la hora: solo los segundos desde que empezó la sesión. El servidor apunta el día en que llega.'],
		['Desde dónde juegas', 'País, ciudad, idioma, navegador, zona horaria o el modelo de tu equipo.'],
		['Que no quieres compartir', 'Decir «Ahora no» o apagar el ajuste no se le cuenta a nadie.']
	];

	const CUANTO: [string, string][] = [
		['Lo enviado, en el servidor', '180 días. Se borra solo o, antes, cuando tú lo borras.'],
		['Las copias de seguridad del servidor', 'Hasta 7 días más.'],
		['Los totales de cada mes', 'Como mucho 3 años. Ya no llevan número de sesión, así que no se puede separar lo de nadie.'],
		['Lo que espera para salir, en tu equipo', 'Como mucho 14 días. Si apagas el ajuste, se borra al momento.'],
		['La copia de lo enviado, en tu equipo', '180 días. Se va si borras lo enviado, la partida o los datos del navegador.']
	];

	const DERECHOS: [string, string][] = [
		['Decidir y cambiar de idea', 'El interruptor de Ajustes, Tus datos. Al apagarlo deja de salir nada en ese momento.'],
		['Ver lo enviado y llevártelo', '«Lo que se ha enviado», también en Ajustes, con «Descargar lo enviado».'],
		['Borrarlo', '«Borrar lo enviado», en la misma pantalla. También se puede pedir por escrito, con los números de sesión del archivo descargado. Por escrito, la respuesta llega como mucho en 10 días hábiles.'],
		['Reclamar', 'Ante la Autoridad Nacional de Protección de Datos Personales (Perú), la Agencia Española de Protección de Datos (España) o la autoridad de tu país.']
	];
</script>

<svelte:head><title>Privacidad. Revientacajas</title></svelte:head>

{#snippet detalle(cosas: [string, string][])}
	<dl>
		{#each cosas as [que, como] (que)}
			<div>
				<dt>{que}</dt>
				<dd>{como}</dd>
			</div>
		{/each}
	</dl>
{/snippet}

<header>
	<Placa titulo="Privacidad" detalle="Versión {CONSENTIMIENTO}, {FECHA}" />
	<a href="/">Volver a la portada</a>
</header>

<main id="contenido">
	<section class="resumen" aria-labelledby="t-resumen">
		<h2 id="t-resumen">En cinco líneas</h2>
		<ul>
			<li>No hay cuentas: no pedimos tu nombre ni tu correo.</li>
			<li>Tu partida se guarda solo en este equipo.</li>
			<li>Los datos de uso solo se comparten si tú lo eliges, y van sin tu nombre.</li>
			<li>Nunca sale lo que escribes: ni tus respuestas ni tu código.</li>
			<li>Puedes ver, descargar y borrar lo enviado, y dejar de compartir cuando quieras.</li>
		</ul>
		{#if !CON_DATOS}
			<p><strong>En esta versión los datos de uso están apagados: no se comparte ni se pregunta nada.</strong></p>
		{/if}
	</section>

	{#if ajustes.valores.lecturaFacil}
		{@render facil()}
		<details>
			<summary>Ver el texto completo, con las tablas</summary>
			<div class="completo">{@render completo()}</div>
		</details>
	{:else}
		{@render completo()}
	{/if}
</main>

{#snippet contacto()}
	{#if CONTACTO_PRIVACIDAD}
		Para cualquier cosa de esta página, escribe a
		<a href="mailto:{CONTACTO_PRIVACIDAD}">{CONTACTO_PRIVACIDAD}</a>.
	{:else}
		La dirección de contacto se publicará aquí antes de encender los datos de uso.
	{/if}
{/snippet}

{#snippet facil()}
	{#each PRIVACIDAD_FACIL as { id, titulo, texto } (id)}
		<!-- Sin nombre: con el texto completo abierto habría dos regiones que se llaman igual. -->
		<section>
			<h2>{titulo}</h2>
			{#each texto as parrafo (parrafo)}<p>{parrafo}</p>{/each}
			{#if id === 'quien'}<p>{@render contacto()}</p>{/if}
			<EnVozAlta texto={texto.join(' ')} que={titulo} />
		</section>
	{/each}
{/snippet}

{#snippet completo()}
	<section aria-labelledby="t-quien">
		<h2 id="t-quien">Quién es responsable</h2>
		<p>
			JoseloArdiles, que hace Revientacajas desde Perú.
			{@render contacto()}
		</p>
	</section>

	<section aria-labelledby="t-no">
		<h2 id="t-no">Lo que no recogemos</h2>
		<p>
			Ni cuentas, ni correo, ni nombre, ni ubicación. No hay publicidad, ni <i lang="en">cookies</i> de otras
			empresas, ni analítica de terceros.
		</p>
		<p>
			El proyecto no guarda tu IP. Cloudflare, que lleva la web hasta tu equipo, la usa para la conexión y para su
			regla contra abusos; si una petición se bloquea, su panel la enseña al responsable durante 31 días.
		</p>
		<p>
			«Leer en voz alta» usa las voces de tu sistema, y siempre que puede, una que esté en tu equipo. Si no hay ninguna en
			español, tu navegador puede pedirla fuera: a quien la ofrece le llega el texto que se lee, que es del juego y no
			tuyo.
		</p>
	</section>

	<section aria-labelledby="t-equipo">
		<h2 id="t-equipo">Lo que guarda tu equipo</h2>
		<p>
			Tus partidas, tus ajustes, el diario de cada partida y, durante 30 días, las partidas que borras. Está ahí para
			que puedas seguir jugando, y no se envía a ningún sitio. Si compartes datos de uso, también lo que espera para
			salir y una copia de lo que ha salido.
		</p>
	</section>

	<section aria-labelledby="t-uso">
		<h2 id="t-uso">Los datos de uso</h2>
		<p>
			Sirven para mejorar los retos, la dificultad y las explicaciones, y para encontrar fallos del juego. Se
			preguntan una vez por partida, después del prólogo, y hasta que dices que sí no sale nada.
		</p>
		<h3>Lo que se comparte</h3>
		{@render detalle(SE_COMPARTE)}
		<h3>Lo que nunca se comparte</h3>
		{@render detalle(NUNCA)}
		<h3>Cómo viaja</h3>
		<p>
			Cada vez que juegas, lo que se envía lleva un número de sesión al azar, distinto cada vez. No dice quién eres,
			pero con pocas personas jugando dos sesiones podrían parecerse tanto que se adivinara que son de la misma. Por
			eso lo tratamos como datos personales.
		</p>
		<p>
			No se usan para decidir nada sobre ti, ni para hacer un perfil tuyo, ni para publicidad. No se venden ni se
			ceden a nadie. Compartirlos o no compartirlos no cambia nada en el juego.
		</p>
		<p>
			Puede que la recogida esté cerrada aunque veas la pregunta: el juego lo sabe al primer envío, y entonces te lo
			dice y no envía nada más.
		</p>
	</section>

	<section aria-labelledby="t-porque">
		<h2 id="t-porque">Por qué podemos hacerlo</h2>
		<p>
			Porque tú lo aceptas. Tu equipo apunta qué día aceptaste y qué versión de este texto; con lo enviado va solo el
			número de esa versión.
		</p>
	</section>

	<section aria-labelledby="t-edad">
		<h2 id="t-edad">La edad</h2>
		<p>
			Para compartir datos de uso hay que tener 16 años o más, y se confirma con una casilla. Para jugar no hace
			falta ninguna edad.
		</p>
	</section>

	<section aria-labelledby="t-quienmas">
		<h2 id="t-quienmas">Quién más interviene</h2>
		<p>
			Cloudflare, Inc. (Estados Unidos) lleva la web del juego y guarda los datos de uso por encargo del proyecto, en
			servidores de la Unión Europea. Su contrato de tratamiento de datos incluye las cláusulas tipo de la Unión
			Europea para lo que salga de ella.
		</p>
	</section>

	<section aria-labelledby="t-cuanto">
		<h2 id="t-cuanto">Cuánto tiempo se guarda</h2>
		{@render detalle(CUANTO)}
	</section>

	<section aria-labelledby="t-derechos">
		<h2 id="t-derechos">Lo que puedes hacer</h2>
		{@render detalle(DERECHOS)}
		<p>
			Lo único que une lo enviado contigo son los números de sesión que guarda tu equipo. Si se pierden, porque cambias
			de equipo o borras los datos del navegador, nadie puede saber qué era tuyo, tampoco el proyecto. Se borrará solo a
			los 180 días.
		</p>
		<p>Al borrar tu partida puedes borrar también lo que enviaste desde ella.</p>
	</section>

	<section aria-labelledby="t-seguridad">
		<h2 id="t-seguridad">Seguridad</h2>
		<p>
			Todo viaja cifrado (HTTPS) y solo el responsable puede entrar en la base de datos. Si algún fallo te afectara, se
			contaría en esta página. El código del juego y el del servidor están en
			<a href={REPOSITORIO} rel="external">el repositorio</a>: cualquiera puede comprobar lo que aquí se dice.
		</p>
	</section>

	<section aria-labelledby="t-escritorio">
		<h2 id="t-escritorio">En el escritorio</h2>
		<p>
			Vale todo lo anterior. El taller compila tu código en tu equipo y nunca lo envía. «Buscar actualizaciones»
			pregunta a GitHub, y los enlaces a otras webs se abren en tu navegador.
		</p>
	</section>

	<section aria-labelledby="t-cambios">
		<h2 id="t-cambios">Si esto cambia</h2>
		<p>
			Cambiarán el número y la fecha de arriba. Si algún día se quisiera compartir algo más, se te volverá a preguntar
			antes, y mientras no contestes no saldrá nada.
		</p>
	</section>
{/snippet}

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-5);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	header a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		font-weight: 600;
		cursor: pointer;
	}
	.completo {
		display: grid;
		gap: var(--esp-6);
		padding-top: var(--esp-4);
	}
	main {
		display: grid;
		gap: var(--esp-6);
		max-width: 48rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	section {
		min-width: 0;
	}
	.resumen {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.5rem;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.1875rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	section > :last-child {
		margin-bottom: 0;
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0 0 var(--esp-3);
		padding-left: var(--esp-5);
	}
	dl {
		display: grid;
		margin: 0 0 var(--esp-3);
	}
	dl div {
		display: grid;
		grid-template-columns: minmax(0, 14rem) minmax(0, 1fr);
		gap: 0 var(--esp-4);
		padding: var(--esp-3) 0;
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	dt {
		font-weight: 600;
	}
	dd {
		margin: 0;
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.resumen {
			padding: var(--esp-4);
		}
		dl div {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>

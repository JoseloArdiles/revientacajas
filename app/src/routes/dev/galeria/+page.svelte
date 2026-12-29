<script lang="ts">
	// La galería del kit de la interfaz (plan 4.12.1): cada pieza en todos sus estados. Solo existe en desarrollo
	// (ver `+page.ts`). Los mandos de arriba cambian el modo, el tamaño del texto, las animaciones y el contraste.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import type { Contraste } from '#lib/estado/catalogo.ts';
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import Ruedas from '#lib/cerradura/Ruedas.svelte';
	import { parte, proporcion } from '#lib/expediente/medidas.ts';
	import Rail from '#lib/expediente/Rail.svelte';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import ComoSeVe from '#lib/interfaz/ComoSeVe.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Etiqueta from '#lib/interfaz/Etiqueta.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { ICONOS, type NombreIcono } from '#lib/interfaz/iconos.ts';
	import Interruptor from '#lib/interfaz/Interruptor.svelte';
	import Logo from '#lib/interfaz/Logo.svelte';
	import Papel from '#lib/interfaz/Papel.svelte';
	import Pausa from '#lib/interfaz/Pausa.svelte';
	import { PERSONAJES } from '#lib/interfaz/personajes.ts';
	import Piloto, { type EstadoPiloto } from '#lib/interfaz/Piloto.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import Pilotos from '#lib/interfaz/Pilotos.svelte';
	import Plaquita from '#lib/interfaz/Plaquita.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import Regulador from '#lib/interfaz/Regulador.svelte';
	import Sello from '#lib/interfaz/Sello.svelte';
	import Telegrama from '#lib/interfaz/Telegrama.svelte';
	import Cargando from '#lib/interfaz/Cargando.svelte';
	import SelloNuevo from '#lib/cuaderno/SelloNuevo.svelte';
	import Sellos from '#lib/cuaderno/Sellos.svelte';
	import type { Personaje, VistaRueda } from '#lib/nucleo/motor.ts';
	import Disco from '#lib/plano/Disco.svelte';
	import Edificio from '#lib/plano/Edificio.svelte';

	const PILOTOS: [EstadoPiloto, string][] = [
		['apagado', 'Apagado'],
		['verde', 'Conforme'],
		['ambar', 'Aviso'],
		['ocupado', 'Ocupado'],
		['rojo', 'Alarma']
	];
	const CONTRASTES: [Contraste, string][] = [
		['sistema', 'Como el sistema'],
		['si', 'Sí'],
		['no', 'No']
	];
	const SEGURIDADES = ['Lo sé', 'Creo que sí', 'Lo dudo'];
	const DISCOS = [
		['Terminada', { estado: 'terminada', abiertas: 4 }],
		['Estás aquí', { estado: 'abierta', abiertas: 2, actual: true }],
		['Disponible', { estado: 'abierta' }],
		['Convalidada', { estado: 'convalidada' }],
		['Cerrada', { estado: 'bloqueada' }],
		['Sin servicio todavía', { estado: 'sin_servicio' }]
	] as const;
	/** Una rueda en cada estado. */
	const RUEDAS: VistaRueda[] = [
		{ estado: 'Alineada' },
		{ estado: 'Fallada' },
		{ estado: 'EnEspera', vuelve_tras: 4 },
		{ estado: 'EnJuego' },
		{ estado: 'Alineada' },
		{ estado: 'PorJugar' }
	];
	/** Con menos de 10 casos, sin porcentaje. */
	const BARRAS = [
		['Ruedas a la primera', { cuantas: 3, total: 7 }],
		['Llaves pulidas', { cuantas: 9, total: 12 }]
	] as const;
	const NOMBRES = Object.keys(ICONOS) as NombreIcono[];
	const QUIENES = Object.keys(PERSONAJES) as Personaje[];

	let dialogo = $state(false);
	let pausa = $state(false);
	let compilando = $state(false);
	let calma = $state(false);
	let volumen = $state(80);
	let velocidad = $state(2);
	let encendidos = $state(1);
	let late = $state(0);
	let puestos = $state(0);

	const VELOCIDADES = ['0,5×', '0,75×', '1×', '1,5×', '2×'];

	function alarma() {
		encendidos = (encendidos % 3) + 1;
		late = 0;
		setTimeout(() => (late = encendidos === 3 ? 3 : 2));
	}

	function insignia() {
		puestos += 1;
		avisos.poner({
			tipo: 'insignia',
			titulo: `Insignia conseguida: Esta vez sí (${puestos})`,
			texto: 'Alinea una rueda que habías fallado.',
			accion: { texto: 'Ver insignia', hacer: () => {} }
		});
	}
</script>

<svelte:head><title>Galería del kit. Revientacajas</title></svelte:head>

<a class="saltar" href="#contenido">Saltar a la galería</a>

<Barra
	titulo="Galería del kit"
	detalle="Caja fuerte 2 de 4"
	bolsa={30}
	monedas={12500}
	pilotos={encendidos}
	{late}
>
	<button class="boton boton--icono" aria-label="Pausa" onclick={() => (pausa = true)}>
		<Icono nombre="pausa" />
	</button>
</Barra>

<main id="contenido" tabindex="-1">
	<section class="panel">
		<ComoSeVe />
		<div class="fila">
			<span id="l-contraste">Contraste alto</span>
			<div class="teclas" role="radiogroup" aria-labelledby="l-contraste">
				{#each CONTRASTES as [valor, nombre] (valor)}
					<label>
						<input
							type="radio"
							name="contraste"
							value={valor}
							checked={ajustes.valores.contraste === valor}
							onchange={() => ajustes.cambiar({ contraste: valor })}
						/>
						<span class="bola" aria-hidden="true"></span>{nombre}
					</label>
				{/each}
			</div>
		</div>
	</section>

	<section aria-labelledby="t-botones">
		<h2 id="t-botones">Botones</h2>
		<div class="fila" data-pieza="botones">
			<button class="boton boton--principal">Probar combinación</button>
			<button class="boton boton--secundario">Pedir pista al Tuerto</button>
			<button class="boton boton--peligro"><Icono nombre="error" tam={20} />Borrar mi progreso</button>
			<button class="boton boton--texto">Saltar el plan</button>
			<button class="boton boton--icono" aria-label="Copiar código"><Icono nombre="copiar" /></button>
			<button class="boton boton--icono" aria-label="Cerrar"><Icono nombre="quitar" /></button>
		</div>
		<div class="fila">
			<button
				class="boton boton--principal ancho"
				aria-busy={compilando}
				onclick={() => (compilando = !compilando)}
			>
				{compilando ? 'Compilando…' : 'Compilar y probar'}
			</button>
			<button class="boton boton--principal" aria-busy="true">Compilando…</button>
			<button class="boton boton--secundario" aria-busy="true">Guardando…</button>
			<button class="boton boton--principal" aria-disabled="true">Siguiente rueda</button>
			<button class="boton boton--secundario" disabled>Paso atrás</button>
			<button class="boton boton--peligro" disabled>Sustituir</button>
		</div>
	</section>

	<section aria-labelledby="t-mandos">
		<h2 id="t-mandos">Teclas, campos y mandos</h2>
		<div class="fila">
			<fieldset class="suelto">
				<legend>Tu seguridad (opcional)</legend>
				<div class="teclas">
					{#each SEGURIDADES as nombre, i (nombre)}
						<label>
							<input type="radio" name="seguridad" value={nombre} checked={i === 1} />
							<span class="bola" aria-hidden="true"></span>{nombre}
						</label>
					{/each}
				</div>
			</fieldset>
		</div>
		<div class="fila">
			<label class="con-campo">Tu alias <input class="campo" type="text" value="Gato" /></label>
			<label class="con-campo">
				La rueda
				<select class="campo"><option>1 de 5</option><option>2 de 5</option></select>
			</label>
			<label class="con-campo">
				Vacío <input class="campo" type="text" placeholder="Escribe aquí" />
			</label>
		</div>
		<div class="panel rejilla">
			<span class="rotulo" id="l-calma">Modo calma</span>
			<Interruptor bind:activo={calma} aria-labelledby="l-calma" />
			<span class="rotulo" id="l-subtitulos">Subtítulos de sonido</span>
			<Interruptor activo={true} aria-labelledby="l-subtitulos" />
			<span class="rotulo" id="l-mono">Audio en mono</span>
			<Interruptor activo={false} aria-labelledby="l-mono" disabled />
			<label class="rotulo" for="volumen">Volumen general</label>
			<Regulador
				id="volumen"
				bind:valor={volumen}
				paso={5}
				texto={(v) => `${v} %`}
				voz={(v) => `${v} por ciento`}
			/>
			<label class="rotulo" for="velocidad">Velocidad</label>
			<Regulador
				id="velocidad"
				bind:valor={velocidad}
				max={4}
				texto={(v) => VELOCIDADES[v] ?? ''}
				muescas
			/>
		</div>
	</section>

	<section aria-labelledby="t-placas">
		<h2 id="t-placas">Placas y pilotos</h2>
		<div class="fila">
			<Plaquita>Versión temprana 0.1</Plaquita>
			<Plaquita>Los hermanos Ferrán</Plaquita>
			<Sello texto="Conforme" tono="exito" />
			<Sello texto="No compila" />
			<Sello texto="Simplificado" />
		</div>
		<div class="fila" data-pieza="pilotos">
			{#each PILOTOS as [estado, nombre] (estado)}
				<span class="piloto"><Piloto {estado} />{nombre}</span>
			{/each}
		</div>
		<div class="fila">
			<Pilotos encendidos={0} />
			<Pilotos {encendidos} {late} />
			<Pilotos encendidos={3} />
			<button class="boton boton--secundario" onclick={alarma}>Que salte la alarma</button>
		</div>
	</section>

	<section aria-labelledby="t-ruedas">
		<h2 id="t-ruedas">Ruedas, pestillos y barras</h2>
		<div class="fila"><Ruedas ruedas={RUEDAS} /></div>
		<Pestillos />
		<div class="panel rejilla">
			{#each BARRAS as [nombre, cuenta] (nombre)}
				<span class="rotulo">{nombre}</span>
				<span class="con-cifra">
					<Rail {nombre} parte={parte(cuenta)} texto={proporcion(cuenta)} />
					<strong>{proporcion(cuenta)}</strong>
				</span>
			{/each}
		</div>
	</section>

	<section aria-labelledby="t-papel">
		<h2 id="t-papel">Papel</h2>
		<p>
			En la línea 5, <code>botin</code> se queda
			<Etiqueta
				definicion="Entregar la llave: el valor cambia de dueño y la variable de antes ya no se puede usar."
				>movido</Etiqueta
			>, y en la 6 lo intentas leer. Si solo hace falta mirar, mejor un
			<Etiqueta
				definicion="Un permiso para mirar o tocar algo sin quedárselo: `&` para mirar, `&mut` para cambiarlo."
				>préstamo</Etiqueta
			>.
		</p>
		<div class="papeles">
			<Papel sello="Artículo E0382" etiqueta="Ficha del Escribano">
				<h3>Esta vez no</h3>
				<p>Usted entregó <code>botin</code> en la línea 5 y pretende leerlo en la línea 6.</p>
			</Papel>
			<Papel sello="Conforme" conforme>
				<h3>Compila</h3>
				<p>Todo en regla. La llave sigue en su gancho.</p>
			</Papel>
			<Papel tipo="nota">
				<p>¿Y si le enseñas la taquilla, en vez de darle la llave?</p>
			</Papel>
			<Papel tipo="chuleta">
				<h3>Un caso parecido</h3>
				<p>Presta con <code>&amp;</code> lo que solo se va a mirar.</p>
				<p>Clona solo si de verdad hacen falta dos.</p>
			</Papel>
		</div>
	</section>

	<section aria-labelledby="t-avisos">
		<h2 id="t-avisos">Avisos breves</h2>
		<div class="fila">
			<button class="boton boton--secundario" onclick={insignia}>Una insignia</button>
			<button
				class="boton boton--secundario"
				onclick={() => avisos.poner({ tipo: 'exito', titulo: 'Progreso exportado' })}
			>
				Uno que se va solo
			</button>
		</div>
		<div class="telegramas-quietos">
			{#each [{ tipo: 'informacion', titulo: 'Hay una versión nueva', texto: 'Se instalará al cerrar el juego.', accion: { texto: 'Ver qué trae', hacer: () => {} } }, { tipo: 'exito', titulo: 'Progreso exportado: revientacajas-gato.json' }, { tipo: 'aviso', titulo: 'Queda poco sitio', texto: 'Exporta tu progreso por si acaso.' }, { tipo: 'insignia', titulo: 'Insignia conseguida: Esta vez sí', texto: 'Alinea una rueda que habías fallado.' }] as const as aviso (aviso.tipo)}
				<Telegrama {aviso} alCerrar={() => {}} />
			{/each}
		</div>
	</section>

	<section aria-labelledby="t-gente">
		<h2 id="t-gente">Quien habla</h2>
		<div class="papeles">
			{#each QUIENES as quien, i (quien)}
				<Bocadillo
					{quien}
					pequeno={i % 2 === 1}
					texto="La puerta no se abre a golpes: se escucha, y luego se gira."
				/>
			{/each}
		</div>
	</section>

	<section aria-labelledby="t-puertas">
		<h2 id="t-puertas">Diálogos y problemas</h2>
		<div class="fila">
			<button class="boton boton--secundario" onclick={() => (dialogo = true)}>Abrir un diálogo</button>
			<button class="boton boton--secundario" onclick={() => (pausa = true)}>Abrir la pausa</button>
		</div>
		<Problema titulo="No se ha podido cargar El Puerto">
			<p>Comprueba tu conexión.</p>
			{#snippet botones()}
				<button class="boton boton--principal">Volver a intentarlo</button>
				<button class="boton boton--secundario">Volver al plano</button>
			{/snippet}
		</Problema>
	</section>

	<section aria-labelledby="t-iconos">
		<h2 id="t-iconos">Iconos</h2>
		<ul class="iconos">
			{#each NOMBRES as nombre (nombre)}
				<li><Icono {nombre} /><Icono {nombre} tam={20} /><span>{nombre}</span></li>
			{/each}
		</ul>
	</section>

	<section id="sellos" aria-labelledby="t-sellos">
		<h2 id="t-sellos">El álbum del golpe del día</h2>
		<!-- Los cuarenta de la primera tirada y unos cuantos de la segunda. -->
		<Sellos sellos={[...Array(43).keys()].map((i) => (i % 40) + 1)} />
		<h3>Al terminar un golpe del día</h3>
		<SelloNuevo numero={12} segunda={false} />
	</section>

	<section aria-labelledby="t-carga">
		<h2 id="t-carga">Mientras se espera</h2>
		<Cargando texto="Abriendo tu partida…" />
	</section>

	<section aria-labelledby="t-logo">
		<h2 id="t-logo">El logo y el plano</h2>
		<div class="fila">
			<div class="logo"><Logo /></div>
			<div class="logo reducido"><Logo version="reducido" /></div>
		</div>
		<ul class="iconos">
			{#each DISCOS as [nombre, disco], i (nombre)}
				<li><Disco parada={i + 4} {...disco} />{nombre}</li>
			{/each}
		</ul>
		<div class="fila">
			{#each [...Array(16).keys(), 'banco' as const] as parada (parada)}
				<div class="edificio"><Edificio {parada} encendido /></div>
			{/each}
		</div>
	</section>
</main>

<Dialogo bind:abierto={dialogo} titulo="¿Salir sin probar tu combinación?">
	<p>
		Tu combinación no se guardará. Las ruedas que ya
		<Etiqueta definicion="Una rueda alineada tiene su muesca debajo de la cerca.">alineaste</Etiqueta>
		se quedan como están.
	</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={() => (dialogo = false)}>Salir sin probar</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (dialogo = false)}>
			Seguir en la caja
		</button>
	{/snippet}
</Dialogo>

<Pausa bind:abierta={pausa} titulo="El Puerto" donde="Caja fuerte 2 de 4. Rueda 3 de 5." avisoSinProbar />

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-7);
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
		min-width: 0;
	}
	h2 {
		margin: 0;
		font-size: 1.5rem;
	}
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.25rem;
	}
	p {
		margin: 0;
	}
	p + p {
		margin-top: var(--esp-2);
	}
	.panel {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta);
	}
	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
	}
	.ancho {
		min-width: min(100%, 12.5rem);
	}
	.suelto {
		margin: 0;
		padding: 0;
		border: 0;
	}
	legend {
		padding: 0 0 var(--esp-1);
		color: var(--texto-tenue);
	}
	.con-campo {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		max-width: 100%;
		gap: var(--esp-1);
		font-weight: 600;
	}
	.con-campo .campo {
		width: 14rem;
		max-width: 100%;
		font-weight: 400;
	}
	.rejilla {
		display: grid;
		grid-template-columns: minmax(8rem, auto) minmax(0, 1fr);
		align-items: center;
		justify-items: start;
		gap: var(--esp-3) var(--esp-5);
	}
	.rejilla > :global(.regulador) {
		width: 100%;
	}
	.rotulo {
		font-weight: 600;
	}
	.con-cifra {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-3);
		width: min(100%, 24rem);
	}
	.piloto {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-2);
	}
	.papeles {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
		align-items: start;
		gap: var(--esp-5);
	}
	.telegramas-quietos {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 26rem));
		align-items: start;
		gap: var(--esp-4);
	}
	.iconos {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
		gap: var(--esp-2) var(--esp-4);
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: 1rem;
	}
	.iconos li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
	}
	.logo {
		width: min(100%, 30rem);
	}
	.logo.reducido {
		width: 11rem;
		color: var(--laton);
	}
	.edificio {
		width: 5rem;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.rejilla {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>

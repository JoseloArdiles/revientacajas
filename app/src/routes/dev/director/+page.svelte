<script lang="ts">
	// Banco de pruebas del director de escena (plan 4.15.4 y 6.5.4). Solo existe en desarrollo (ver
	// `+page.ts`).
	//
	// Juega la caja de ejemplo del núcleo, o enseña eventos de muestra que en ella no salen, y va escribiendo
	// lo que el director manda: los pasos, los sonidos (aquí no suena nada) y los anuncios. Las pruebas de
	// extremo a extremo usan el director y el anunciador desde `window.escena`.
	import { onMount } from 'svelte';
	import { SONIDO_POR_DEFECTO, type AlarmaDistrito } from '#lib/audio/ajustes-sonido.ts';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { Director } from '#lib/director/director.ts';
	import { momentoDe, puesta, type Movimiento } from '#lib/director/puesta.ts';
	import {
		cargarMotor,
		minutosAhora,
		type Evento,
		type Motor,
		type Resultado,
		type VistaPartida
	} from '#lib/nucleo/motor.ts';
	import { jugar } from './jugar.ts';

	const MOVIMIENTOS: [Movimiento, string][] = [
		['completo', 'Completas'],
		['reducido', 'Reducidas'],
		['ninguno', 'Mínimas']
	];
	const ALARMAS: [AlarmaDistrito, string][] = [
		['timbre', 'Timbre'],
		['campanilla_suave', 'Campanilla suave'],
		['solo_visual', 'Solo visual']
	];
	const ALARMA_GENERAL: Evento[] = [
		{ tipo: 'PilotoEncendido', pilotos: 3 },
		{ tipo: 'AlarmaGeneral', bolsa_perdida: 20 }
	];
	/** Su nombre, lo que pasa y si es en la caja del distrito. */
	const MUESTRAS: [string, Evento[], boolean][] = [
		['Alarma general', ALARMA_GENERAL, false],
		['Alarma general del distrito', ALARMA_GENERAL, true],
		[
			'Caja del distrito',
			[
				{ tipo: 'BotinCobrado', monedas: 150, prima: 0 },
				{ tipo: 'CajaDistritoAbierta', parada: 5 },
				{ tipo: 'PestilloRetirado', parada: 5, dorado: false },
				{ tipo: 'ParadaAbierta', parada: 6 },
				{ tipo: 'RangoNuevo', rango: 7 }
			],
			true
		],
		[
			'Refuerzo de Reme',
			[
				{
					tipo: 'RefuerzoOfrecido',
					concepto: 'C05.4',
					guion: 'G05-mover-string',
					ejemplo: null,
					se_abre: true
				}
			],
			false
		],
		['Sello', [{ tipo: 'SelloPegado', sello: 12 }], false]
	];

	let motor: Motor | undefined;
	let director = $state.raw<Director | undefined>();
	let vista = $state.raw<VistaPartida | undefined>();
	let movimiento = $state<Movimiento>('completo');
	let alarmaDistrito = $state<AlarmaDistrito>('timbre');

	let estado = $state<'quieto' | 'en marcha' | 'esperando la manivela'>('quieto');
	/** Hay una explicación abierta: hasta cerrarla no se contesta a lo siguiente. */
	let leyendo = $state(false);
	let pasos = $state<string[]>([]);
	let sonidos = $state<string[]>([]);
	let anuncios = $state<string[]>([]);
	const listas = $derived<[string, string[]][]>([
		['Pasos', pasos],
		['Sonidos', sonidos],
		['Anuncios', anuncios]
	]);

	const abierta = $derived(vista?.en_juego?.abierta ?? false);
	const responde = $derived(!!director && !leyendo && !abierta && estado === 'quieto');

	onMount(() => {
		const voz = anunciador();
		const nuevo = new Director({
			anunciador: {
				decir: (texto) => {
					anuncios.push(texto);
					voz.decir(texto);
				}
			},
			alPaso: ({ evento, duracion }) => pasos.push(`${evento.tipo}, ${duracion} ms`),
			alSaltar: () => pasos.push('(se salta la animación)'),
			alEsperar: () => (estado = 'esperando la manivela'),
			alAcabar: () => (estado = 'quieto'),
			sonido: {
				tocar: (id, cual) => sonidos.push(cual === undefined ? id : `${id} (${cual})`),
				momento: (m) =>
					sonidos.push(
						m.tipo === 'caja' ? `música: caja, ${m.alineadas} de ${m.total}` : `música: ${m.tipo}`
					),
				fallo: () => sonidos.push('música: fallo'),
				leyendo: (si) => sonidos.push(si ? 'música: se aparta' : 'música: vuelve')
			}
		});
		let fuera = false;
		void cargarMotor().then((cargado) => {
			if (fuera) return;
			motor = cargado.motor;
			motor.despachar({ tipo: 'Entrar' }, minutosAhora());
			director = nuevo;
			empezar();
			Object.assign(window, { escena: { director: nuevo, voz } });
		});
		return () => {
			fuera = true;
			nuevo.cerrar();
		};
	});

	function empezar() {
		const primera = motor?.vista().cajas[0];
		if (!motor || !primera) return;
		const { id: caja, parada } = primera;
		vista = motor.despachar({ tipo: 'EmpezarCaja', parada, caja }, minutosAhora()).vista;
		leyendo = false;
		director?.cambiarDeSitio(momentoDe(vista));
	}

	function responder(como: 'bien' | 'mal' | 'no-lo-se') {
		const cerradura = vista?.en_juego?.cerradura;
		if (!motor || !vista || cerradura?.tipo !== 'Ruedas' || !cerradura.reto) return;
		const antes = vista;
		const resultado =
			como === 'no-lo-se'
				? motor.despachar({ tipo: 'NoLoSe', reto: cerradura.reto.id }, minutosAhora())
				: jugar(motor, vista, como, minutosAhora());
		vista = resultado.vista;
		leyendo = resultado.eventos.some((e) => e.tipo === 'ExplicacionLista');
		ensenar(resultado, antes);
	}

	function ensenarMuestra(eventos: Evento[], enElDistrito: boolean) {
		if (!vista) return;
		const despues = $state.snapshot(vista) as VistaPartida;
		if (enElDistrito && despues.en_juego?.caja) despues.en_juego.caja.clase = 'Distrito';
		ensenar({ eventos, vista: despues }, vista);
	}

	function ensenar(resultado: Pick<Resultado, 'eventos' | 'vista'>, antes: VistaPartida) {
		const { eventos, vista: despues } = resultado;
		pasos = [];
		sonidos = [];
		estado = 'en marcha';
		director?.encolar(
			puesta({
				eventos,
				antes,
				despues,
				movimiento,
				sonido: { ...SONIDO_POR_DEFECTO, alarmaDistrito },
				insignias: () => motor?.estuche() ?? []
			})
		);
	}

	function siguiente() {
		leyendo = false;
		director?.cerrarExplicacion();
	}
</script>

<main id="contenido" data-listo={director ? '' : undefined}>
	<h1>Banco de pruebas del director</h1>
	<p>Está <strong data-testid="estado">{estado}</strong>. Aquí no suena nada: se escribe lo que sonaría.</p>

	<section>
		<h2>La caja de ejemplo</h2>
		<button class="boton boton--secundario" disabled={!responde} onclick={() => responder('bien')}>
			Responder bien
		</button>
		<button class="boton boton--secundario" disabled={!responde} onclick={() => responder('mal')}>
			Responder mal
		</button>
		<button
			class="boton boton--secundario"
			disabled={!responde}
			onclick={() => responder('no-lo-se')}
		>
			No lo sé todavía
		</button>
		<button class="boton boton--secundario" disabled={!leyendo || abierta} onclick={siguiente}>
			Siguiente rueda
		</button>
		<button
			class="boton boton--secundario"
			disabled={estado !== 'esperando la manivela'}
			onclick={() => {
				estado = 'en marcha';
				director?.girarLaManivela();
			}}
		>
			Girar la manivela
		</button>
		<button
			class="boton boton--secundario"
			disabled={estado !== 'en marcha'}
			onclick={() => director?.saltar()}
		>
			Saltar la animación
		</button>
		<button class="boton boton--secundario" onclick={empezar}>Empezar otra vez</button>
	</section>

	<section>
		<h2>Muestras</h2>
		{#each MUESTRAS as [nombre, eventos, enElDistrito] (nombre)}
			<button
				class="boton boton--secundario"
				disabled={!director}
				onclick={() => ensenarMuestra(eventos, enElDistrito)}
			>
				{nombre}
			</button>
		{/each}
	</section>

	<section>
		<h2>Ajustes</h2>
		<label>
			Animaciones
			<select bind:value={movimiento}>
				{#each MOVIMIENTOS as [valor, nombre] (valor)}<option value={valor}>{nombre}</option>{/each}
			</select>
		</label>
		<label>
			Alarma del distrito
			<select bind:value={alarmaDistrito}>
				{#each ALARMAS as [valor, nombre] (valor)}<option value={valor}>{nombre}</option>{/each}
			</select>
		</label>
	</section>

	{#each listas as [titulo, lineas] (titulo)}
		<section>
			<h2>{titulo}</h2>
			<ol data-testid={titulo.toLowerCase()}>
				{#each lineas as linea, i (i)}<li>{linea}</li>{/each}
			</ol>
		</section>
	{/each}

	<p><a href="/">Volver a la portada</a></p>
</main>

<style>
	main {
		padding: 1rem;
	}
	section > :global(*) {
		margin: 0 0.5rem 0.5rem 0;
	}
	label {
		display: block;
	}
</style>

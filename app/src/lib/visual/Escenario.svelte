<script lang="ts">
	// El escenario de la lámina: el `<svg>` con la disposición del paso actual (plan 6.9.9).
	//
	// **Animación por diferencias.** Cada pieza conserva su `id` en todos los pasos (lo garantiza
	// el motor en Rust), y aquí se dibuja con `{#each ... (id)}`. Al cambiar de paso, Svelte no
	// rehace el dibujo: cambia el `transform` de las piezas que se mueven, y la transición de CSS
	// las desliza en 320 ms con la curva mecánica. Lo que aparece se funde; lo que desaparece, también.
	//
	// **Movimiento** (canon d.13 y K60):
	// - Completas: deslizar (320 ms) y fundir (200 ms).
	// - `data-movimiento="reducido"`: sin deslizar; lo nuevo aparece con un fundido de 120 ms.
	// - `data-movimiento="ninguno"`: sin ninguna animación.
	// - El nivel lo pone `tema-inicial.js`: con «Como el sistema», si el sistema pide menos
	//   movimiento, empieza en Reducidas (canon d.14). Si el atributo falta, aquí se hace lo mismo.
	// - El **halo** de lo que cambió es fijo y está en los tres niveles: no es movimiento, es la
	//   información de qué cambió.
	// - Si se avanza durante una animación, se salta al estado final (plan 6.9.7).
	import { fade } from 'svelte/transition';
	import { prefersReducedMotion } from 'svelte/motion';
	import type { Nodo, PasoGuion } from '#lib/nucleo/laminas.ts';
	import Definiciones from './Definiciones.svelte';
	import Pieza from './piel/herrumbre/Pieza.svelte';
	import { quitarComillas, rutaConector } from './lamina.ts';

	interface Props {
		paso: PasoGuion;
		titulo: string;
		prefijo?: string;
		/** Los casilleros que se señalan desde el código, y qué hacer al pasar por encima de uno. */
		senalados?: readonly string[];
		alSenalar?: (cuales: string[]) => void;
	}

	let { paso, titulo, prefijo = 'lam', senalados = [], alSenalar }: Props = $props();

	const d = $derived(paso.disposicion);
	const ICONOS = new Set(['llave', 'pase']);
	// Primero las cajas, después los conectores y encima los iconos de llaves y pases.
	const cajas = $derived(d.nodos.filter((n) => !ICONOS.has(n.pieza.clase)));
	const iconos = $derived(d.nodos.filter((n) => ICONOS.has(n.pieza.clase)));

	const DURACION_DESLIZAR = 320;

	/** «completo», «reducido» o «ninguno», según el ajuste del juego o el del sistema. */
	function nivelMovimiento(): 'completo' | 'reducido' | 'ninguno' {
		const ajuste = document.documentElement.dataset.movimiento;
		if (ajuste === 'completo' || ajuste === 'reducido' || ajuste === 'ninguno') return ajuste;
		return prefersReducedMotion.current ? 'reducido' : 'completo';
	}

	// Saltar al estado final si el paso cambia mientras todavía se desliza el anterior.
	// La primera vez es la apertura de la lámina, que no anima nada: no cuenta como cambio.
	let alFinal = $state(false);
	let ultimoCambio = -Infinity;
	let pasoAnterior: number | undefined;
	$effect.pre(() => {
		const numero = paso.numero;
		if (pasoAnterior !== undefined && numero !== pasoAnterior) {
			const ahora = performance.now();
			alFinal = ahora - ultimoCambio < DURACION_DESLIZAR;
			ultimoCambio = ahora;
		}
		pasoAnterior = numero;
	});

	/** Parámetros del fundido de lo que aparece o desaparece. */
	function fundido() {
		const nivel = nivelMovimiento();
		if (alFinal || nivel === 'ninguno') return { duration: 0 };
		return { duration: nivel === 'reducido' ? 120 : 200 };
	}

	/** Dónde va la ✕ de la pieza que da el error, desde su esquina de arriba a la derecha. */
	const CULPABLE: Partial<Record<Nodo['pieza']['clase'], [dx: number, dy: number]>> = {
		puesto: [4, -14],
		despacho: [18, 15],
		gremio: [16, 17],
		firma: [16, 17]
	};
	const DESPACHOS = {
		modulo: 'Departamento',
		funcion: 'Despacho',
		constante: 'Placa',
		formulario: 'Formulario',
		selector: 'Selector',
		campo: 'Casilla',
		variante: 'Posición',
		archivo: 'Archivo sin dar de alta',
		edificio: 'Edificio',
		visita: 'Tarjeta de visita'
	};
	const DEL_GREMIO: Partial<Record<string, string>> = {
		insignia: 'Insignia',
		gremial: 'Examen de',
		oferta: 'Oferta de trabajo',
		copia: 'Copia del molde'
	};
	const HABILIDADES = {
		pide: 'por demostrar',
		de_serie: 'viene con la insignia',
		hecha: 'demostrada',
		a_su_manera: 'a su manera',
		falta: 'falta'
	};
	const SELLOS = { pendiente: 'sin mirar todavía', puesto: 'puesto', no_toca: 'no toca' };
	/** Los que pueden llevar `pub`. */
	const DE_PUERTA = new Set(['modulo', 'funcion', 'constante', 'formulario', 'selector', 'campo']);

	function descripcionPieza(n: Nodo): string | undefined {
		const p = n.pieza;
		switch (p.clase) {
			case 'casillero':
				return [`${p.nombre}: ${p.tipo}`, ...(p.molde?.renglones ?? [])].join(' · ');
			case 'casilla':
				return p.valor ? `Posición ${p.etiqueta}: ${p.valor}` : `La posición ${p.etiqueta} no existe`;
			case 'bascula':
				return `La báscula de ${p.variable} marca ${p.ruedas.join('')}`;
			case 'taquilla':
				return p.numero === 0
					? paso.otra_vez
						? 'La misma taquilla, en otra ejecución'
						: 'Taquilla que no llega a existir'
					: `Taquilla ${String(p.numero).padStart(2, '0')}`;
			case 'puesto': {
				const que = p.valor === '()' ? 'la caja vacía, ()' : (p.valor ?? 'nada');
				return p.entrada
					? `Ventanilla ${p.rotulo}. Entra ${que}${p.copia ? ', en fotocopia' : ''}`
					: `Mostrador de salida ${p.rotulo}. Sale ${que}`;
			}
			case 'llave':
				return `Llave de la taquilla ${String(p.taquilla).padStart(2, '0')}`;
			case 'pase':
				return `Pase ${p.tipo === 'obra' ? 'de obra (&mut)' : 'de visita (&)'}${p.vivo ? '' : ', caducado'}`;
			case 'campo':
				return `Campo ${p.nombre}`;
			case 'rotulo':
				return `${p.celdas.length > 0 ? 'Tramo de cinta' : 'Rótulo'} ${p.texto}`;
			case 'selector':
				return `Selector ${p.titulo}${p.valor ? `, en ${p.valor}` : ''}`;
			case 'rampa':
				return `Rampa ${p.titulo.join(' ')}${p.detalle.length > 0 ? `: ${p.detalle.join(' ')}` : ''}`;
			case 'ficha':
				return `Ficha ${p.valor}`;
			case 'despacho':
				return `${DESPACHOS[p.despacho]} ${p.nombre}${DE_PUERTA.has(p.despacho) ? (p.publico ? ', con atención al público (pub)' : ', solo para la casa') : ''}`;
			case 'gremio': {
				const lista = p.lista.map((h) => `${h.nombre}, ${HABILIDADES[h.como]}${h.activa ? ' (se usa ahora)' : ''}`);
				return [`${DEL_GREMIO[p.gremio] ?? 'Tarjeta'} ${p.titulo}`, p.nota, ...lista].filter(Boolean).join('. ');
			}
			case 'firma': {
				const cabos = [...p.cabos, ...(p.salida ? [p.salida] : [])].map((c) => {
					const suyo = !c.pase ? 'no es un pase' : c.sueltos > 0 ? 'sin hilo' : `con el hilo ${c.hilos.join(' y ')}`;
					return `${c.texto}, ${suyo}${c.sale === null ? '' : c.sale ? ' (es lo que sale)' : ' (es lo que sale, y no encaja)'}`;
				});
				const sellos = p.sellos.map((s, i) => `Sello ${i + 1}, ${SELLOS[s]}`);
				return [p.titulo, ...cabos, ...sellos].join('. ');
			}
			case 'tarjeta': {
				const titulo = p.titulo.join(' ');
				if (p.tarjeta === 'lata') {
					return `Lata ${titulo}${p.estado === 'mal' ? ', retirada' : p.estado === 'bien' ? ', llega al final' : ''}`;
				}
				if (p.tarjeta === 'extremo' || p.tarjeta === 'estacion') return [titulo, ...p.detalle].join(' · ');
				if (p.tarjeta !== 'ensayo') return undefined;
				const como = p.estado === 'bien' ? 'sale verde' : p.estado === 'mal' ? 'sale rojo' : 'en marcha';
				return [`Ensayo ${p.titulo.join('')}, ${como}`, ...p.detalle].join('. ');
			}
			case 'camino':
				return p.cortado ? 'El camino se corta aquí' : 'El camino de la ruta';
			default:
				return undefined;
		}
	}
</script>

<svg
	class="escenario"
	class:al-final={alFinal}
	class:gris={paso.despues_del_error}
	viewBox="0 0 {d.ancho} {d.alto}"
	role="img"
	aria-labelledby="{prefijo}-titulo {prefijo}-desc"
	data-paso={paso.numero}
>
	<title id="{prefijo}-titulo">{titulo}. Paso {paso.numero}, línea {paso.linea}.</title>
	<desc id="{prefijo}-desc">{quitarComillas(paso.texto_equivalente)}</desc>
	<Definiciones {prefijo} />

	{#each cajas as n (n.id)}
		{@const seSenala = alSenalar && n.pieza.clase === 'casillero'}
		<g
			class="nodo {n.pieza.clase}"
			class:se-senala={seSenala}
			role="presentation"
			data-id={n.id}
			style:transform="translate({n.x}px, {n.y}px)"
			transition:fade={fundido()}
			onpointerenter={seSenala ? () => alSenalar([n.id]) : undefined}
			onpointerleave={seSenala ? () => alSenalar([]) : undefined}
		>
			{#if descripcionPieza(n)}<title>{descripcionPieza(n)}</title>{/if}
			<!-- Una parada de las cocheras no lo lleva: taparía la de al lado, y ya la señala el tranvía. Una rampa, tampoco:
			     la señala la ficha. Ni un camino, que cruza el edificio entero. -->
			{#if n.halo && n.pieza.clase !== 'rampa' && n.pieza.clase !== 'camino' && !(n.pieza.clase === 'tarjeta' && n.pieza.tarjeta === 'parada')}
				<rect class="halo" x="-5" y="-5" width={n.ancho + 10} height={n.alto + 10} rx="8" />
			{/if}
			{#if n.marca === 'relacionada'}
				<rect class="realce" x="-4" y="-4" width={n.ancho + 8} height={n.alto + 8} rx="7" />
			{/if}
			<Pieza nodo={n} {prefijo} />
			{#if senalados.includes(n.id)}
				<rect class="senalado" width={n.ancho} height={n.alto} rx="4" />
			{/if}
			{#if n.marca === 'alumbrada'}
				<rect
					class="linterna"
					x="-10"
					y="-10"
					width={n.ancho + 20}
					height={n.alto + 20}
					rx="22"
				/>
			{/if}
			{#if n.marca === 'culpable'}
				<!-- En un puesto, más arriba y a la derecha: el rótulo tiene que poder leerse. En un despacho y en una
				     tarjeta del gremio, dentro de su fila: encima está el letrero del de al lado. -->
				{@const [dx, dy] = CULPABLE[n.pieza.clase] ?? [14, -10]}
				<g class="culpable" transform="translate({n.ancho - dx} {dy}) scale({n.pieza.clase in CULPABLE && n.pieza.clase !== 'puesto' ? 0.7 : 1})">
					<path d="M-8 -16 L8 -16 L16 -8 L16 8 L8 16 L-8 16 L-16 8 L-16 -8 Z" />
					<path class="aspa" d="M-6 -6 L6 6 M6 -6 L-6 6" />
				</g>
			{/if}
		</g>
	{/each}

	{#each d.conectores as c (c.id)}
		<path
			class="conector {c.clase}"
			data-id={c.id}
			d={rutaConector(c)}
			style:d={`path("${rutaConector(c)}")`}
			marker-start={c.clase === 'rotulo' ? `url(#${prefijo}-ancla)` : undefined}
			marker-end="url(#{prefijo}-punta-{c.clase})"
			transition:fade={fundido()}
		/>
	{/each}

	<!-- En columna, las flechas bajan justo por donde está este título: encima y con reborde, se lee igual. -->
	{#each cajas as n (n.id)}
		{#if n.pieza.clase === 'zona'}
			<text class="titulo-zona" x={n.x + 10} y={n.y + 19}>{n.pieza.titulo}</text>
		{/if}
	{/each}

	{#each iconos as n (n.id)}
		<g
			class="nodo icono {n.pieza.clase}"
			data-id={n.id}
			style:transform="translate({n.x}px, {n.y}px)"
			transition:fade={fundido()}
		>
			<title>{descripcionPieza(n)}</title>
			{#if n.halo}
				<rect class="halo" x="-4" y="-4" width={n.ancho + 8} height={n.alto + 8} rx="7" />
			{/if}
			{#if n.marca === 'relacionada'}
				<rect class="realce" x="-3" y="-3" width={n.ancho + 6} height={n.alto + 6} rx="6" />
			{/if}
			<Pieza nodo={n} {prefijo} />
		</g>
	{/each}
</svg>

<style>
	.escenario {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
		/* El dibujo es una imagen sin nada que pulsar. Los halos y las flechas que sobresalen del
		   viewBox no deben tapar los botones de la manivela. */
		pointer-events: none;
	}
	/* Lo que se mueve: solo lo que cambia de sitio. */
	.nodo {
		transition: transform var(--dur-media, 320ms) var(--curva-mecanica, cubic-bezier(0.5, 0, 0.1, 1));
	}
	.conector {
		fill: none;
		stroke-width: 2;
		transition: d var(--dur-media, 320ms) var(--curva-mecanica, cubic-bezier(0.5, 0, 0.1, 1));
	}
	.conector.llave {
		stroke: var(--mem-dueno);
	}
	.conector.visita {
		stroke: var(--mem-compartido);
		stroke-dasharray: 6 4;
	}
	.conector.obra {
		stroke: var(--mem-mutable);
		stroke-width: 2.5;
	}
	.conector.rotulo {
		stroke: var(--mem-compartido);
		stroke-width: 1.5;
	}
	.titulo-zona {
		font-family: var(--fuente-texto);
		font-size: 14px;
		font-weight: 600;
		fill: var(--texto);
		stroke: var(--pizarra);
		stroke-width: 4;
		stroke-linejoin: round;
		paint-order: stroke;
	}
	/* Una fotocopia que entra en un taller, o el resultado que sale: a puntos. */
	.conector.viaje {
		stroke: var(--texto);
		stroke-width: 3;
		stroke-dasharray: 0.1 6;
		stroke-linecap: round;
	}
	/* La luz de la linterna: dónde entró en pánico el programa. */
	.linterna {
		fill: color-mix(in srgb, var(--laton) 15%, transparent);
		stroke: var(--laton);
		stroke-width: 2;
	}
	/* El halo es fijo: no parpadea ni se anima (canon K60). */
	.halo {
		fill: none;
		stroke: var(--laton);
		stroke-width: 4;
		opacity: 0.65;
		stroke-linejoin: round;
	}
	/* Los casilleros sí, para señalar su nombre en el código; su halo, que puede salirse, no. Ni el marco de señalado:
	   si desaparece con el ratón encima, Safari no avisa de que ha salido del casillero, y se queda encendido. */
	.se-senala {
		pointer-events: auto;
	}
	.se-senala :is(.halo, .senalado) {
		pointer-events: none;
	}
	.senalado {
		fill: color-mix(in srgb, var(--laton) 22%, transparent);
		stroke: var(--laton);
		stroke-width: 4;
	}
	.realce {
		fill: none;
		stroke: var(--laton);
		stroke-width: 2;
		stroke-dasharray: 4 3;
	}
	.culpable path {
		fill: var(--pizarra);
		stroke: var(--error);
		stroke-width: 2.5;
	}
	.culpable .aspa {
		fill: none;
		stroke-width: 3;
		stroke-linecap: round;
	}
	.gris {
		filter: grayscale(1);
		opacity: 0.6;
	}

	/* Saltar al final, movimiento reducido y movimiento mínimo: sin deslizar. La clase no se llama
	   `saltar` porque base.css ya usa ese nombre para el enlace «Saltar a…»: al coincidir, sacaba el
	   dibujo de su sitio (x = 16, y = -100). */
	.al-final .nodo,
	.al-final .conector {
		transition: none;
	}
	:global([data-movimiento='reducido']) .nodo,
	:global([data-movimiento='reducido']) .conector,
	:global([data-movimiento='ninguno']) .nodo,
	:global([data-movimiento='ninguno']) .conector {
		transition: none;
	}
	@media (prefers-reduced-motion: reduce) {
		:global(:root:not([data-movimiento])) .nodo,
		:global(:root:not([data-movimiento])) .conector {
			transition: none;
		}
	}
</style>

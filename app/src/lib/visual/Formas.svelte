<script lang="ts" module>
	import type { PasoGuion } from '#lib/nucleo/laminas.ts';

	type Forma =
		| 'ventanilla'
		| 'fotocopia'
		| 'salida'
		| 'caja-vacia'
		| 'selector'
		| 'apartado'
		| 'telegrama'
		| 'tubo'
		| 'sin-salida'
		| 'ficha'
		| 'no-encaja'
		| 'portero'
		| 'cajon'
		| 'apagada'
		| 'falta'
		| 'puerta'
		| 'letrero'
		| 'sobre'
		| 'tarjeta'
		| 'suelto'
		| 'edificio'
		| 'camino'
		| 'cortado'
		| 'insignia'
		| 'por-demostrar'
		| 'demostrada'
		| 'de-serie'
		| 'a-su-manera'
		| 'sin-demostrar'
		| 'oferta'
		| 'copia'
		| 'en-uso'
		| 'hilo'
		| 'suelta'
		| 'sello'
		| 'sello-no'
		| 'navaja'
		| 'estacion'
		| 'operaria'
		| 'nadie'
		| 'recoge'
		| 'llega'
		| 'retirada'
		| 'en-marcha'
		| 'verde'
		| 'roja'
		| 'dueno'
		| 'visita'
		| 'obra'
		| 'movido'
		| 'vaciada'
		| 'libre'
		| 'percha'
		| 'halo';

	const DE_HABILIDAD = {
		pide: 'por-demostrar',
		de_serie: 'de-serie',
		hecha: 'demostrada',
		a_su_manera: 'a-su-manera',
		falta: 'sin-demostrar'
	} as const;

	/** Las formas que salen en una lámina, en el orden en que se explican. */
	export function formasDe(pasos: readonly PasoGuion[]): Forma[] {
		const salen = new Set<Forma>();
		for (const { pieza, halo } of pasos.flatMap((p) => p.disposicion.nodos)) {
			if (halo && pieza.clase !== 'camino') salen.add('halo');
			if (pieza.clase === 'pase') {
				salen.add(pieza.tipo);
				if (pieza.hilo) salen.add('hilo');
			}
			else if (pieza.clase === 'campo' && pieza.movido) salen.add('movido');
			else if (pieza.clase === 'taquilla') {
				if (pieza.estado.estado === 'vaciada') salen.add('vaciada');
				else if (pieza.unidad === 'perchas') salen.add('percha');
				else if (pieza.unidad === 'huecos' && (pieza.capacidad ?? 0) > pieza.ocupado) salen.add('libre');
			}
			else if (pieza.clase === 'puesto') {
				salen.add(pieza.entrada ? 'ventanilla' : 'salida');
				if (pieza.copia) salen.add('fotocopia');
				if (pieza.valor === '()') salen.add('caja-vacia');
			} else if (pieza.clase === 'casillero' && pieza.compuesto === 'telegrama') salen.add('telegrama');
			else if (pieza.clase === 'tarjeta' && pieza.tarjeta === 'tubo') {
				salen.add(pieza.estado === 'falta' ? 'sin-salida' : 'tubo');
			} else if (pieza.clase === 'tarjeta' && pieza.tarjeta === 'ensayo') {
				salen.add(pieza.estado === 'bien' ? 'verde' : pieza.estado === 'mal' ? 'roja' : 'en-marcha');
			} else if (pieza.clase === 'tarjeta' && pieza.tarjeta === 'estacion') {
				salen.add(pieza.detalle.includes('operaria') ? 'operaria' : 'estacion');
			} else if (pieza.clase === 'tarjeta' && pieza.tarjeta === 'extremo') {
				if (pieza.detalle.includes('nadie')) salen.add('nadie');
				else if (/^(recoge|en:|¿en)/.test(pieza.detalle[0] ?? '')) salen.add('recoge');
			} else if (pieza.clase === 'tarjeta' && pieza.tarjeta === 'lata') {
				if (pieza.estado === 'bien') salen.add('llega');
				if (pieza.estado === 'mal') salen.add('retirada');
			} else if (pieza.clase === 'selector') {
				salen.add(pieza.titulo.startsWith('Result<') ? 'telegrama' : pieza.apartado ? 'apartado' : 'selector');
			}
			else if (pieza.clase === 'ficha') salen.add('ficha');
			else if (pieza.clase === 'camino') salen.add(pieza.cortado ? 'cortado' : 'camino');
			else if (pieza.clase === 'despacho') {
				if (pieza.despacho === 'visita') salen.add('tarjeta');
				else if (pieza.despacho === 'archivo') salen.add('suelto');
				else if (pieza.despacho === 'edificio') salen.add('edificio');
				else if (pieza.despacho !== 'variante' && pieza.publico) salen.add('letrero');
				else if (pieza.despacho === 'campo') salen.add('sobre');
				else if (pieza.despacho !== 'variante' && pieza.nombre !== 'main') salen.add('puerta');
			}
			else if (pieza.clase === 'gremio') {
				if (pieza.gremio === 'insignia' || pieza.gremio === 'oferta' || pieza.gremio === 'copia') salen.add(pieza.gremio);
				for (const { como, activa } of pieza.lista) {
					if (activa) salen.add('en-uso');
					// En una oferta, la casilla marcada ya la explica «Habilidad en uso».
					if (pieza.gremio !== 'oferta' || como === 'falta') salen.add(DE_HABILIDAD[como]);
				}
			}
			else if (pieza.clase === 'firma') {
				for (const { hilos, sueltos } of [...pieza.cabos, ...(pieza.salida ? [pieza.salida] : [])]) {
					if (hilos.length > 0) salen.add('hilo');
					if (sueltos > 0) salen.add('suelta');
				}
				if (pieza.sellos.includes('puesto')) salen.add('sello');
				if (pieza.sellos.includes('no_toca')) salen.add('sello-no');
			}
			else if (pieza.clase === 'rampa') {
				if (pieza.estado === 'mal') salen.add('no-encaja');
				if (pieza.estado === 'apagada' || pieza.estado === 'falta') salen.add(pieza.estado);
				if (pieza.portero) salen.add('portero');
				if (pieza.resto) salen.add('cajon');
			} else if (pieza.clase === 'casillero') {
				if (pieza.compuesto === 'navaja') salen.add('navaja');
				if (pieza.estado.estado === 'vivo') salen.add('dueno');
				if (pieza.estado.estado === 'movido') salen.add('movido');
			}
		}
		return FORMAS.filter(([forma]) => salen.has(forma)).map(([forma]) => forma);
	}

	const FORMAS: readonly [Forma, nombre: string, que: string][] = [
		[
			'ventanilla',
			'Ventanilla',
			'Un arco con su rótulo: por ahí entra lo que se le da a una función. Hay una por parámetro.'
		],
		[
			'fotocopia',
			'Fotocopia',
			'Dos hojas, una encima de otra: entra una copia del valor. El original se queda en su casillero, y una línea de puntos dice cuál es.'
		],
		[
			'salida',
			'Mostrador de salida',
			'Una mesa con el tipo que promete la función: ahí deja su resultado.'
		],
		[
			'caja-vacia',
			'Caja vacía, `()`',
			'Una caja abierta y sin nada: lo que queda cuando la última línea acaba en `;`.'
		],
		[
			'selector',
			'Selector, `enum`',
			'Un dial con sus posiciones: la aguja apunta siempre a una sola. Entre paréntesis o llaves, lo que lleva dentro cada una.'
		],
		[
			'apartado',
			'Apartado, `Option`',
			'Un buzón con un papel dentro si es `Some`, y vacío si es `None`. Cerrado, si todavía no se ha mirado.'
		],
		[
			'telegrama',
			'Telegrama, `Result`',
			'Con sus renglones si es `Ok`; con una franja a rayas y un triángulo de aviso si es `Err`. Doblado, si todavía no se ha leído.'
		],
		[
			'tubo',
			'Tubo de `?`',
			'El error sale por él y vuelve a quien llamó. La función termina ahí.'
		],
		[
			'sin-salida',
			'Tubo sin salida',
			'Hay un `?`, pero la firma de la función no promete ninguna respuesta: el error no tiene por dónde volver.'
		],
		[
			'ficha',
			'Ficha',
			'El valor que se reparte. Baja por el tubo y entra por la primera rampa en la que encaja.'
		],
		[
			'no-encaja',
			'No encaja',
			'Una ✕ en la bandeja: la ficha ha probado esa rampa y ha seguido bajando.'
		],
		[
			'portero',
			'Portero, `if`',
			'Una barrera en la rampa: además de encajar, tiene que cumplirse la condición. Solo entonces se levanta.'
		],
		['cajon', 'Cajón de restos', 'Una caja en vez de una bandeja: recoge todo lo que llegue hasta ella.'],
		[
			'apagada',
			'Rampa sin fichas',
			'Un triángulo de aviso y el carril a puntos: las rampas de encima se las llevan todas.'
		],
		[
			'falta',
			'Rampa que falta',
			'Contorno rojo a trazos y un «?»: hay una posición sin rampa, y el Escribano no deja empezar.'
		],
		[
			'puerta',
			'Puerta cerrada',
			'Una puerta con su pomo: es privada. Solo pasa quien trabaja en ese departamento o en uno de los que tiene dentro.'
		],
		[
			'letrero',
			'Atención al público, `pub`',
			'Una ventanilla y una chapa que dice `pub`: desde fuera también se puede pedir.'
		],
		[
			'sobre',
			'Sobre lacrado',
			'Un campo sin `pub`: el formulario se entrega, pero ese dato va cerrado con lacre.'
		],
		[
			'tarjeta',
			'Tarjeta de visita, `use`',
			'Una tarjeta con la ruta entera debajo: desde ese departamento basta con decir el último nombre.'
		],
		[
			'suelto',
			'Archivo sin dar de alta',
			'Una hoja a trazos, fuera del edificio: el archivo existe, pero nadie ha escrito su `mod`.'
		],
		[
			'edificio',
			'Otro edificio',
			'Una fachada: otro *crate*. A trazos, si no está apuntado en `Cargo.toml`.'
		],
		[
			'camino',
			'Camino',
			'Una línea de latón de puerta en puerta: la ruta, nombre a nombre. La flecha es a dónde llega.'
		],
		[
			'cortado',
			'Camino cortado',
			'La misma línea con una ✕ al final: esa puerta no se abre, o detrás no hay nada con ese nombre.'
		],
		[
			'insignia',
			'Insignia, `trait`',
			'Un escudo, y debajo la lista de lo que hay que saber hacer para llevarlo.'
		],
		[
			'por-demostrar',
			'Habilidad por demostrar',
			'Una casilla vacía: la insignia la pide, pero no dice cómo se hace.'
		],
		[
			'demostrada',
			'Habilidad demostrada',
			'La casilla, marcada: el `impl` de ese tipo trae el método.'
		],
		[
			'de-serie',
			'Viene con la insignia',
			'Un escudo dentro de la casilla: el método ya viene hecho en el `trait`, y vale tal cual.'
		],
		[
			'a-su-manera',
			'A su manera',
			'La casilla marcada y «a su manera» al lado: el tipo ha puesto su propio método en lugar del que venía hecho.'
		],
		[
			'sin-demostrar',
			'Lo que falta',
			'La casilla a trazos y con una ✕: nadie ha demostrado esa habilidad, o nadie la ha prometido.'
		],
		[
			'oferta',
			'Oferta de trabajo, `<T: …>`',
			'Un papel colgado de dos clavos: el molde, y la insignia que pide a quien se presente. Debajo, lo que se usa dentro.'
		],
		[
			'copia',
			'Copia del molde',
			'Una llave recién cortada: el molde, ajustado a un tipo. Se talla al compilar, una por cada tipo que se usa.'
		],
		[
			'en-uso',
			'Habilidad en uso',
			'Un recuadro de latón con su flecha: la que trabaja en este paso.'
		],
		[
			'hilo',
			"Hilo de latón, `'a`",
			'Une lo que sale con lo que entró. Lo que sale no puede durar más que aquello a lo que está atado.'
		],
		[
			'suelta',
			'Anilla sin hilo',
			'A trazos: a ese pase todavía le falta el nombre de su hilo.'
		],
		[
			'sello',
			'Sello puesto',
			'Un círculo lleno con su número: esa regla ha puesto los hilos sin que nadie los escriba.'
		],
		[
			'sello-no',
			'Sello que no toca',
			'El círculo vacío: con esta firma, esa regla no tiene nada que hacer.'
		],
		[
			'navaja',
			'Navaja, *closure*',
			'Una navaja abierta: una función sin nombre. Debajo, lo que lleva en el bolsillo: pases o llaves de lo que tiene alrededor.'
		],
		[
			'estacion',
			'Estación, `map`',
			'Una máquina sobre los rodillos: la lata que entra sale cambiada. Con flechas, la cinta está en marcha.'
		],
		['operaria', 'Operaria, `filter`', 'Mira cada lata y decide: la deja pasar como está, o la retira.'],
		['nadie', 'Nadie recoge', 'El final de la cinta, a trazos: mientras no haya quien recoja, no se mueve nada.'],
		[
			'recoge',
			'Quien recoge al final',
			'`sum`, `count`, `collect` o un `for`: con su llegada se mueve la cinta. `collect` trae un carro, y dice de qué tipo es.'
		],
		['llega', 'Lata que llega', 'Con una ✓: ha pasado por todas las estaciones.'],
		['retirada', 'Lata retirada', 'Rayada, con una ✕ y «fuera»: la operaria no la ha dejado pasar.'],
		[
			'en-marcha',
			'Ensayo en marcha',
			'Tres puntos en la luz: la prueba ha empezado y todavía no ha acabado. Van varias a la vez.'
		],
		['verde', 'Ensayo verde, `ok`', 'Una ✓ en la luz: la prueba ha pasado.'],
		[
			'roja',
			'Ensayo rojo, `FAILED`',
			'Una ✕ en la luz: la prueba ha fallado. Debajo, lo que dice, con lo distinto subrayado.'
		],
		[
			'dueno',
			'Dueño',
			'Contorno grueso: la variable tiene un valor y es suyo. Si el valor está en la consigna, lleva además la llave de su taquilla.'
		],
		[
			'visita',
			'Pase de visita, `&`',
			'Contorno discontinuo y un ojo: deja mirar el valor, pero no cambiarlo.'
		],
		[
			'obra',
			'Pase de obra, `&mut`',
			'Contorno doble y una llave inglesa: deja cambiar el valor. Mientras dura, nadie más lo toca.'
		],
		[
			'movido',
			'Movido',
			'Trama rayada, el sello «Movido» y un gancho vacío: ha entregado su llave y ya no se puede usar.'
		],
		[
			'vaciada',
			'Taquilla vaciada',
			'Contorno punteado: su dueño ha salido, o el estante se ha mudado. Lo que había ya no está ahí.'
		],
		['libre', 'Hueco libre', 'A trazos, al final del estante: sitio de sobra para lo siguiente que llegue.'],
		[
			'percha',
			'Resguardo y percha',
			'La chapa con agujero es la clave; lo que cuelga a su lado, el valor. Las perchas no siguen ningún orden.'
		],
		['halo', 'Lo que cambia', 'Un cerco de latón alrededor de lo que ha cambiado en este paso.']
	];
</script>

<script lang="ts">
	// «Qué significa cada forma» (plan 4.7.4): solo las que salen en esta lámina, dibujadas igual que en ella.
	import Texto from '#lib/texto/Texto.svelte';
	import Definiciones from './Definiciones.svelte';

	let { formas }: { formas: Forma[] } = $props();

	const id = $props.id();
</script>

<ul role="list">
	{#each FORMAS.filter(([forma]) => formas.includes(forma)) as [forma, nombre, que], i (forma)}
		<li>
			<svg class={forma} viewBox="0 0 64 44" aria-hidden="true" focusable="false">
				{#if i === 0}<Definiciones prefijo={id} />{/if}
				<rect class="caja" x="4" y="4" width="56" height="36" rx="5" fill="url(#{id}-rayado)" />
				{#if forma === 'dueno'}
					<use href="#{id}-llave" x="20" y="10" width="24" height="24" />
				{:else if forma === 'visita'}
					<use href="#{id}-ojo" x="20" y="10" width="24" height="24" />
				{:else if forma === 'obra'}
					<rect class="doble" x="8.5" y="8.5" width="47" height="27" rx="3" />
					<use href="#{id}-llave-inglesa" x="21" y="11" width="22" height="22" />
				{:else if forma === 'movido'}
					<use href="#{id}-gancho" x="20" y="10" width="24" height="24" />
				{:else if forma === 'ventanilla'}
					<path d="M22 36V24a10 10 0 0 1 20 0v12" />
				{:else if forma === 'fotocopia'}
					<use href="#{id}-fotocopia" x="20" y="10" width="24" height="24" />
				{:else if forma === 'salida'}
					<path d="M12 23h40M17 23v13M47 23v13" />
				{:else if forma === 'caja-vacia'}
					<path d="M18 19v14h28V19M18 19l-6 -6M46 19l6 -6" />
				{:else if forma === 'selector'}
					<circle cx="32" cy="22" r="13" />
					<path class="relleno" d="M32 12l3.5 8h-7z" />
				{:else if forma === 'apartado'}
					<path d="M20 12h24v20H20z" />
					<path class="relleno" d="M26 17h12v10H26z" />
				{:else if forma === 'telegrama'}
					<path d="M16 11h32v22H16z" />
					<path class="mal rayas" d="M17 16h30" />
					<path d="M21 25h12M21 29h8" />
				{:else if forma === 'tubo'}
					<path d="M12 15h40v14H12z" />
					<path class="relleno" d="M9 12h5v20H9zM50 12h5v20h-5z" />
					<path d="M32 18v7m-3.5 -3l3.5 3.5l3.5 -3.5" />
				{:else if forma === 'sin-salida'}
					<path class="mal trazos" d="M12 15h40v14H12z" />
					<path d="M9 12v20M55 12v20" />
				{:else if forma === 'ficha'}
					<circle cx="32" cy="22" r="12" />
					<circle class="canto" cx="32" cy="22" r="9" />
					<circle class="relleno" cx="32" cy="22" r="3.5" />
				{:else if forma === 'no-encaja'}
					<path class="bandeja" d="M20 24q1 11 12 11t12 -11" />
					<path class="mal" d="M27 12l10 10m0 -10l-10 10" />
				{:else if forma === 'portero'}
					<path d="M44 34V14M44 22H16" />
					<path class="mal rayas" d="M44 22H16" />
				{:else if forma === 'cajon'}
					<path d="M18 13v20h28V13M18 26h28" />
				{:else if forma === 'apagada'}
					<path d="M32 11l11 19H21zM32 18v5m0 3v.5" />
				{:else if forma === 'falta'}
					<path class="mal" d="M27 17q0 -5 5 -5t5 5q0 3 -5 5v3m0 5v.5" />
				{:else if forma === 'puerta'}
					<path d="M24 10h16v24H24z" />
					<circle class="relleno" cx="36" cy="22" r="1.6" />
				{:else if forma === 'letrero'}
					<path d="M14 24v-12h16v12M11 24h22v4H11zM15 28v6M29 28v6" />
					<rect class="relleno" x="38" y="15" width="16" height="9" rx="2" />
				{:else if forma === 'sobre'}
					<path d="M19 13h26v18H19zM19 13l13 10l13 -10" />
					<circle class="mal lacre" cx="32" cy="23" r="4" />
				{:else if forma === 'tarjeta'}
					<path d="M16 13h32v18H16zM21 19h14M21 25h21" />
				{:else if forma === 'suelto'}
					<path class="trazos" d="M23 10h12l6 6v18H23z" />
					<path d="M28 21h8M28 27h8" />
				{:else if forma === 'edificio'}
					<path d="M18 19l14 -8l14 8zM21 19v15h22V19M27 23v7M32 23v7M37 23v7" />
				{:else if forma === 'camino'}
					<path d="M14 32V14h24M38 9l9 5l-9 5z" />
				{:else if forma === 'cortado'}
					<path d="M14 32V14h20" />
					<path class="mal" d="M39 9l10 10m0 -10l-10 10" />
				{:else if forma === 'insignia'}
					<path class="escudo" d="M32 9l11 4v8q0 9 -11 14q-11 -5 -11 -14v-8z" />
				{:else if forma === 'por-demostrar'}
					<path d="M23 13h18v18H23z" />
				{:else if forma === 'demostrada' || forma === 'a-su-manera'}
					<path d="M23 13h18v18H23z" />
					<path class="visto" d="M27 22l4 5l8 -12" />
				{:else if forma === 'de-serie'}
					<path d="M23 13h18v18H23z" />
					<path class="escudo" d="M32 15l6 2v4q0 5 -6 8q-6 -3 -6 -8v-4z" />
				{:else if forma === 'sin-demostrar'}
					<path class="mal trazos" d="M23 13h18v18H23z" />
					<path class="mal" d="M28 18l8 8m0 -8l-8 8" />
				{:else if forma === 'oferta'}
					<path d="M20 11h24v23H20zM25 18h14M25 23h14M25 28h9" />
					<circle class="relleno" cx="24" cy="14" r="1.5" />
					<circle class="relleno" cx="40" cy="14" r="1.5" />
				{:else if forma === 'copia'}
					<circle cx="21" cy="22" r="6" />
					<path d="M27 22h22M43 22v7M48 22v5" />
				{:else if forma === 'en-uso'}
					<path d="M20 14h32v16H20z" />
					<path class="relleno" d="M10 17l8 5l-8 5z" />
				{:else if forma === 'hilo'}
					<circle cx="17" cy="16" r="5" />
					<circle cx="47" cy="28" r="5" />
					<path d="M22 16C32 16 32 28 42 28" />
				{:else if forma === 'suelta'}
					<circle class="trazos" cx="32" cy="22" r="8" />
				{:else if forma === 'sello' || forma === 'sello-no'}
					<circle class={{ relleno: forma === 'sello' }} cx="32" cy="22" r="11" />
					<path class="cifra" d="M29 18l4 -2v12" />
				{:else if forma === 'navaja'}
					<path class="hoja" d="M31 23L49 8q3 8 -7 16z" />
					<rect class="mango" x="12" y="21" width="27" height="10" rx="5" />
				{:else if forma === 'estacion'}
					<path d="M20 26V13h24v13zM14 32h36M18 10h28" />
				{:else if forma === 'operaria'}
					<circle cx="32" cy="14" r="4.5" />
					<path d="M23 28q0 -8 9 -8t9 8M14 32h36" />
				{:else if forma === 'nadie'}
					<path class="trazos" d="M26 12h22v15H26z" />
					<path d="M14 32h36" />
				{:else if forma === 'recoge'}
					<path d="M15 13h5l4 14h20l4 -10H22" />
					<path d="M27 33h.1M41 33h.1" />
				{:else if forma === 'llega' || forma === 'retirada'}
					<path d="M17 13h30v18H17zM17 17h30M17 27h30" />
					<path class={forma === 'llega' ? 'visto' : 'mal'} d={forma === 'llega' ? 'M42 12l4 5l7 -10' : 'M43 9l9 9m0 -9l-9 9'} />
				{:else if forma === 'en-marcha'}
					<circle cx="32" cy="22" r="11" />
					<path d="M27 22h.1M32 22h.1M37 22h.1" />
				{:else if forma === 'verde'}
					<circle cx="32" cy="22" r="11" />
					<path class="visto" d="M27 22l4 5l7 -10" />
				{:else if forma === 'roja'}
					<circle class="mal" cx="32" cy="22" r="11" />
					<path class="mal" d="M28 18l8 8m0 -8l-8 8" />
				{:else if forma === 'libre'}
					<path class="trazos" d="M20 12h24v18H20z" />
				{:else if forma === 'percha'}
					<path d="M13 15h13v14H13l-3 -3V18zM32 29l9 -9l9 9zM41 20v-3a3 3 0 1 0 -3 -3" />
				{:else if forma === 'halo'}
					<rect class="dentro" x="11" y="11" width="42" height="22" rx="3" />
				{/if}
			</svg>
			<span><strong><Texto texto={nombre} />.</strong> <Texto texto={que} /></span>
		</li>
	{/each}
</ul>

<style>
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
		gap: var(--esp-3) var(--esp-5);
		margin: 0;
		padding: var(--esp-2) 0 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: var(--esp-3);
		align-items: flex-start;
		font-size: 1rem;
	}
	/* Los mismos colores y trazos que en `piel/herrumbre/Pieza.svelte`. */
	svg {
		--color: var(--mem-dueno);
		flex: none;
		width: 4rem;
		fill: none;
		stroke: var(--color);
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.caja {
		stroke-width: 3;
	}
	svg:not(.movido) .caja {
		fill: var(--pizarra);
	}
	:is(.ventanilla, .fotocopia, .salida, .caja-vacia, .camino, .cortado, .tubo, .copia, .en-uso, .hilo) {
		--color: var(--laton);
	}
	:is(.selector, .apartado, .telegrama, .sin-salida, .ficha, .no-encaja, .portero, .cajon),
	:is(.puerta, .letrero, .sobre, .tarjeta, .suelto, .edificio, .libre, .percha, .suelta, .sello, .sello-no),
	:is(.navaja, .estacion, .operaria, .nadie, .recoge, .llega, .retirada),
	:is(.insignia, .por-demostrar, .demostrada, .de-serie, .a-su-manera, .sin-demostrar, .oferta) {
		--color: var(--texto-tenue);
	}
	:is(.ventanilla, .fotocopia, .salida, .caja-vacia, .camino, .cortado, .tubo, .copia, .en-uso, .hilo) .caja,
	:is(.selector, .apartado, .telegrama, .sin-salida, .ficha, .no-encaja, .portero, .cajon) .caja,
	:is(.puerta, .letrero, .sobre, .tarjeta, .suelto, .edificio, .libre, .percha, .suelta, .sello, .sello-no) .caja,
	:is(.navaja, .estacion, .operaria, .nadie, .recoge, .llega, .retirada) .caja,
	:is(.insignia, .por-demostrar, .demostrada, .de-serie, .a-su-manera, .sin-demostrar, .oferta) .caja {
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.apagada {
		--color: var(--aviso);
	}
	.apagada .caja {
		stroke: var(--borde);
		stroke-width: 1.5;
		stroke-dasharray: 2 4;
	}
	.falta .caja {
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	.relleno {
		fill: var(--laton);
		stroke: none;
	}
	.sello .cifra {
		stroke: var(--tinta-esfera);
	}
	.escudo {
		fill: var(--laton);
		stroke: var(--placa-canto);
		stroke-width: 1.5;
	}
	.visto {
		stroke: var(--texto);
		stroke-width: 3.2;
	}
	.canto {
		stroke-width: 4;
		stroke-dasharray: 4 4;
		stroke-linecap: butt;
	}
	.mal {
		stroke: var(--error);
		stroke-width: 3;
	}
	.hoja {
		fill: var(--texto-tenue);
		stroke: none;
	}
	.mango {
		fill: var(--granate);
		stroke: var(--laton);
		stroke-width: 1.5;
	}
	.lacre {
		fill: var(--error);
		stroke: none;
	}
	.trazos {
		stroke-dasharray: 5 4;
		stroke-linecap: butt;
	}
	.rayas {
		stroke-width: 5;
		stroke-dasharray: 4 4;
		stroke-linecap: butt;
	}
	.visita {
		--color: var(--mem-compartido);
	}
	.visita .caja {
		stroke-dasharray: 5 3;
		stroke-linecap: butt;
	}
	.obra {
		--color: var(--mem-mutable);
	}
	.obra .caja {
		stroke-width: 2.5;
	}
	.doble {
		stroke-width: 1.5;
	}
	.movido,
	.vaciada {
		--color: var(--mem-movido);
	}
	.movido .caja {
		stroke-width: 1.5;
	}
	.vaciada .caja {
		stroke-width: 2;
		stroke-dasharray: 2 5;
	}
	.halo .caja {
		stroke: var(--laton);
		stroke-width: 4;
		opacity: 0.65;
	}
	.halo .dentro {
		stroke: var(--borde);
		stroke-width: 1.5;
	}
</style>

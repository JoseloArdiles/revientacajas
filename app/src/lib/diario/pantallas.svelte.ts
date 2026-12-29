// Lo que cada pantalla le cuenta al diario, para que en ella solo haga falta una línea. Se llaman todas al crear la
// pantalla. Lo que se cuenta y cómo está en `mirado.ts`.
import { untrack } from 'svelte';
import { page } from '$app/state';
import type { ControlDeCerradura } from '#lib/cerradura/cerradura.svelte.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import type { ConceptoDelIndice } from '#lib/nucleo/indice.ts';
import type { OrigenLamina, Parada as ParadaEnTexto } from '#lib/nucleo/generado/hechos.d.ts';
import type { Parada } from '#lib/nucleo/motor.ts';
import type { Diario } from './diario.ts';
import { errorVisto } from './errores.ts';
import {
	errorDelTaller,
	LecturaDelPlan,
	loVisto,
	mirarLamina,
	OfertaDePista,
	RetoDelTaller,
	type InformeDelTaller,
	type Lamina,
	type PlanPorLeer
} from './mirado.ts';

/** Las láminas que se abren desde el resultado de una rueda no van aparte: son parte de su explicación. */
export type DesdeDonde = OrigenLamina | 'resultado';

/** Las del resultado que se está viendo. Sin ninguno delante no hay a qué sumarlas. */
let enElResultado: Lamina[] | undefined;

// --- Las láminas ------------------------------------------------------------------------------------

/** `sitio`: donde se pinta. Cuenta desde que asoma en la pantalla: abierta más abajo sin llegar a ella, no se ha visto. */
export function laminaEnElDiario(
	que: () => Lamina & { desde: DesdeDonde; sitio: HTMLElement | undefined }
): void {
	const guion = $derived(que().guion);
	const pasos = $derived(que().pasos);
	$effect(() => {
		if (!guion || !pasos) return;
		return untrack(() => {
			const { sitio, vistos } = que();
			// En el plan del Jefe lo son todas, también la de una pregunta ya contestada.
			const desde = page.route.id?.endsWith('/plan') ? 'plan' : que().desde;
			const diario = juego.abierta?.diario;
			if (!diario || !sitio) return;
			const lamina = { guion, pasos, vistos };
			return alVerse(sitio, () => {
				if (desde !== 'resultado') return mirarLamina(diario, lamina, desde, () => esDeLaLlave(guion));
				enElResultado?.push(lamina);
				return () => {};
			});
		});
	});
}

/** ¿Es la lámina del concepto de la rueda que hay delante? */
function esDeLaLlave(guion: string): boolean {
	const cerradura = juego.vista?.en_juego?.cerradura;
	if (cerradura?.tipo !== 'Ruedas' || cerradura.rueda === null) return false;
	const llave = cerradura.llaves[cerradura.rueda - 1];
	const conceptos: readonly (ConceptoDelIndice & { guion?: string })[] = juego.indice?.conceptos ?? [];
	return conceptos.some((c) => c.id === llave && c.guion === guion);
}

/** Hace algo cuando `donde` llega a la pantalla. Lo que devuelve `hacer` se llama al final. */
function alVerse(donde: HTMLElement, hacer: () => () => void): () => void {
	let dejar: (() => void) | undefined;
	const ojo = new IntersectionObserver(
		(vistas) => {
			if (!vistas.some((v) => v.isIntersecting)) return;
			ojo.disconnect();
			dejar = hacer();
		},
		{ rootMargin: '0px 0px -20% 0px' }
	);
	ojo.observe(donde);
	return () => {
		ojo.disconnect();
		dejar?.();
	};
}

// --- La cerradura -----------------------------------------------------------------------------------

/** El resultado de cada rueda, la pista que se ofrece y el error que se enseña si no se ha podido comprobar. */
export function cerraduraEnElDiario(control: ControlDeCerradura, conPistas: () => boolean): void {
	const diario = juego.abierta?.diario;
	if (!diario) return;
	const reto = $derived(control.fase === 'resultado' ? control.foto.reto?.id : undefined);
	$effect(() => (reto ? mirarElResultado(diario, reto) : undefined));

	const oferta = new OfertaDePista();
	$effect(() => {
		const ofrecida = control.ofrecePista && control.fase === 'pregunta';
		oferta.mirar(diario, control.vez, ofrecida, conPistas());
	});
	$effect(() => () => oferta.cerrar());

	$effect(() => {
		if (control.error) errorVisto('P28-5');
	});
}

/** Lo que hay que tener delante la ficha del Escribano para darla por leída, si además se ve su final (plan 3.13.5). */
const LEERLA = 6000;

function mirarElResultado(diario: Diario, reto: string): () => void {
	const desde = performance.now();
	const hoja = document.querySelector<HTMLElement>('section.resultado');
	// Si hay varias, está leída al llegar al final de la última.
	const ficha = [...(hoja?.querySelectorAll('.papel.escribano') ?? [])].at(-1);
	const inspectora = !!hoja?.querySelector('.papel.parte');
	const laminas: Lamina[] = (enElResultado = []);

	let final = false;
	const mirar = () => {
		if (ficha?.isConnected) final ||= ficha.getBoundingClientRect().bottom <= innerHeight;
	};
	let original = !!hoja?.querySelector('details[open] [data-mensaje-rustc]');
	const alDesplegar = ({ target }: Event) => {
		if (!(target instanceof HTMLDetailsElement) || !target.open) return;
		original ||= !!target.querySelector('[data-mensaje-rustc]');
	};
	mirar();
	addEventListener('scroll', mirar, { capture: true, passive: true });
	// `toggle` no sube por la página: se recoge al bajar.
	hoja?.addEventListener('toggle', alDesplegar, true);

	const cerrar = diario.mirar(() => {
		const rato = Math.round(performance.now() - desde);
		const lamina = loVisto(laminas);
		return {
			que: 'explicacion',
			reto,
			...(ficha && { ficha: final && rato >= LEERLA ? 'leida' : 'cerrada_antes' }),
			ficha_ms: ficha ? rato : 0,
			...(lamina && { guion: lamina.guion }),
			pasos_vistos: lamina?.vistos.size ?? 0,
			pasos_total: lamina?.pasos ?? 0,
			mensaje_original: original,
			inspectora
		};
	});
	return () => {
		cerrar();
		removeEventListener('scroll', mirar, { capture: true });
		hoja?.removeEventListener('toggle', alDesplegar, true);
		if (enElResultado === laminas) enElResultado = undefined;
	};
}

// --- El plan del Jefe -------------------------------------------------------------------------------

export function planEnElDiario(que: () => { parada: Parada; plan: PlanPorLeer | undefined; pagina: number }) {
	let lectura: LecturaDelPlan | undefined;
	const plan = $derived(que().plan);
	const pagina = $derived(que().pagina);
	$effect(() => {
		const diario = juego.abierta?.diario;
		if (!plan || !diario) return;
		const parada = untrack(() => String(que().parada)) as ParadaEnTexto;
		const suya = (lectura = new LecturaDelPlan(diario, parada, plan));
		return () => suya.cerrar();
	});
	$effect(() => {
		if (plan) lectura?.pagina(pagina);
	});
	return {
		contestada: (reto: string, bien: boolean) => lectura?.contestada(reto, bien),
		saltar() {
			if (lectura) lectura.saltado = true;
		}
	};
}

// --- El taller --------------------------------------------------------------------------------------

/** Un reto de código de verdad, si se puede compilar. Devuelve a quién contarle cada compilación. */
export function retoEnElDiario(que: () => { reto: string | undefined; pruebas: number; listo: boolean }) {
	let suyo: RetoDelTaller | undefined;
	const reto = $derived(que().listo ? que().reto : undefined);
	$effect(() => {
		const diario = juego.abierta?.diario;
		if (!reto || !diario) return;
		const este = (suyo = new RetoDelTaller(diario, reto, untrack(() => que().pruebas)));
		return () => este.cerrar();
	});
	return (informe: Parameters<RetoDelTaller['compilado']>[0]) => suyo?.compilado(informe);
}

/** Lo que se acaba de compilar o ejecutar ha chocado con un límite, y la pantalla lo dice. */
export function limiteVisto(informe: InformeDelTaller): void {
	const error = errorDelTaller(informe);
	if (error) errorVisto(error);
}

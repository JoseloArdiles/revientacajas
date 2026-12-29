// El taller visto desde las pantallas: si hay Rust, si se está compilando y qué contarle al núcleo.
//
// Solo se hace una cosa a la vez: el taller de verdad (en Rust) también para lo anterior cuando le piden algo.
import { juego } from '#lib/estado/juego.svelte.ts';
import { avisarInsignias } from '#lib/estado/lecturas.ts';
import type { Accion, Evento } from '#lib/nucleo/motor.ts';
import { esEscritorio } from '#lib/plataforma.ts';
import { estadoTaller, type EstadoTaller } from '#lib/taller.ts';

type Apunte = Extract<Accion, { tipo: 'RegistrarTaller' }>['informe'];

export const mensaje = (e: unknown): string => (e instanceof Error ? e.message : String(e));

class EstadoDelTaller {
	estado = $state.raw<EstadoTaller>();
	/** Por qué no se ha podido mirar, o por qué ha fallado lo último que se pidió. */
	problema = $state('');
	trabajando = $state(false);
	/** La última caja que se ha escrito, para contarla en su resumen. */
	escrita = $state.raw<{ caja: string; monedas: number }>();

	readonly listo = $derived(this.estado?.tipo === 'Listo');

	private mirando: Promise<boolean> | undefined;

	/** Busca Rust en el equipo. Devuelve si ya se puede compilar. */
	mirar(): Promise<boolean> {
		this.mirando ??= this.buscar().finally(() => (this.mirando = undefined));
		return this.mirando;
	}

	/** Como `mirar`, pero si ya se sabe, contesta sin buscar otra vez. En la web, siempre que no. */
	async preparado(): Promise<boolean> {
		if (!esEscritorio()) return false;
		return this.estado ? this.listo : this.mirar();
	}

	private async buscar(): Promise<boolean> {
		this.problema = '';
		try {
			this.estado = await estadoTaller();
		} catch (e) {
			this.estado = undefined;
			this.problema = mensaje(e);
		}
		return this.listo;
	}

	/** Compila o ejecuta algo. `undefined`: ha fallado el taller, y `problema` dice por qué. */
	async hacer<T>(trabajo: () => Promise<T>): Promise<T | undefined> {
		this.trabajando = true;
		this.problema = '';
		try {
			return await trabajo();
		} catch (e) {
			this.problema = mensaje(e);
			return undefined;
		} finally {
			this.trabajando = false;
		}
	}

	/** Se lo cuenta al núcleo. Sin una partida abierta no hay a quién: al taller se puede entrar sin ella. */
	async registrar(informe: Apunte | null): Promise<readonly Evento[]> {
		if (!informe || !juego.abierta) return [];
		try {
			const { eventos } = await juego.jugar({ tipo: 'RegistrarTaller', informe });
			// Las de una caja las cuenta su resumen.
			if (informe.tipo !== 'Escrito') avisarInsignias(eventos);
			return eventos;
		} catch (e) {
			this.problema = mensaje(e);
			return [];
		}
	}
}

export const taller = new EstadoDelTaller();

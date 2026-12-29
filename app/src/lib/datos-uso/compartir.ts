// Compartir datos de uso (plan 4.11.8 y 6.11.6): lo que usan las pantallas. Todo empieza apagado, y hasta
// que alguien lo acepta aquí no hay cola, ni hechos, ni ninguna petición.
//
// Este archivo solo entra en las compilaciones con `PUBLIC_DATOS_USO` (ver `partidas/partida.ts`).
import { descargar } from '#lib/archivos.ts';
import type { Diario } from '#lib/diario/diario.ts';
import { enElEquipo, type Cajon, type Enviada } from './cajon.ts';
import * as consentimiento from './consentimiento.ts';
import type { Consentimiento } from './consentimiento.ts';
import { destino, type Destino } from './destino.ts';
import * as enviado from './enviado.ts';
import { Envio } from './envio.ts';

/** Para `al-borrar.ts`: así la dirección no sale en ningún otro archivo de la web. */
export { destino };

export interface EstadoDatosDeUso extends Consentimiento {
	/** Los hechos que esperan para salir. */
	pendientes: number;
	/** Nada sale del equipo: no se está jugando en la web del juego. */
	prueba: boolean;
}

export class DatosDeUso {
	/** Se llama cuando cambia el estado. */
	alCambiar: (() => void) | undefined;
	readonly #diario: Diario;
	readonly #cajon: Cajon;
	readonly #destino: Destino;
	#envio: Envio | undefined;

	/** Los de la partida de ese diario. `undefined` si el navegador no deja guardar nada. */
	static async de(
		diario: Diario,
		cajon = enElEquipo,
		adonde = destino()
	): Promise<DatosDeUso | undefined> {
		const datos = new DatosDeUso(diario, cajon, adonde);
		try {
			if (datos.estado.comparte) await datos.#encender();
			else await cajon.todas(`comprobar/`);
		} catch {
			return undefined;
		}
		void enviado.borrarPendientes(cajon, adonde).catch(() => {});
		return datos;
	}

	private constructor(diario: Diario, cajon: Cajon, adonde: Destino) {
		this.#diario = diario;
		this.#cajon = cajon;
		this.#destino = adonde;
	}

	get estado(): EstadoDatosDeUso {
		const { partida, sesion } = this.#diario;
		return {
			...consentimiento.leer(partida, sesion.juego),
			pendientes: this.#envio?.pendientes ?? 0,
			prueba: this.#destino.prueba
		};
	}

	/**
	 * «Compartir datos de uso». `false` si no se ha marcado la edad o no se puede guardar. Se comparte lo
	 * que se juegue desde ahora: nada de lo de antes.
	 */
	async compartir(tieneLaEdad: boolean): Promise<boolean> {
		if (!consentimiento.aceptar(this.#diario.partida, tieneLaEdad)) return false;
		if (!this.#envio && this.estado.comparte) await this.#encender();
		this.alCambiar?.();
		return true;
	}

	/** «Ahora no», o jugar sin contestar (`contestando = false`). */
	ahoraNo(contestando = true): void {
		consentimiento.ahoraNo(this.#diario.partida, contestando);
		this.alCambiar?.();
	}

	/** Apaga el ajuste: lo pendiente se borra sin enviarse. */
	async apagar(): Promise<void> {
		consentimiento.apagar(this.#diario.partida);
		const envio = this.#envio;
		this.#envio = undefined;
		await envio?.parar();
		this.#diario.escuchar(undefined);
		this.alCambiar?.();
	}

	/** Lo que se ha enviado desde esta partida, la última sesión primero. */
	enviado(): Promise<Enviada[]> {
		return enviado.loEnviado(this.#cajon, this.#diario.partida);
	}

	/** «Descargar lo enviado». */
	async descargarEnviado(): Promise<void> {
		const dia = new Date().toISOString().slice(0, 10);
		const nombre = `revientacajas-datos-enviados-${dia}.json`;
		await descargar(nombre, enviado.archivoDeLoEnviado(await this.enviado()));
	}

	/**
	 * «Borrar lo enviado». Las sesiones borradas o, si no se ha podido, `null`: se volverá a intentar la
	 * próxima vez que se abra el juego. Si se comparte, se sigue compartiendo a partir de ahora.
	 */
	async borrarEnviado(): Promise<number | null> {
		await this.#envio?.cambiarDeNumero();
		const { partida } = this.#diario;
		return enviado.borrarLoEnviado(this.#cajon, this.#destino, partida);
	}

	/** La página deja de verse: puede que no vuelva. */
	alIrse(): void {
		void this.#envio?.mandar(true);
	}

	/** La partida se cierra. Después de cerrar el diario, para que salga lo último. */
	soltar(): void {
		this.#envio?.soltar();
	}

	/** Borra lo que quede de las partidas que ya no están. */
	limpiar(partidas: ReadonlySet<string>): Promise<void> {
		return enviado.olvidarHuerfanas(this.#cajon, partidas);
	}

	async #encender(): Promise<void> {
		this.#envio = await Envio.empezar(this.#diario, this.#cajon, this.#destino);
		this.#envio.alCambiar = () => this.alCambiar?.();
		this.#envio.alCerrarse = () => {
			this.#envio = undefined;
			this.#diario.escuchar(undefined);
			this.alCambiar?.();
		};
	}
}

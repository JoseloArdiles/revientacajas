// El código que se está escribiendo: el de un reto, el de una etapa o el del taller libre.
//
// Se guarda solo, en la carpeta del taller (`escritorio/src/trabajos.rs`), y un rato después de dejar de
// teclear se comprueba con `rustc`, sin ejecutar nada (se apaga en Ajustes: «Comprobar mientras escribo»).
import {
	abrirEnEditor,
	comprobarCodigo,
	guardarTrabajo,
	leerTrabajo,
	olvidarTrabajo,
	type Archivo,
	type Diagnostico,
	type FirmaDistinta
} from '#lib/taller.ts';
import type { InformeDelTaller } from '#lib/diario/mirado.ts';
import { limiteVisto } from '#lib/diario/pantallas.svelte.ts';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { mensaje, taller } from './estado.svelte.ts';

const GUARDAR_A_LOS = 400;
/** Lo que dice el plan (4.6.4, T13). */
const COMPROBAR_A_LOS = 800;

export class Trabajo {
	/** El identificador del reto, el de la etapa o `LIBRE`. */
	readonly id: string;
	private readonly original: readonly Archivo[];
	private readonly reto: string | null;

	archivos = $state.raw<readonly Archivo[]>([]);
	/** El archivo que se ve. */
	cual = $state(0);
	/** Cambia cuando el código no lo cambia quien escribe: el editor se crea otra vez. */
	version = $state(0);
	diagnosticos = $state.raw<readonly Diagnostico[]>([]);
	/** Las funciones que ya no se llaman o no reciben lo que pide el reto. */
	firmas = $state.raw<readonly FirmaDistinta[]>([]);
	problema = $state('');
	aviso = $state('');

	readonly archivo = $derived(this.archivos[this.cual]);
	readonly tocado = $derived.by(
		() =>
			this.archivos.length !== this.original.length ||
			this.archivos.some((a, i) => a.codigo !== this.original[i]?.codigo)
	);

	private fuera = false;
	/** Lo de aquí es más nuevo que lo del disco. */
	private falta = false;
	private paraGuardar: ReturnType<typeof setTimeout> | undefined;
	private paraComprobar: ReturnType<typeof setTimeout> | undefined;

	/** `reto`: el que se comprueba. Sin él, el código es de quien juega y no hay nada que respetar. */
	constructor(id: string, original: readonly Archivo[], reto: string | null = null) {
		this.id = id;
		this.original = original;
		this.reto = reto;
		this.archivos = original;
	}

	/** Lo que se dejó escrito la última vez, si hay algo. */
	async abrir(): Promise<void> {
		try {
			const guardados = await this.guardados();
			if (guardados) this.poner(guardados);
		} catch (e) {
			this.problema = mensaje(e);
		}
		void this.comprobar();
	}

	escribir(texto: string): void {
		if (this.archivo?.codigo === texto) return;
		this.archivos = this.archivos.map((a, i) => (i === this.cual ? { ...a, codigo: texto } : a));
		this.aviso = '';
		this.falta = true;
		clearTimeout(this.paraGuardar);
		this.paraGuardar = setTimeout(() => void this.guardar(), GUARDAR_A_LOS);
		this.comprobarLuego();
	}

	async guardar(): Promise<void> {
		clearTimeout(this.paraGuardar);
		this.paraGuardar = undefined;
		const { archivos } = this;
		try {
			await guardarTrabajo(this.id, [...archivos]);
			if (this.archivos === archivos) this.falta = false;
			this.problema = '';
		} catch (e) {
			this.problema = mensaje(e);
		}
	}

	/** «Restaurar el original», ya confirmado. */
	async restaurar(): Promise<void> {
		clearTimeout(this.paraGuardar);
		this.paraGuardar = undefined;
		try {
			await olvidarTrabajo(this.id);
			this.falta = false;
			this.poner(this.original);
			this.aviso = 'Es el código del principio.';
		} catch (e) {
			this.problema = mensaje(e);
		}
	}

	/** Cambia unos archivos por otros con la misma ruta: las piezas de las fases de antes. */
	async cambiarPiezas(piezas: readonly Archivo[], aviso: string): Promise<void> {
		this.poner(this.archivos.map((a) => piezas.find((p) => p.ruta === a.ruta) ?? a));
		this.aviso = aviso;
		await this.guardar();
		void this.comprobar();
	}

	/** «Abrir en mi editor». */
	async abrirFuera(): Promise<void> {
		this.problema = '';
		try {
			const editor = await abrirEnEditor(this.id, [...this.archivos]);
			this.fuera = true;
			this.aviso =
				editor === 'visual_studio_code'
					? 'Abierto en Visual Studio Code. Guarda allí y, al volver aquí, estará lo que hayas cambiado.'
					: 'Abierto con el programa que tiene Windows para los archivos `.rs`. Guarda allí y, al volver aquí, estará lo que hayas cambiado.';
		} catch (e) {
			this.problema = mensaje(e);
		}
	}

	/** Se vuelve al juego: trae lo que se haya cambiado en el otro editor. */
	async volver(): Promise<void> {
		if (!this.fuera || this.falta) return;
		try {
			const guardados = await this.guardados();
			if (!guardados || iguales(guardados, this.archivos)) return;
			this.poner(guardados);
			this.aviso = 'Aquí está lo que has cambiado en tu editor.';
			void this.comprobar();
		} catch (e) {
			this.problema = mensaje(e);
		}
	}

	/** Compila o ejecuta lo que hay escrito, y se queda con lo que diga `rustc`. */
	async probar<T extends InformeDelTaller>(
		con: (archivos: Archivo[]) => Promise<T>,
		diagnosticosDe: (informe: T) => readonly Diagnostico[]
	): Promise<T | undefined> {
		clearTimeout(this.paraComprobar);
		await this.guardarLoQueFalte();
		const { archivos } = this;
		const informe = await taller.hacer(() => con([...archivos]));
		if (informe) limiteVisto(informe);
		if (this.archivos !== archivos) this.comprobarLuego();
		else if (informe) this.diagnosticos = diagnosticosDe(informe);
		return informe;
	}

	/**
	 * Al taparse la ventana. Solo si falta algo: con el código abierto en otro editor, guardar lo de aquí borraría lo que se
	 * haya cambiado allí.
	 */
	async guardarLoQueFalte(): Promise<void> {
		if (this.falta) await this.guardar();
	}

	/** Al irse de la pantalla. */
	soltar(): void {
		clearTimeout(this.paraComprobar);
		void this.guardarLoQueFalte();
	}

	/**
	 * Lo que hay en la carpeta, en el orden de siempre: el disco lo da por orden alfabético. Los que ha añadido quien juega,
	 * al final.
	 */
	private async guardados(): Promise<Archivo[] | null> {
		const puesto = ({ ruta }: Archivo) => {
			const suyo = this.original.findIndex((a) => a.ruta === ruta);
			return suyo < 0 ? this.original.length : suyo;
		};
		const guardados = await leerTrabajo(this.id);
		return guardados && guardados.toSorted((a, b) => puesto(a) - puesto(b));
	}

	private poner(archivos: readonly Archivo[]) {
		this.archivos = archivos;
		this.cual = Math.min(this.cual, archivos.length - 1);
		this.diagnosticos = [];
		this.firmas = [];
		this.version += 1;
	}

	private comprobarLuego() {
		clearTimeout(this.paraComprobar);
		this.paraComprobar = setTimeout(() => void this.comprobar(), COMPROBAR_A_LOS);
	}

	/** Mientras se compila no se comprueba: pararía la compilación. */
	private async comprobar() {
		if (!taller.listo || taller.trabajando || !ajustes.valores.comprobarAlEscribir) return;
		const { archivos } = this;
		try {
			const informe = await comprobarCodigo(this.reto, [...archivos]);
			if (informe.parado || this.archivos !== archivos) return;
			this.diagnosticos = informe.diagnosticos;
			this.firmas = informe.firmas;
		} catch (e) {
			// Comprobar es una ayuda: si falla, lo dirá el botón de compilar.
			console.error('No se ha podido comprobar el código:', e);
		}
	}
}

const iguales = (unos: readonly Archivo[], otros: readonly Archivo[]): boolean =>
	unos.length === otros.length &&
	unos.every((a, i) => a.ruta === otros[i]?.ruta && a.codigo === otros[i]?.codigo);

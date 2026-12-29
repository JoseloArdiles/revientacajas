// «Exportar progreso» (P26, plan 4.11.2): sin diálogo propio. En la web es una descarga; en el escritorio se
// pregunta dónde. Lo que ha pasado se dice con un aviso.
import { descargar, nombreDeArchivo } from '#lib/archivos.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import { avisos } from '#lib/interfaz/avisos.svelte.ts';
import { archivo_de_partida } from '#lib/nucleo/motor.ts';
import { almacen } from './almacen.ts';

export async function exportarPartida(id: string, alias: string): Promise<void> {
	try {
		const nombre = nombreDeArchivo(alias);
		// Si es la que se está jugando, con lo último que se ha hecho. Y si no se puede guardar, la copia sale de lo que
		// se está jugando: es justo lo que se perdería.
		const abierta = juego.abierta?.motor.id === id ? juego.abierta : undefined;
		const alDia = await abierta?.guardado.ya().then(
			() => true,
			() => false
		);
		const como =
			abierta && !alDia
				? await descargar(nombre, archivo_de_partida(abierta.motor.exportar()))
				: await (await almacen()).exportar(id, nombre);
		if (como === 'guardado') avisos.poner({ tipo: 'exito', titulo: `Progreso exportado: ${nombre}` });
		if (como === 'vacio') {
			avisos.poner({ tipo: 'informacion', titulo: 'Todavía no hay nada que exportar.' });
		}
	} catch (e) {
		console.error(e);
		avisos.poner({
			tipo: 'aviso',
			titulo: 'No se ha podido exportar.',
			texto: 'Comprueba que hay espacio en la carpeta elegida y vuelve a intentarlo.'
		});
	}
}

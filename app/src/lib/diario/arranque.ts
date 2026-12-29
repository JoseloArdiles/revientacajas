// Lo que tarda el juego en estar listo al abrir la página.
import type { Diario } from './diario.ts';

let medido = false;

/**
 * La partida ya está abierta y se puede jugar. Se mide una vez por página, y solo si se ha abierto sola: si antes se
 * ha pulsado algo, el reloj cuenta también lo que ha tardado la persona.
 */
export function arranqueListo({ abierta }: { abierta: { diario: Diario } | undefined }): void {
	if (medido || !abierta) return;
	medido = true;
	if (navigator.userActivation?.hasBeenActive === false) {
		abierta.diario.apuntar({ que: 'arranque', ms: Math.round(performance.now()) });
	}
}

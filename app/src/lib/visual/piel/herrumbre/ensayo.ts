// Lo que dice una prueba en la lámina de los ensayos (L18), partido para subrayar lo que hay que mirar.

export interface Trozo {
	texto: string;
	/** Lo que cambia entre `left` y `right`, o el trozo que esperaba `should_panic`. */
	distinto?: boolean;
}

const CAMPO = /^(left|right|panic message|expected substring): (.*)$/;

/** Lo que dice cada campo, entero, y lo que ocupa. Un renglón que no empieza un campo sigue el de arriba. */
interface Campo {
	cual: string;
	valor: string;
}

/** Cada renglón, en trozos. Si `left` y `right` (o el mensaje y lo esperado) no están los dos, tal cual. */
export function renglonesDeEnsayo(renglones: readonly string[]): Trozo[][] {
	const campos: Campo[] = [];
	for (const renglon of renglones) {
		const [, cual, valor = ''] = CAMPO.exec(renglon) ?? [];
		const ultimo = campos.at(-1);
		if (cual) campos.push({ cual, valor });
		// Al partirlo se ha quitado un espacio.
		else if (ultimo) ultimo.valor += ` ${renglon}`;
	}
	let campo: Campo | undefined;
	let leido = 0;
	return renglones.map((renglon) => {
		const [, cual] = CAMPO.exec(renglon) ?? [];
		if (cual) {
			campo = campos.find((c) => c.cual === cual);
			leido = -`${cual}: `.length;
		}
		if (!campo) return [{ texto: renglon }];
		const marca = loQueHayQueMirar(campo, campos) ?? [0, 0];
		const [desde, hasta] = marca.map((n) => Math.min(Math.max(n - leido, 0), renglon.length)) as [number, number];
		leido += renglon.length + 1;
		// Los dos valores empiezan en la misma columna, como en la terminal.
		const margen = cual === 'left' && campos.some((c) => c.cual === 'right') ? ' ' : '';
		return [
			{ texto: margen + renglon.slice(0, desde) },
			{ texto: renglon.slice(desde, hasta), distinto: true },
			{ texto: renglon.slice(hasta) }
		].filter(({ texto }) => texto !== '');
	});
}

/** De qué letra a qué letra del valor de un campo, comparado con su pareja. */
function loQueHayQueMirar({ cual, valor }: Campo, campos: readonly Campo[]): [number, number] | undefined {
	const el = (otro: string) => campos.find((c) => c.cual === otro)?.valor;
	const esperado = el('expected substring')?.slice(1, -1);
	const mensaje = el('panic message');
	switch (cual) {
		case 'left':
		case 'right': {
			const otro = el(cual === 'left' ? 'right' : 'left');
			if (otro === undefined) return undefined;
			// En un texto cuenta cada letra. El 0 de 10 no es el 0 de 0: un número se mira entero.
			return valor.startsWith('"') ? loDistinto(valor, otro) : [0, valor.length];
		}
		case 'expected substring':
			return mensaje === undefined ? undefined : [1, valor.length - 1];
		default: {
			// Si no está, no hay nada que subrayar en el mensaje.
			const encaja = esperado === undefined ? -1 : valor.indexOf(esperado);
			return encaja < 0 ? undefined : [encaja, encaja + (esperado?.length ?? 0)];
		}
	}
}

/** `valor` sin lo que tiene igual que `otro` al principio y al final. */
function loDistinto(valor: string, otro: string): [number, number] {
	const corto = Math.min(valor.length, otro.length);
	let igual = 0;
	while (igual < corto && valor[igual] === otro[igual]) igual++;
	let final = 0;
	while (final < corto - igual && valor.at(-1 - final) === otro.at(-1 - final)) final++;
	return [igual, valor.length - final];
}

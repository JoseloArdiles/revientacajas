// El instalador de Windows que se ofrece en `/escritorio` (P33, plan 4.10.4 y 6.11.3).
//
// Al publicar una versión de escritorio se rellenan las dos constantes de abajo, y la página enseña sola el botón, la
// huella y la orden para comprobarla. Van juntas: con una sola, la página no ofrece nada.

/**
 * La dirección del instalador en GitHub, entera y con su versión:
 * `https://github.com/JoseloArdiles/revientacajas/releases/download/v0.2.0/Revientacajas_0.2.0_x64-setup.exe`.
 * No vale la de «la última versión»: la huella es de un archivo concreto.
 */
export const INSTALADOR: string = '';

/** Su SHA-256: las 64 cifras del archivo `.sha256` que se publica a su lado. */
export const HUELLA: string = '';

export interface Descarga {
	url: string;
	/** El nombre con el que se guarda: `Revientacajas_0.2.0_x64-setup.exe`. */
	archivo: string;
	/** La página de esa versión en GitHub, donde está la misma huella. */
	version: string;
	huella: string;
	/** La orden de PowerShell que compara las dos huellas y contesta `True` o `False`. */
	orden: string;
}

/** Lo que hace falta para ofrecer la descarga, o `undefined` si aún no hay ninguna o a los datos les falta algo. */
export function descargaDe(url = INSTALADOR, huella = HUELLA): Descarga | undefined {
	const partes = /^(https:\/\/github\.com\/[\w-]+\/[\w-]+\/releases)\/download\/(v[\d.]+)\/([\w.-]+-setup\.exe)$/.exec(url);
	if (!partes || !/^[0-9a-f]{64}$/i.test(huella)) return undefined;
	const [, versiones, etiqueta, archivo] = partes as unknown as [string, string, string, string];
	return {
		url,
		archivo,
		version: `${versiones}/tag/${etiqueta}`,
		huella: huella.toLowerCase(),
		// `-eq` no distingue mayúsculas, y PowerShell escribe la huella con ellas.
		orden: `(Get-FileHash "$HOME\\Downloads\\${archivo}").Hash -eq "${huella.toLowerCase()}"`
	};
}

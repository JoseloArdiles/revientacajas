// El Playground oficial de Rust: una página que compila lo que se le manda. El programa va en la dirección, así
// que no sale de aquí hasta que se pulsa el enlace.
export function enElPlayground(programa: string): string {
	const datos = new URLSearchParams({
		version: 'stable',
		mode: 'debug',
		edition: '2024',
		code: programa
	});
	return `https://play.rust-lang.org/?${datos}`;
}

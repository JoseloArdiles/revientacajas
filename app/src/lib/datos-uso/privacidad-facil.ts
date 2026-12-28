// La política de privacidad en frases cortas, para quien tiene puesta «Lectura fácil» (P37; reglas en el plan, 4.15.6).
// Dice lo mismo que el texto completo de `routes/privacidad`, sin las tablas de detalle: si cambia uno, cambia el otro.
//
// BORRADOR, como el texto completo: falta la revisión de DO07.

export interface Apartado {
	id: string;
	titulo: string;
	/** Un párrafo por elemento. */
	texto: string[];
}

export const PRIVACIDAD_FACIL: Apartado[] = [
	{
		id: 'quien',
		titulo: 'Quién es responsable',
		texto: ['JoseloArdiles hace Revientacajas desde Perú.']
	},
	{
		id: 'no',
		titulo: 'Lo que no recogemos',
		texto: [
			'No pedimos cuenta, correo, nombre ni lugar. No hay publicidad. No hay cookies de otras empresas.',
			'El proyecto no guarda tu IP. La IP es el número de tu conexión a internet.',
			'Cloudflare es la empresa que lleva la web hasta tu equipo. Usa tu IP para la conexión y para frenar abusos. Si bloquea una petición, el responsable puede verla durante 31 días.',
			'«Leer en voz alta» usa las voces de tu sistema. Si no hay ninguna en español, tu navegador puede pedirla fuera. Entonces sale el texto del juego, y nunca uno tuyo.'
		]
	},
	{
		id: 'equipo',
		titulo: 'Lo que guarda tu equipo',
		texto: [
			'Tu equipo guarda tus partidas, tus ajustes y el diario de cada partida. También guarda durante 30 días las partidas que borras. Así puedes seguir jugando.',
			'Nada de eso se envía. Si compartes datos de uso, tu equipo guarda también lo que espera para salir y una copia de lo enviado.'
		]
	},
	{
		id: 'uso',
		titulo: 'Los datos de uso',
		texto: [
			'Los datos de uso cuentan cómo va el juego: qué ruedas cuestan, qué ayudas se usan y qué fallos salen. Sirven para mejorar los retos, la dificultad y las explicaciones.',
			'El juego te pregunta una vez por partida, después del prólogo. Si no dices que sí, no sale nada.',
			'Nunca sale lo que escribes: ni tus respuestas ni tu código. Tampoco salen tu alias, la hora a la que juegas ni tus ajustes de accesibilidad.',
			'Cada vez que juegas, lo enviado lleva un número al azar. El número cambia cada vez y no dice quién eres.',
			'Si juega poca gente, alguien podría adivinar que dos sesiones son de la misma persona. Por eso lo tratamos como datos personales.',
			'No decidimos nada sobre ti con estos datos. No hacemos un perfil tuyo. No los vendemos ni los damos a nadie. El juego es el mismo si no los compartes.',
			'Puede que la recogida esté cerrada aunque veas la pregunta. El juego lo sabe al primer envío. Entonces te lo dice y no envía nada más.'
		]
	},
	{
		id: 'porque',
		titulo: 'Por qué podemos hacerlo',
		texto: [
			'Podemos hacerlo porque tú lo aceptas. Tu equipo apunta qué día aceptaste y qué versión de este texto. Con lo enviado va solo el número de esa versión.'
		]
	},
	{
		id: 'edad',
		titulo: 'La edad',
		texto: [
			'Para compartir datos de uso tienes que tener 16 años o más. Lo confirmas con una casilla. Para jugar no hace falta ninguna edad.'
		]
	},
	{
		id: 'quienmas',
		titulo: 'Quién más interviene',
		texto: [
			'Cloudflare, Inc. es una empresa de Estados Unidos. Lleva la web del juego y guarda los datos de uso por encargo del proyecto. Los guarda en servidores de la Unión Europea.',
			'Su contrato incluye las reglas de la Unión Europea para los datos que salgan de ella.'
		]
	},
	{
		id: 'cuanto',
		titulo: 'Cuánto tiempo se guarda',
		texto: [
			'Lo enviado se guarda 180 días en el servidor. Después se borra solo. Tú puedes borrarlo antes. Las copias de seguridad duran hasta 7 días más.',
			'Los totales de cada mes se guardan 3 años como mucho. En un total no se puede separar lo de nadie.',
			'Lo que espera para salir está en tu equipo 14 días como mucho. La copia de lo enviado está en tu equipo 180 días.'
		]
	},
	{
		id: 'derechos',
		titulo: 'Lo que puedes hacer',
		texto: [
			'Puedes cambiar de idea cuando quieras. El interruptor está en Ajustes, en «Tus datos». Al apagarlo, desde ese momento no sale nada.',
			'En esa misma pantalla puedes ver lo enviado, descargarlo y borrarlo. También puedes pedir por escrito que se borre. La respuesta llega en 10 días hábiles como mucho.',
			'Lo enviado solo se une contigo por los números de sesión que guarda tu equipo. Si se pierden, nadie puede saber qué era tuyo. Se borrará solo a los 180 días.',
			'Al borrar tu partida puedes borrar también lo que enviaste desde ella.',
			'Puedes reclamar ante la autoridad de tu país. En Perú es la Autoridad Nacional de Protección de Datos Personales. En España es la Agencia Española de Protección de Datos.'
		]
	},
	{
		id: 'seguridad',
		titulo: 'Seguridad',
		texto: [
			'Todo viaja cifrado: nadie puede leerlo por el camino. Solo el responsable puede entrar en la base de datos. Si un fallo te afectara, lo contaríamos en esta página.',
			'El código del juego y el del servidor son públicos. Cualquiera puede comprobar lo que aquí se dice.'
		]
	},
	{
		id: 'escritorio',
		titulo: 'En el escritorio',
		texto: [
			'Todo lo anterior vale también en el escritorio. El taller compila tu código en tu equipo y nunca lo envía.',
			'«Buscar actualizaciones» pregunta a GitHub. Los enlaces a otras webs se abren en tu navegador.'
		]
	},
	{
		id: 'cambios',
		titulo: 'Si esto cambia',
		texto: [
			'Cambiarán el número y la fecha de arriba. Si queremos compartir algo más, te lo preguntaremos antes. Mientras no contestes, no saldrá nada.'
		]
	}
];

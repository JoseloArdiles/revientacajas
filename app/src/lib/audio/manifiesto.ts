// GENERADO por `node arte/audio/generar.mjs`. No lo edites a mano: cambia la receta y vuelve a ejecutarlo.
import type { Manifiesto } from './tipos.ts';

/** Dónde está cada sonido del juego. */
export const MANIFIESTO: Manifiesto = {
	paquetes: [
		{
			archivos: {
				webm: '/audio/comun_efectos-interfaz.742f2440.webm',
				m4a: '/audio/comun_efectos-interfaz.4135fc7c.m4a'
			},
			cuando: 'inicio',
			efectos: {
				ui_tecla: [
					{ inicio: 0, duracion: 0.045 },
					{ inicio: 0.15, duracion: 0.045 },
					{ inicio: 0.3, duracion: 0.045 },
					{ inicio: 0.45, duracion: 0.045 }
				],
				ui_interruptor: [{ inicio: 0.6, duracion: 0.09 }, { inicio: 0.79, duracion: 0.09 }],
				ui_regulador: [
					{ inicio: 0.98, duracion: 0.03 },
					{ inicio: 1.11, duracion: 0.03 },
					{ inicio: 1.24, duracion: 0.03 }
				],
				modo_luz: [{ inicio: 1.37, duracion: 0.13 }, { inicio: 1.6, duracion: 0.13 }],
				ficha_papel: [
					{ inicio: 1.83, duracion: 0.17 },
					{ inicio: 2.1, duracion: 0.17 },
					{ inicio: 2.37, duracion: 0.17 }
				],
				tranvia: [{ inicio: 2.64, duracion: 0.95 }],
				llave_oxidada: [{ inicio: 3.69, duracion: 0.34 }],
				ferro_pasos: [{ inicio: 4.17, duracion: 1 }]
			}
		},
		{
			archivos: {
				webm: '/audio/comun_efectos-caja.1c90cbb0.webm',
				m4a: '/audio/comun_efectos-caja.e1650b59.m4a'
			},
			cuando: 'caja',
			efectos: {
				dial_trinquete: [
					{ inicio: 0, duracion: 0.04 },
					{ inicio: 0.14, duracion: 0.04 },
					{ inicio: 0.28, duracion: 0.04 },
					{ inicio: 0.42, duracion: 0.04 },
					{ inicio: 0.56, duracion: 0.04 },
					{ inicio: 0.7, duracion: 0.04 }
				],
				rueda_alineada: [
					{ inicio: 0.84, duracion: 0.25 },
					{ inicio: 1.19, duracion: 0.25 },
					{ inicio: 1.54, duracion: 0.25 }
				],
				cerca_cae: [{ inicio: 1.89, duracion: 0.34 }],
				pestillo: [
					{ inicio: 2.33, duracion: 0.17 },
					{ inicio: 2.6, duracion: 0.17 },
					{ inicio: 2.87, duracion: 0.17 },
					{ inicio: 3.14, duracion: 0.17 }
				],
				puerta_abre: [
					{ inicio: 3.41, duracion: 0.7 },
					{ inicio: 3.41, duracion: 0.7 },
					{ inicio: 4.21, duracion: 0.95 },
					{ inicio: 4.21, duracion: 0.95 },
					{ inicio: 5.26, duracion: 1.15 },
					{ inicio: 5.26, duracion: 1.15 }
				],
				luz_dentro: [{ inicio: 6.51, duracion: 1.4 }],
				sello_conforme: [{ inicio: 8.01, duracion: 0.22 }, { inicio: 8.33, duracion: 0.22 }],
				escribano_lee: [{ inicio: 8.69, duracion: 1.6 }],
				escribano_rechaza: [{ inicio: 10.43, duracion: 0.62 }, { inicio: 11.15, duracion: 0.62 }],
				nota_margen: [{ inicio: 11.87, duracion: 0.28 }, { inicio: 12.25, duracion: 0.28 }],
				alarma_suave: [{ inicio: 12.63, duracion: 0.75 }],
				alarma_general: [{ inicio: 13.48, duracion: 1.3 }],
				linterna: [{ inicio: 14.88, duracion: 0.62 }],
				estetoscopio: [{ inicio: 15.6, duracion: 0.8 }],
				monedas: [
					{ inicio: 16.5, duracion: 0.5 },
					{ inicio: 17.1, duracion: 0.5 },
					{ inicio: 17.7, duracion: 0.5 }
				],
				insignia: [
					{ inicio: 18.3, duracion: 0.92 },
					{ inicio: 19.32, duracion: 0.92 },
					{ inicio: 20.34, duracion: 0.92 },
					{ inicio: 21.36, duracion: 0.92 }
				]
			}
		}
	],
	lugares: {
		plano: {
			ambiente: {
				archivos: {
					webm: '/audio/comun_ambiente-plano.ef6876b8.webm',
					m4a: '/audio/comun_ambiente-plano.d69cb2b9.m4a'
				},
				inicio: 0.1,
				duracion: 20,
				subtitulo: 'lluvia en los cristales; un reloj de pared'
			},
			musica: {
				ritmo: { ppm: 72, pulsos: 4, compases: 20 },
				inicio: 0.1,
				pista: {
					webm: '/audio/comun_musica-portada.9ca16d62.webm',
					m4a: '/audio/comun_musica-portada.760dbf4e.m4a'
				},
				subtitulo: 'música: piano, contrabajo y trompeta con sordina'
			}
		},
		p00: {
			ambiente: {
				archivos: {
					webm: '/audio/p00_ambiente.e9d159ca.webm',
					m4a: '/audio/p00_ambiente.abd54191.m4a'
				},
				inicio: 0.1,
				duracion: 34,
				subtitulo: 'lluvia en la marquesina'
			},
			musica: {
				ritmo: { ppm: 64, pulsos: 4, compases: 18 },
				inicio: 0.1,
				pista: { webm: '/audio/p00_musica.3a0f375b.webm', m4a: '/audio/p00_musica.a5fd02e6.m4a' },
				subtitulo: 'música: piano solo'
			}
		},
		p01: {
			ambiente: {
				archivos: {
					webm: '/audio/p01_ambiente.a143a8e7.webm',
					m4a: '/audio/p01_ambiente.fe15db70.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'gotas en los canalones'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 4, compases: 24 },
				inicio: 0.1,
				pista: { webm: '/audio/p01_musica.610c98b1.webm', m4a: '/audio/p01_musica.4c5c4079.m4a' },
				subtitulo: 'música: contrabajo y escobillas'
			}
		},
		p02: {
			ambiente: {
				archivos: {
					webm: '/audio/p02_ambiente.6579243a.webm',
					m4a: '/audio/p02_ambiente.f1d64496.m4a'
				},
				inicio: 0.1,
				duracion: 34,
				subtitulo: 'viento en los toldos; una báscula que se asienta'
			},
			musica: {
				ritmo: { ppm: 96, pulsos: 3, compases: 36 },
				inicio: 0.1,
				pista: { webm: '/audio/p02_musica.cfdd9694.webm', m4a: '/audio/p02_musica.624094e8.m4a' },
				subtitulo: 'música: un organillo'
			}
		},
		p03: {
			ambiente: {
				archivos: {
					webm: '/audio/p03_ambiente.3a88082e.webm',
					m4a: '/audio/p03_ambiente.e42397c7.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'relojes de pared; una lima y una máquina de coser'
			},
			musica: {
				ritmo: { ppm: 100, pulsos: 4, compases: 28 },
				inicio: 0.1,
				pista: { webm: '/audio/p03_musica.feedfa4b.webm', m4a: '/audio/p03_musica.c9e3c434.m4a' },
				subtitulo: 'música: marimba y percusión de taller'
			}
		},
		p04: {
			ambiente: {
				archivos: {
					webm: '/audio/p04_ambiente.9a314c33.webm',
					m4a: '/audio/p04_ambiente.d641892e.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'cables que zumban; un tranvía en la curva, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 120, pulsos: 4, compases: 32 },
				inicio: 0.1,
				pista: { webm: '/audio/p04_musica.113081b6.webm', m4a: '/audio/p04_musica.a47b8a6e.m4a' },
				subtitulo: 'música: clarinete, vibráfono y guitarra de swing'
			}
		},
		p05: {
			ambiente: {
				archivos: {
					webm: '/audio/p05_ambiente.c2fffd73.webm',
					m4a: '/audio/p05_ambiente.43d7eb99.m4a'
				},
				inicio: 0.1,
				duracion: 35,
				subtitulo: 'agua contra el muelle; una sirena de niebla, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 60, pulsos: 4, compases: 16 },
				inicio: 0.1,
				pista: { webm: '/audio/p05_musica.704859fd.webm', m4a: '/audio/p05_musica.7e1247b8.m4a' },
				subtitulo: 'música: bandoneón lento y metales graves'
			}
		},
		p06: {
			ambiente: {
				archivos: {
					webm: '/audio/p06_ambiente.f4c805d3.webm',
					m4a: '/audio/p06_ambiente.e5779951.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'silencio de biblioteca; páginas y un reloj de pared, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 80, pulsos: 4, compases: 22 },
				inicio: 0.1,
				pista: { webm: '/audio/p06_musica.94d46b50.webm', m4a: '/audio/p06_musica.78ff4bc1.m4a' },
				subtitulo: 'música: cuarteto de cuerda en pizzicato'
			}
		},
		p07: {
			ambiente: {
				archivos: {
					webm: '/audio/p07_ambiente.00904489.webm',
					m4a: '/audio/p07_ambiente.5839b60b.m4a'
				},
				inicio: 0.1,
				duracion: 34,
				subtitulo: 'máquinas de escribir; un teléfono y una radio, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 96, pulsos: 5, compases: 20 },
				inicio: 0.1,
				pista: { webm: '/audio/p07_musica.951d3360.webm', m4a: '/audio/p07_musica.26782e56.m4a' },
				subtitulo: 'música: contrabajo y caja con escobilla'
			}
		},
		p08: {
			ambiente: {
				archivos: {
					webm: '/audio/p08_ambiente.a7bb53f3.webm',
					m4a: '/audio/p08_ambiente.337e1264.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'murmullo de sala; la ruleta gira y se para'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 4, compases: 24 },
				inicio: 0.1,
				pista: { webm: '/audio/p08_musica.fd2e2225.webm', m4a: '/audio/p08_musica.45df16a6.m4a' },
				subtitulo: 'música: bolero de trompeta con sordina y guitarra española'
			}
		},
		p09: {
			ambiente: {
				archivos: {
					webm: '/audio/p09_ambiente.98295dd6.webm',
					m4a: '/audio/p09_ambiente.38b20aa7.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'un vestíbulo de mármol; pasos y sellos de goma'
			},
			musica: {
				ritmo: { ppm: 96, pulsos: 4, compases: 26 },
				inicio: 0.1,
				pista: { webm: '/audio/p09_musica.54f91b92.webm', m4a: '/audio/p09_musica.63704efd.m4a' },
				subtitulo: 'música: marcha de tuba y flauta'
			}
		},
		p10: {
			ambiente: {
				archivos: {
					webm: '/audio/p10_ambiente.4ff4ed4d.webm',
					m4a: '/audio/p10_ambiente.3c7d5e76.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'un piano en el salón; el ascensor de reja sube y se para'
			},
			musica: {
				ritmo: { ppm: 120, pulsos: 4, compases: 32 },
				inicio: 0.1,
				pista: { webm: '/audio/p10_musica.e52bc2d7.webm', m4a: '/audio/p10_musica.c24204bf.m4a' },
				subtitulo: 'música: trío de piano, contrabajo y escobillas'
			}
		},
		p11: {
			ambiente: {
				archivos: {
					webm: '/audio/p11_ambiente.a09e3550.webm',
					m4a: '/audio/p11_ambiente.bfbcafcd.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'clasificadoras que traquetean; un telégrafo, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 4, compases: 24 },
				inicio: 0.1,
				pista: { webm: '/audio/p11_musica.ccab1c0a.webm', m4a: '/audio/p11_musica.68e2c35e.m4a' },
				subtitulo: 'música: cuerdas y percusión con ritmo de morse'
			}
		},
		p12: {
			ambiente: {
				archivos: {
					webm: '/audio/p12_ambiente.36a4d956.webm',
					m4a: '/audio/p12_ambiente.475745ee.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'el fuego respira con el fuelle; un yunque, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 75, pulsos: 4, compases: 20 },
				inicio: 0.1,
				pista: { webm: '/audio/p12_musica.388b2e43.webm', m4a: '/audio/p12_musica.5f73fa73.m4a' },
				subtitulo: 'música: yunques afinados, fuelle y maza de fragua'
			}
		},
		p13: {
			ambiente: {
				archivos: {
					webm: '/audio/p13_ambiente.88f43d68.webm',
					m4a: '/audio/p13_ambiente.3e2a6701.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'engranajes enormes y un tictac muy grave; palomas en las vigas'
			},
			musica: {
				ritmo: { ppm: 180, pulsos: 12, compases: 16 },
				inicio: 0.1,
				pista: { webm: '/audio/p13_musica.0789f412.webm', m4a: '/audio/p13_musica.6ec95215.m4a' },
				subtitulo: 'música: una celesta sobre el tictac de la torre'
			}
		},
		p14: {
			ambiente: {
				archivos: {
					webm: '/audio/p14_ambiente.39370b2d.webm',
					m4a: '/audio/p14_ambiente.1c7049a7.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'un almacén vacío; goteras en un cubo y una tiza en el suelo'
			},
			musica: {
				ritmo: { ppm: 150, pulsos: 10, compases: 16 },
				inicio: 0.1,
				pista: { webm: '/audio/p14_musica.eeeb2181.webm', m4a: '/audio/p14_musica.beee6fe9.m4a' },
				subtitulo: 'música: un vibráfono que ensaya las mismas cuatro notas'
			}
		},
		p15: {
			ambiente: {
				archivos: {
					webm: '/audio/p15_ambiente.f4f50795.webm',
					m4a: '/audio/p15_ambiente.7ac7e709.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'cintas transportadoras; un escape de vapor y latas que chocan'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 6, compases: 16 },
				inicio: 0.1,
				pista: { webm: '/audio/p15_musica.c0264f09.webm', m4a: '/audio/p15_musica.9dfa3939.m4a' },
				subtitulo: 'música: una marimba que no para y latas afinadas'
			}
		},
		banco: {
			ambiente: {
				archivos: {
					webm: '/audio/banco_ambiente.69a09d42.webm',
					m4a: '/audio/banco_ambiente.8e1975b2.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'silencio y ventilación; el latido de un gran mecanismo'
			},
			musica: {
				ritmo: { ppm: 120, pulsos: 4, compases: 32 },
				inicio: 0.1,
				pista: {
					webm: '/audio/banco_musica.9e6abcc2.webm',
					m4a: '/audio/banco_musica.5d18318a.m4a'
				},
				subtitulo: 'música: big band, con saxos, trompetas y trombones'
			}
		},
		'banco-camara': {
			musica: {
				ritmo: { ppm: 48, pulsos: 4, compases: 14 },
				inicio: 0.1,
				pista: {
					webm: '/audio/banco_musica-camara.7cfcc889.webm',
					m4a: '/audio/banco_musica-camara.7c7332f8.m4a'
				},
				subtitulo: 'música: el mismo tema, muy despacio, en un piano solo'
			}
		}
	}
};

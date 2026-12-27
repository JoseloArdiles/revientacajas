// GENERADO por `node arte/audio/generar.mjs`. No lo edites a mano: cambia la receta y vuelve a ejecutarlo.
import type { Manifiesto } from './tipos.ts';

/** Dónde está cada sonido del juego. */
export const MANIFIESTO: Manifiesto = {
	paquetes: [
		{
			archivos: {
				webm: '/audio/comun_efectos-interfaz.2ab2ecba.webm',
				m4a: '/audio/comun_efectos-interfaz.c2a47c39.m4a'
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
				lija: [{ inicio: 4.13, duracion: 0.42 }],
				ferro_pasos: [{ inicio: 4.69, duracion: 1 }]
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
					webm: '/audio/comun_ambiente-plano.295b33b0.webm',
					m4a: '/audio/comun_ambiente-plano.92271205.m4a'
				},
				inicio: 0.1,
				duracion: 32,
				subtitulo: 'lluvia en los cristales; un reloj de pared'
			},
			musica: {
				ritmo: { ppm: 72, pulsos: 4, compases: 20 },
				inicio: 0.1,
				capas: {
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: {
					webm: '/audio/comun_musica-portada.9ca16d62.webm',
					m4a: '/audio/comun_musica-portada.760dbf4e.m4a'
				},
				subtitulo: 'música: piano, contrabajo y trompeta con sordina',
				entradas: { remate: 'música: toda la orquesta' }
			},
			sueltos: {
				archivos: {
					webm: '/audio/comun_ambiente-plano-sueltos.52e7ab77.webm',
					m4a: '/audio/comun_ambiente-plano-sueltos.fd580f86.m4a'
				},
				subtitulo: 'un tranvía, a lo lejos',
				sonidos: [
					{
						id: 'tranvia',
						trozos: [{ inicio: 0, duracion: 5.08956 }, { inicio: 5.19, duracion: 1.55681 }]
					},
					{
						id: 'farola',
						trozos: [{ inicio: 6.85, duracion: 2.58556 }, { inicio: 9.54, duracion: 1.75833 }]
					}
				]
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
				capas: {
					base: {
						webm: '/audio/p00_musica-base.43129f8c.webm',
						m4a: '/audio/p00_musica-base.0737bc8a.m4a'
					},
					melodia: {
						webm: '/audio/p00_musica-melodia.867f6a52.webm',
						m4a: '/audio/p00_musica-melodia.f7a7a535.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p00_musica.3a0f375b.webm', m4a: '/audio/p00_musica.a5fd02e6.m4a' },
				subtitulo: 'música: piano solo',
				entradas: {
					base: 'música: un piano, solo con la mano izquierda',
					melodia: 'entra la mano derecha',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p00_sueltos.34c96c88.webm', m4a: '/audio/p00_sueltos.2ba49c6a.m4a' },
				subtitulo: 'el silbato de un tren y vapor, a lo lejos',
				sonidos: [
					{
						id: 'silbato',
						afinado: true,
						trozos: [{ inicio: 0, duracion: 3.03185 }, { inicio: 3.14, duracion: 3.47208 }]
					},
					{
						id: 'vapor',
						trozos: [{ inicio: 6.72, duracion: 2.8141 }, { inicio: 9.64, duracion: 2.13573 }]
					}
				]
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
				capas: {
					base: {
						webm: '/audio/p01_musica-base.9dff8411.webm',
						m4a: '/audio/p01_musica-base.ac20704b.m4a'
					},
					melodia: {
						webm: '/audio/p01_musica-melodia.306c9dbe.webm',
						m4a: '/audio/p01_musica-melodia.f4444b34.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p01_musica.610c98b1.webm', m4a: '/audio/p01_musica.4c5c4079.m4a' },
				subtitulo: 'música: contrabajo y escobillas',
				entradas: {
					base: 'música: contrabajo y escobillas',
					melodia: 'entra el vibráfono',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p01_sueltos.9de6b34f.webm', m4a: '/audio/p01_sueltos.d2878c50.m4a' },
				subtitulo: 'una radio y un perro, a lo lejos',
				sonidos: [
					{
						id: 'radio',
						afinado: true,
						trozos: [{ inicio: 0, duracion: 5.58806 }, { inicio: 5.69, duracion: 4.83331 }]
					},
					{
						id: 'perro',
						trozos: [{ inicio: 10.63, duracion: 1.92392 }, { inicio: 12.66, duracion: 1.15206 }]
					}
				]
			}
		},
		p02: {
			ambiente: {
				archivos: {
					webm: '/audio/p02_ambiente.24da5d3f.webm',
					m4a: '/audio/p02_ambiente.88e0f163.m4a'
				},
				inicio: 0.1,
				duracion: 34,
				subtitulo: 'viento en los toldos'
			},
			musica: {
				ritmo: { ppm: 96, pulsos: 3, compases: 36 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p02_musica-base.9d9d7275.webm',
						m4a: '/audio/p02_musica-base.527bb444.m4a'
					},
					melodia: {
						webm: '/audio/p02_musica-melodia.7e1b3cb8.webm',
						m4a: '/audio/p02_musica-melodia.d0097faa.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p02_musica.cfdd9694.webm', m4a: '/audio/p02_musica.624094e8.m4a' },
				subtitulo: 'música: un organillo',
				entradas: {
					base: 'música: un organillo que lleva el compás',
					melodia: 'entra la melodía del organillo',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p02_sueltos.7cd66088.webm', m4a: '/audio/p02_sueltos.f2a087fb.m4a' },
				subtitulo: 'una báscula que se asienta',
				sonidos: [
					{
						id: 'bascula',
						trozos: [
							{ inicio: 0, duracion: 2.07119 },
							{ inicio: 2.18, duracion: 2.47033 },
							{ inicio: 4.76, duracion: 2.00615 }
						]
					}
				]
			}
		},
		p03: {
			ambiente: {
				archivos: {
					webm: '/audio/p03_ambiente.1a168b06.webm',
					m4a: '/audio/p03_ambiente.bca77325.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'relojes de pared'
			},
			musica: {
				ritmo: { ppm: 100, pulsos: 4, compases: 28 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p03_musica-base.6ca7c795.webm',
						m4a: '/audio/p03_musica-base.531aef97.m4a'
					},
					armonia: {
						webm: '/audio/p03_musica-armonia.97ca9327.webm',
						m4a: '/audio/p03_musica-armonia.df0e56b4.m4a'
					},
					melodia: {
						webm: '/audio/p03_musica-melodia.4b41979f.webm',
						m4a: '/audio/p03_musica-melodia.cb072775.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p03_musica.feedfa4b.webm', m4a: '/audio/p03_musica.c9e3c434.m4a' },
				subtitulo: 'música: marimba y percusión de taller',
				entradas: {
					base: 'música: contrabajo, marimba y percusión de taller',
					armonia: 'entran otra marimba y un martillo',
					melodia: 'entra la marimba de la melodía',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p03_sueltos.6e99d358.webm', m4a: '/audio/p03_sueltos.30e37f6a.m4a' },
				subtitulo: 'una lima y una máquina de coser',
				sonidos: [
					{
						id: 'lima',
						trozos: [{ inicio: 0, duracion: 3.7331 }, { inicio: 3.84, duracion: 2.24796 }]
					},
					{
						id: 'coser',
						trozos: [{ inicio: 6.19, duracion: 3.59469 }, { inicio: 9.89, duracion: 2.35727 }]
					}
				]
			}
		},
		p04: {
			ambiente: {
				archivos: {
					webm: '/audio/p04_ambiente.d923b60d.webm',
					m4a: '/audio/p04_ambiente.6b43619f.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'cables que zumban; gotas en las vías'
			},
			musica: {
				ritmo: { ppm: 120, pulsos: 4, compases: 32 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p04_musica-base.ca2298d2.webm',
						m4a: '/audio/p04_musica-base.f8505539.m4a'
					},
					armonia: {
						webm: '/audio/p04_musica-armonia.b147837d.webm',
						m4a: '/audio/p04_musica-armonia.943b0f3a.m4a'
					},
					melodia: {
						webm: '/audio/p04_musica-melodia.1f8488a0.webm',
						m4a: '/audio/p04_musica-melodia.47f19af0.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p04_musica.113081b6.webm', m4a: '/audio/p04_musica.a47b8a6e.m4a' },
				subtitulo: 'música: clarinete, vibráfono y guitarra de swing',
				entradas: {
					base: 'música: guitarra de swing, contrabajo y escobillas',
					armonia: 'entra el vibráfono',
					melodia: 'entra el clarinete',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p04_sueltos.1e0b5a7b.webm', m4a: '/audio/p04_sueltos.40035c27.m4a' },
				subtitulo: 'un tranvía en la curva y su campana, a lo lejos',
				sonidos: [
					{
						id: 'curva',
						trozos: [{ inicio: 0, duracion: 6.53133 }, { inicio: 6.64, duracion: 5.33431 }]
					},
					{
						id: 'campana',
						trozos: [{ inicio: 12.08, duracion: 1.55231 }, { inicio: 13.74, duracion: 1.861 }]
					}
				]
			}
		},
		p05: {
			ambiente: {
				archivos: {
					webm: '/audio/p05_ambiente.0c01de42.webm',
					m4a: '/audio/p05_ambiente.b37ac29c.m4a'
				},
				inicio: 0.1,
				duracion: 35,
				subtitulo: 'agua contra el muelle'
			},
			musica: {
				ritmo: { ppm: 60, pulsos: 4, compases: 16 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p05_musica-base.78d117c4.webm',
						m4a: '/audio/p05_musica-base.96b15a0e.m4a'
					},
					armonia: {
						webm: '/audio/p05_musica-armonia.67128ed6.webm',
						m4a: '/audio/p05_musica-armonia.d1c0b2e0.m4a'
					},
					melodia: {
						webm: '/audio/p05_musica-melodia.dfd4cf4d.webm',
						m4a: '/audio/p05_musica-melodia.c992d5ee.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p05_musica.df898c35.webm', m4a: '/audio/p05_musica.3fa816e4.m4a' },
				subtitulo: 'música: bandoneón lento y metales graves',
				entradas: {
					base: 'música: bandoneón lento',
					armonia: 'entran los trombones',
					melodia: 'entra la melodía del bandoneón',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p05_sueltos.7f104d0a.webm', m4a: '/audio/p05_sueltos.2e46b4ad.m4a' },
				subtitulo: 'gaviotas y una sirena de niebla, a lo lejos',
				sonidos: [
					{
						id: 'gaviotas',
						veces: 2,
						trozos: [
							{ inicio: 0, duracion: 2.38973 },
							{ inicio: 2.49, duracion: 1.54996 },
							{ inicio: 4.14, duracion: 2.74117 }
						]
					},
					{ id: 'sirena', afinado: true, trozos: [{ inicio: 6.99, duracion: 4.86456 }] },
					{
						id: 'cadena',
						trozos: [{ inicio: 11.96, duracion: 3.63617 }, { inicio: 15.7, duracion: 2.8394 }]
					}
				]
			}
		},
		p06: {
			ambiente: {
				archivos: {
					webm: '/audio/p06_ambiente.b7b6e371.webm',
					m4a: '/audio/p06_ambiente.48d757ad.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'silencio de biblioteca; un reloj de pared, a lo lejos'
			},
			musica: {
				ritmo: { ppm: 80, pulsos: 4, compases: 22 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p06_musica-base.23866b23.webm',
						m4a: '/audio/p06_musica-base.cab86e20.m4a'
					},
					armonia: {
						webm: '/audio/p06_musica-armonia.f454a19e.webm',
						m4a: '/audio/p06_musica-armonia.a6f3b460.m4a'
					},
					melodia: {
						webm: '/audio/p06_musica-melodia.a35a82f0.webm',
						m4a: '/audio/p06_musica-melodia.faa98011.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p06_musica.94d46b50.webm', m4a: '/audio/p06_musica.78ff4bc1.m4a' },
				subtitulo: 'música: cuarteto de cuerda en pizzicato',
				entradas: {
					base: 'música: viola y violonchelo en pizzicato',
					armonia: 'entra un violín',
					melodia: 'entra el primer violín',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p06_sueltos.d60aa840.webm', m4a: '/audio/p06_sueltos.182edb96.m4a' },
				subtitulo: 'pasos y páginas',
				sonidos: [
					{
						id: 'pasos',
						trozos: [{ inicio: 0, duracion: 6.03092 }, { inicio: 6.14, duracion: 5.33956 }]
					},
					{
						id: 'hojas',
						veces: 2,
						trozos: [
							{ inicio: 11.58, duracion: 1.27383 },
							{ inicio: 12.96, duracion: 1.2585 },
							{ inicio: 14.32, duracion: 2.53979 }
						]
					}
				]
			}
		},
		p07: {
			ambiente: {
				archivos: {
					webm: '/audio/p07_ambiente.7d593de8.webm',
					m4a: '/audio/p07_ambiente.73e8fabc.m4a'
				},
				inicio: 0.1,
				duracion: 34,
				subtitulo: 'máquinas de escribir'
			},
			musica: {
				ritmo: { ppm: 96, pulsos: 5, compases: 20 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p07_musica-base.21938491.webm',
						m4a: '/audio/p07_musica-base.740f1f2d.m4a'
					},
					armonia: {
						webm: '/audio/p07_musica-armonia.1a7d39de.webm',
						m4a: '/audio/p07_musica-armonia.156e100f.m4a'
					},
					melodia: {
						webm: '/audio/p07_musica-melodia.eb84f79b.webm',
						m4a: '/audio/p07_musica-melodia.684859b3.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p07_musica.951d3360.webm', m4a: '/audio/p07_musica.26782e56.m4a' },
				subtitulo: 'música: contrabajo y caja con escobilla',
				entradas: {
					base: 'música: contrabajo y caja con escobilla',
					armonia: 'entra el piano',
					melodia: 'entra el clarinete',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p07_sueltos.caec9b32.webm', m4a: '/audio/p07_sueltos.e72ecb5c.m4a' },
				subtitulo: 'un teléfono y una radio, a lo lejos',
				sonidos: [
					{
						id: 'telefono',
						trozos: [{ inicio: 0, duracion: 4.6404 }, { inicio: 4.75, duracion: 4.85675 }]
					},
					{
						id: 'radio',
						trozos: [{ inicio: 9.71, duracion: 3.28306 }, { inicio: 13.1, duracion: 2.35881 }]
					}
				]
			}
		},
		p08: {
			ambiente: {
				archivos: {
					webm: '/audio/p08_ambiente.6c607ff3.webm',
					m4a: '/audio/p08_ambiente.296301c1.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'murmullo de sala'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 4, compases: 24 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p08_musica-base.e6899f10.webm',
						m4a: '/audio/p08_musica-base.9abdda59.m4a'
					},
					armonia: {
						webm: '/audio/p08_musica-armonia.92c71aa8.webm',
						m4a: '/audio/p08_musica-armonia.665c8904.m4a'
					},
					melodia: {
						webm: '/audio/p08_musica-melodia.94ef1b15.webm',
						m4a: '/audio/p08_musica-melodia.6a2d77e8.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p08_musica.fd2e2225.webm', m4a: '/audio/p08_musica.45df16a6.m4a' },
				subtitulo: 'música: bolero de trompeta con sordina y guitarra española',
				entradas: {
					base: 'música: guitarra española, contrabajo y maracas',
					armonia: 'entra otra guitarra',
					melodia: 'entra la trompeta con sordina',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p08_sueltos.64760af3.webm', m4a: '/audio/p08_sueltos.0b90e251.m4a' },
				subtitulo: 'la ruleta gira y se para; fichas y vasos',
				sonidos: [
					{
						id: 'ruleta',
						trozos: [{ inicio: 0, duracion: 8.73446 }, { inicio: 8.84, duracion: 6.84025 }]
					},
					{
						id: 'fichas',
						trozos: [
							{ inicio: 15.79, duracion: 1.12235 },
							{ inicio: 17.02, duracion: 1.0059 },
							{ inicio: 18.13, duracion: 1.08281 }
						]
					},
					{
						id: 'vaso',
						trozos: [{ inicio: 19.32, duracion: 0.51342 }, { inicio: 19.94, duracion: 0.85352 }]
					}
				]
			}
		},
		p09: {
			ambiente: {
				archivos: {
					webm: '/audio/p09_ambiente.c8b6ff50.webm',
					m4a: '/audio/p09_ambiente.51b8f991.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'un vestíbulo de mármol; pasos'
			},
			musica: {
				ritmo: { ppm: 96, pulsos: 4, compases: 26 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p09_musica-base.2fe52c29.webm',
						m4a: '/audio/p09_musica-base.c36b0b2d.m4a'
					},
					armonia: {
						webm: '/audio/p09_musica-armonia.19762c47.webm',
						m4a: '/audio/p09_musica-armonia.1069b783.m4a'
					},
					melodia: {
						webm: '/audio/p09_musica-melodia.4e5eaa94.webm',
						m4a: '/audio/p09_musica-melodia.7fe70537.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p09_musica.54f91b92.webm', m4a: '/audio/p09_musica.63704efd.m4a' },
				subtitulo: 'música: marcha de tuba y flauta',
				entradas: {
					base: 'música: marcha de tuba y tambor',
					armonia: 'entran los clarinetes y los trombones',
					melodia: 'entra la flauta',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p09_sueltos.121f1ab8.webm', m4a: '/audio/p09_sueltos.3459aeed.m4a' },
				subtitulo: 'sellos de goma y una ventanilla',
				sonidos: [
					{
						id: 'sellos',
						trozos: [{ inicio: 0, duracion: 4.19496 }, { inicio: 4.3, duracion: 2.32517 }]
					},
					{
						id: 'ventanilla',
						trozos: [{ inicio: 6.73, duracion: 2.95642 }, { inicio: 9.79, duracion: 3.15467 }]
					}
				]
			}
		},
		p10: {
			ambiente: {
				archivos: {
					webm: '/audio/p10_ambiente.0377172a.webm',
					m4a: '/audio/p10_ambiente.5230632d.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'un piano en el salón'
			},
			musica: {
				ritmo: { ppm: 120, pulsos: 4, compases: 32 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p10_musica-base.1ffa7994.webm',
						m4a: '/audio/p10_musica-base.8ae3fb0b.m4a'
					},
					melodia: {
						webm: '/audio/p10_musica-melodia.6b7067c2.webm',
						m4a: '/audio/p10_musica-melodia.f33dc347.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p10_musica.e52bc2d7.webm', m4a: '/audio/p10_musica.c24204bf.m4a' },
				subtitulo: 'música: trío de piano, contrabajo y escobillas',
				entradas: {
					base: 'música: contrabajo, escobillas y un piano que acompaña',
					melodia: 'entra la melodía del piano',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p10_sueltos.4828b0db.webm', m4a: '/audio/p10_sueltos.45287738.m4a' },
				subtitulo: 'el ascensor de reja sube y se para; un timbre',
				sonidos: [
					{
						id: 'ascensor',
						trozos: [{ inicio: 0, duracion: 10.60519 }, { inicio: 10.71, duracion: 8.36231 }]
					},
					{
						id: 'timbre',
						afinado: true,
						trozos: [{ inicio: 19.18, duracion: 0.60433 }, { inicio: 19.89, duracion: 0.59554 }]
					}
				]
			}
		},
		p11: {
			ambiente: {
				archivos: {
					webm: '/audio/p11_ambiente.6f3c6d79.webm',
					m4a: '/audio/p11_ambiente.811b53d7.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'clasificadoras que traquetean'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 4, compases: 24 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p11_musica-base.67ed6905.webm',
						m4a: '/audio/p11_musica-base.77c7cef1.m4a'
					},
					armonia: {
						webm: '/audio/p11_musica-armonia.695a46e0.webm',
						m4a: '/audio/p11_musica-armonia.f3d2ffa5.m4a'
					},
					melodia: {
						webm: '/audio/p11_musica-melodia.38fdd797.webm',
						m4a: '/audio/p11_musica-melodia.a7285f10.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p11_musica.ccab1c0a.webm', m4a: '/audio/p11_musica.68e2c35e.m4a' },
				subtitulo: 'música: cuerdas y percusión con ritmo de morse',
				entradas: {
					base: 'música: percusión con ritmo de morse, viola y contrabajo',
					armonia: 'entran los violonchelos',
					melodia: 'entran los violines',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p11_sueltos.aa1f8666.webm', m4a: '/audio/p11_sueltos.6b3a9eae.m4a' },
				subtitulo: 'un telégrafo y los tubos neumáticos',
				sonidos: [
					{
						id: 'telegrafo',
						afinado: true,
						trozos: [{ inicio: 0, duracion: 7.17235 }, { inicio: 7.28, duracion: 2.55352 }]
					},
					{
						id: 'tubo',
						trozos: [{ inicio: 9.94, duracion: 3.87358 }, { inicio: 13.92, duracion: 2.16667 }]
					}
				]
			}
		},
		p12: {
			ambiente: {
				archivos: {
					webm: '/audio/p12_ambiente.51dfeeb3.webm',
					m4a: '/audio/p12_ambiente.cdfb85de.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'el fuego respira con el fuelle'
			},
			musica: {
				ritmo: { ppm: 75, pulsos: 4, compases: 20 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p12_musica-base.813edd14.webm',
						m4a: '/audio/p12_musica-base.2576714a.m4a'
					},
					armonia: {
						webm: '/audio/p12_musica-armonia.328b1abb.webm',
						m4a: '/audio/p12_musica-armonia.aa08912e.m4a'
					},
					melodia: {
						webm: '/audio/p12_musica-melodia.a12302e9.webm',
						m4a: '/audio/p12_musica-melodia.55cb9da9.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p12_musica.388b2e43.webm', m4a: '/audio/p12_musica.5f73fa73.m4a' },
				subtitulo: 'música: yunques afinados, fuelle y maza de fragua',
				entradas: {
					base: 'música: fuelle, maza de fragua y contrabajo',
					armonia: 'entran los yunques',
					melodia: 'entra el yunque del maestro',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p12_sueltos.9c8527a2.webm', m4a: '/audio/p12_sueltos.fab2d955.m4a' },
				subtitulo: 'un yunque, a lo lejos',
				sonidos: [
					{
						id: 'yunque',
						afinado: true,
						trozos: [
							{ inicio: 0, duracion: 3.17281 },
							{ inicio: 3.28, duracion: 2.10633 },
							{ inicio: 5.49, duracion: 0.99446 }
						]
					}
				]
			}
		},
		p13: {
			ambiente: {
				archivos: {
					webm: '/audio/p13_ambiente.6afd8402.webm',
					m4a: '/audio/p13_ambiente.812acb5a.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'engranajes enormes y un tictac muy grave'
			},
			musica: {
				ritmo: { ppm: 180, pulsos: 12, compases: 16 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p13_musica-base.a9192a24.webm',
						m4a: '/audio/p13_musica-base.77378c87.m4a'
					},
					armonia: {
						webm: '/audio/p13_musica-armonia.e5c0079a.webm',
						m4a: '/audio/p13_musica-armonia.58ed6f2d.m4a'
					},
					melodia: {
						webm: '/audio/p13_musica-melodia.ab1f55df.webm',
						m4a: '/audio/p13_musica-melodia.d8e68063.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p13_musica.0789f412.webm', m4a: '/audio/p13_musica.6ec95215.m4a' },
				subtitulo: 'música: una celesta sobre el tictac de la torre',
				entradas: {
					base: 'música: el tictac de la torre, con violonchelos',
					armonia: 'entran los violines',
					melodia: 'entra la celesta',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p13_sueltos.659168f6.webm', m4a: '/audio/p13_sueltos.8223a024.m4a' },
				subtitulo: 'palomas en las vigas y una campana, a lo lejos',
				sonidos: [
					{
						id: 'palomas',
						veces: 3,
						trozos: [
							{ inicio: 0, duracion: 4.49267 },
							{ inicio: 4.6, duracion: 2.78854 },
							{ inicio: 7.49, duracion: 2.73583 },
							{ inicio: 10.33, duracion: 2.07177 }
						]
					},
					{ id: 'campanada', afinado: true, trozos: [{ inicio: 12.51, duracion: 4.1459 }] }
				]
			}
		},
		p14: {
			ambiente: {
				archivos: {
					webm: '/audio/p14_ambiente.9106588e.webm',
					m4a: '/audio/p14_ambiente.79c9a59a.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'una nave vacía; gotas, muy al fondo'
			},
			musica: {
				ritmo: { ppm: 150, pulsos: 10, compases: 16 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p14_musica-base.4764d5ae.webm',
						m4a: '/audio/p14_musica-base.4a3b40d6.m4a'
					},
					armonia: {
						webm: '/audio/p14_musica-armonia.1cc65bde.webm',
						m4a: '/audio/p14_musica-armonia.00242bf3.m4a'
					},
					melodia: {
						webm: '/audio/p14_musica-melodia.8e323751.webm',
						m4a: '/audio/p14_musica-melodia.7ad9ba66.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p14_musica.eeeb2181.webm', m4a: '/audio/p14_musica.beee6fe9.m4a' },
				subtitulo: 'música: un vibráfono que ensaya las mismas cuatro notas',
				entradas: {
					base: 'música: un vibráfono que no para',
					armonia: 'entran otros dos vibráfonos',
					melodia: 'entra el vibráfono de la melodía',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p14_sueltos.19637fd4.webm', m4a: '/audio/p14_sueltos.67bbe5d8.m4a' },
				subtitulo: 'goteras en un cubo y una tiza en el suelo',
				sonidos: [
					{
						id: 'gotera',
						veces: 2,
						trozos: [
							{ inicio: 0, duracion: 1.30456 },
							{ inicio: 1.41, duracion: 2.81931 },
							{ inicio: 4.33, duracion: 3.82469 },
							{ inicio: 8.26, duracion: 1.05281 }
						]
					},
					{
						id: 'tiza',
						trozos: [
							{ inicio: 9.42, duracion: 2.31306 },
							{ inicio: 11.84, duracion: 3.43052 },
							{ inicio: 15.38, duracion: 1.61558 }
						]
					}
				]
			}
		},
		p15: {
			ambiente: {
				archivos: {
					webm: '/audio/p15_ambiente.6dc9e634.webm',
					m4a: '/audio/p15_ambiente.eed2b9a1.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'cintas transportadoras'
			},
			musica: {
				ritmo: { ppm: 90, pulsos: 6, compases: 16 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/p15_musica-base.a3b7f03a.webm',
						m4a: '/audio/p15_musica-base.391c4cb9.m4a'
					},
					armonia: {
						webm: '/audio/p15_musica-armonia.719aaf9b.webm',
						m4a: '/audio/p15_musica-armonia.5e201a39.m4a'
					},
					melodia: {
						webm: '/audio/p15_musica-melodia.65163ac0.webm',
						m4a: '/audio/p15_musica-melodia.8f0ac18b.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: { webm: '/audio/p15_musica.c0264f09.webm', m4a: '/audio/p15_musica.9dfa3939.m4a' },
				subtitulo: 'música: una marimba que no para y latas afinadas',
				entradas: {
					base: 'música: una marimba que no para',
					armonia: 'entran las latas',
					melodia: 'entra la marimba de la melodía',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: { webm: '/audio/p15_sueltos.f750c1cd.webm', m4a: '/audio/p15_sueltos.62474344.m4a' },
				subtitulo: 'un escape de vapor y latas que chocan',
				sonidos: [
					{
						id: 'vapor',
						trozos: [
							{ inicio: 0, duracion: 2.76556 },
							{ inicio: 2.87, duracion: 2.22017 },
							{ inicio: 5.2, duracion: 3.1486 }
						]
					},
					{
						id: 'latas',
						trozos: [
							{ inicio: 8.45, duracion: 1.23127 },
							{ inicio: 9.79, duracion: 0.84396 },
							{ inicio: 10.74, duracion: 1.87306 }
						]
					}
				]
			}
		},
		banco: {
			ambiente: {
				archivos: {
					webm: '/audio/banco_ambiente.40a0d40b.webm',
					m4a: '/audio/banco_ambiente.adf9ece8.m4a'
				},
				inicio: 0.1,
				duracion: 36,
				subtitulo: 'silencio y ventilación'
			},
			musica: {
				ritmo: { ppm: 120, pulsos: 4, compases: 32 },
				inicio: 0.1,
				capas: {
					base: {
						webm: '/audio/banco_musica-base.f676c97d.webm',
						m4a: '/audio/banco_musica-base.5a7a5c8b.m4a'
					},
					armonia: {
						webm: '/audio/banco_musica-armonia.d2daf163.webm',
						m4a: '/audio/banco_musica-armonia.d9edf578.m4a'
					},
					melodia: {
						webm: '/audio/banco_musica-melodia.32fad470.webm',
						m4a: '/audio/banco_musica-melodia.3d995f93.m4a'
					},
					remate: {
						webm: '/audio/comun_musica-remate.a6b90b84.webm',
						m4a: '/audio/comun_musica-remate.403ec32b.m4a'
					}
				},
				pista: {
					webm: '/audio/banco_musica.9e6abcc2.webm',
					m4a: '/audio/banco_musica.5d18318a.m4a'
				},
				subtitulo: 'música: big band, con saxos, trompetas y trombones',
				entradas: {
					base: 'música: piano, guitarra, contrabajo y escobillas',
					armonia: 'entran los trombones',
					melodia: 'entran los saxos y las trompetas',
					remate: 'música: toda la orquesta'
				}
			},
			sueltos: {
				archivos: {
					webm: '/audio/banco_sueltos.6939cba9.webm',
					m4a: '/audio/banco_sueltos.8ac82bfe.m4a'
				},
				subtitulo: 'el latido de un gran mecanismo',
				sonidos: [
					{
						id: 'latido',
						afinado: true,
						trozos: [
							{ inicio: 0, duracion: 2.38444 },
							{ inicio: 2.49, duracion: 6.38383 },
							{ inicio: 8.98, duracion: 2.38452 }
						]
					}
				]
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
	},
	dial: {
		archivos: {
			webm: '/audio/comun_efectos-dial.1be26fc7.webm',
			m4a: '/audio/comun_efectos-dial.e49dfc74.m4a'
		},
		sonidos: {
			sonido_cuerda_de_reloj: [
				{ inicio: 0, duracion: 0.04 },
				{ inicio: 0.14, duracion: 0.04 },
				{ inicio: 0.28, duracion: 0.04 },
				{ inicio: 0.42, duracion: 0.04 },
				{ inicio: 0.56, duracion: 0.04 },
				{ inicio: 0.7, duracion: 0.04 }
			],
			sonido_candado: [
				{ inicio: 0.84, duracion: 0.04 },
				{ inicio: 0.98, duracion: 0.04 },
				{ inicio: 1.12, duracion: 0.04 },
				{ inicio: 1.26, duracion: 0.04 },
				{ inicio: 1.4, duracion: 0.04 },
				{ inicio: 1.54, duracion: 0.04 }
			],
			sonido_abaco: [
				{ inicio: 1.68, duracion: 0.04 },
				{ inicio: 1.82, duracion: 0.04 },
				{ inicio: 1.96, duracion: 0.04 },
				{ inicio: 2.1, duracion: 0.04 },
				{ inicio: 2.24, duracion: 0.04 },
				{ inicio: 2.38, duracion: 0.04 }
			],
			sonido_telegrafo: [
				{ inicio: 2.52, duracion: 0.04 },
				{ inicio: 2.66, duracion: 0.04 },
				{ inicio: 2.8, duracion: 0.04 },
				{ inicio: 2.94, duracion: 0.04 },
				{ inicio: 3.08, duracion: 0.04 },
				{ inicio: 3.22, duracion: 0.04 }
			]
		}
	}
};

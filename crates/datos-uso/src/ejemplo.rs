//! Un lote de ejemplo de 100 hechos, como el de una sesión de 45 minutos (≈ 30 ruedas, 30
//! explicaciones, cajas, alarmas y algún otro: «Volumen estimado» de 6.11.6). Lo usan las pruebas,
//! las mediciones de S12 y las pruebas del Worker.
//!
//! Es determinista: la misma semilla da el mismo lote, byte a byte. Sin dependencias: un
//! generador *xorshift* basta (no es para nada que deba ser impredecible).

use crate::hechos::*;
use crate::ids::*;
use crate::lote::{CONSENTIMIENTO, ESQUEMA, Lote, MAX_HECHOS};
use crate::valores::*;

struct Azar(u64);

impl Azar {
    fn nuevo(semilla: u64) -> Self {
        Azar(semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn siguiente(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn hasta(&mut self, n: u32) -> u32 {
        (self.siguiente() % n as u64) as u32
    }
    fn si(&mut self, por_cien: u32) -> bool {
        self.hasta(100) < por_cien
    }
    fn de<T: Copy>(&mut self, lista: &[T]) -> T {
        lista[self.hasta(lista.len() as u32) as usize]
    }
}

/// El número de sesión que corresponde a una semilla.
pub fn sesion_de_ejemplo(semilla: u64) -> NumeroSesion {
    let mut azar = Azar::nuevo(semilla ^ 0x5E5);
    let hex = format!("{:016x}{:016x}", azar.siguiente(), azar.siguiente());
    NumeroSesion::nuevo(&hex).expect("32 cifras hexadecimales")
}

/// Un lote de `cuantos` hechos (1 a 100) de la sesión de esa semilla, empezando en `n = primer_n`.
/// Si `primer_n` es 1, el primer hecho es H01 `inicio` y el segundo H17 `arranque`.
pub fn lote_de_ejemplo(semilla: u64, numero_lote: u16, primer_n: u32, cuantos: usize) -> Lote {
    assert!((1..=MAX_HECHOS).contains(&cuantos));
    let mut azar = Azar::nuevo(semilla.wrapping_add(numero_lote as u64));
    let mut hechos = Vec::with_capacity(cuantos);
    let mut n = primer_n;
    let mut t = (primer_n.saturating_sub(1)) * 20;
    let mut poner = |hechos: &mut Vec<HechoEnSesion>, hecho: Hecho, azar: &mut Azar| {
        t += 10 * azar.hasta(4);
        hechos.push(HechoEnSesion {
            n,
            t: SegundosSesion::redondear(t),
            hecho,
        });
        n += 1;
    };

    if primer_n == 1 {
        poner(&mut hechos, Hecho::Inicio(inicio(&mut azar)), &mut azar);
        if cuantos > 1 {
            let ms = 1000 + azar.hasta(4000);
            poner(
                &mut hechos,
                Hecho::Arranque(Arranque {
                    primera_pantalla_ms: Redondeado::redondear(ms),
                }),
                &mut azar,
            );
        }
    }

    let mut numero_caja = 0;
    while hechos.len() < cuantos {
        numero_caja += 1;
        let caja = caja_de(&mut azar, numero_caja);
        poner(
            &mut hechos,
            Hecho::CajaEmpieza(CajaEmpieza {
                caja: Some(caja.clone()),
                aspecto: Some(azar.de(Aspecto::TODOS)),
                contexto: azar.de(&[
                    Contexto::Golpe,
                    Contexto::Golpe,
                    Contexto::Repaso,
                    Contexto::PracticarSinAlarma,
                ]),
                repetida: azar.si(15),
            }),
            &mut azar,
        );
        let total = 5 + azar.hasta(4) as u16;
        let (mut alineadas, mut con_pista, mut alarmas) = (0u16, 0u16, 0u16);
        for posicion in 1..=total {
            if hechos.len() + 3 > cuantos {
                break;
            }
            let n_rueda = primer_n + hechos.len() as u32;
            let rueda = rueda(&mut azar, &caja, posicion, total);
            if rueda.resultado == ResultadoRueda::Acierto {
                alineadas += 1;
            }
            if rueda.pista.valor() > 0 {
                con_pista += 1;
            }
            let fallo = rueda.resultado == ResultadoRueda::Fallo;
            poner(&mut hechos, Hecho::Rueda(rueda), &mut azar);
            poner(
                &mut hechos,
                Hecho::Explicacion(explicacion(&mut azar, n_rueda)),
                &mut azar,
            );
            if fallo && alarmas < 3 && azar.si(40) && hechos.len() + 2 <= cuantos {
                alarmas += 1;
                poner(
                    &mut hechos,
                    Hecho::Alarma(Alarma {
                        caja: Some(caja.clone()),
                        piloto: Acotado::nuevo(alarmas).unwrap(),
                        general: alarmas == 3,
                        silenciador: azar.si(10),
                    }),
                    &mut azar,
                );
            }
            if azar.si(2) && hechos.len() + 2 <= cuantos {
                poner(
                    &mut hechos,
                    Hecho::Error(ErrorSistema {
                        error: IdErrorSistema::nuevo(&format!("P28-{}", 1 + azar.hasta(15)))
                            .unwrap(),
                        pantalla: IdPantalla::nuevo("P14").unwrap(),
                    }),
                    &mut azar,
                );
            }
        }
        if hechos.len() < cuantos {
            poner(
                &mut hechos,
                Hecho::CajaTermina(CajaTermina {
                    caja: Some(caja),
                    abierta: alineadas == total,
                    alineadas: Acotado::nuevo(alineadas).unwrap(),
                    total: Acotado::nuevo(total).unwrap(),
                    alarmas: Acotado::nuevo(alarmas).unwrap(),
                    ruedas_con_pista: Acotado::nuevo(con_pista).unwrap(),
                    botin: azar.de(TramoBotin::TODOS),
                    marcha_baja: azar.si(10),
                    tiempo_s: Redondeado::redondear(120 + azar.hasta(900)),
                }),
                &mut azar,
            );
        }
    }

    Lote {
        esquema: ESQUEMA,
        consentimiento: CONSENTIMIENTO,
        sesion: sesion_de_ejemplo(semilla),
        lote: numero_lote,
        plataforma: if semilla.is_multiple_of(3) {
            Plataforma::Escritorio
        } else {
            Plataforma::Web
        },
        juego: VersionJuego::nuevo("0.1.0").unwrap(),
        contenido: VersionContenido::nuevo("3f9a1c2b").unwrap(),
        hechos,
    }
}

/// El lote de las mediciones: 100 hechos, primer lote de la sesión de la semilla 12.
pub fn lote_de_100() -> Lote {
    lote_de_ejemplo(12, 1, 1, MAX_HECHOS)
}

/// Una sesión corta con un hecho de cada clase, de H01 a H17 y en ese orden.
pub fn uno_de_cada() -> Vec<HechoEnSesion> {
    let mut azar = Azar::nuevo(17);
    let caja = IdCaja::nuevo("05-el-puerto/aduana").unwrap();
    let corto = |v: u16| Acotado::nuevo(v).unwrap();
    let hechos = [
        Hecho::Inicio(inicio(&mut azar)),
        Hecho::PlanDelJefe(PlanVisto {
            parada: Parada::P5,
            pantallas_vistas: corto(6),
            pantallas_total: corto(6),
            micro_acertadas: corto(1),
            micro_total: corto(2),
            sin_chuleta_acertadas: Acotado::nuevo(2).unwrap(),
            saltado: false,
            tiempo_s: Redondeado::redondear(240),
        }),
        Hecho::CajaEmpieza(CajaEmpieza {
            caja: None,
            aspecto: None,
            contexto: Contexto::Repaso,
            repetida: false,
        }),
        Hecho::Rueda(rueda(&mut azar, &caja, 1, 5)),
        Hecho::Explicacion(explicacion(&mut azar, 4)),
        Hecho::Lamina(LaminaVista {
            guion: IdGuion::nuevo("G05-mover-string").unwrap(),
            origen: OrigenLamina::Cuaderno,
            pasos_vistos: corto(3),
            pasos_total: corto(6),
            hasta_el_final: false,
            tiempo_s: Redondeado::redondear(40),
        }),
        Hecho::Alarma(Alarma {
            caja: Some(caja.clone()),
            piloto: Acotado::nuevo(1).unwrap(),
            general: false,
            silenciador: false,
        }),
        Hecho::Ayuda(Ayuda {
            clase: ClaseAyuda::RefuerzoReme,
            aceptada: true,
        }),
        Hecho::CajaTermina(CajaTermina {
            caja: Some(caja),
            abierta: true,
            alineadas: corto(5),
            total: Acotado::nuevo(5).unwrap(),
            alarmas: Acotado::nuevo(1).unwrap(),
            ruedas_con_pista: corto(1),
            botin: TramoBotin::Hasta99,
            marcha_baja: false,
            tiempo_s: Redondeado::redondear(600),
        }),
        Hecho::DistritoTermina(DistritoTermina {
            parada: Parada::P5,
            pestillo_dorado: false,
            blindada: true,
            antiguedad: Antiguedad::OchoTreinta,
        }),
        Hecho::Compra(Compra {
            cosmetico: IdCosmetico::nuevo("esmalte_granate").unwrap(),
            precio: Acotado::nuevo(400).unwrap(),
            minutos_partida: MinutosPartida::Hasta90,
            monedas_tras: TramoMonedas::Hasta999,
        }),
        Hecho::Insignia(InsigniaConseguida {
            logro: IdLogro::nuevo("primer_clac").unwrap(),
            antiguedad: Antiguedad::Hoy,
        }),
        Hecho::AjusteDeJuego(AjusteDeJuego::Dificultad(Dificultad::Aprendiz)),
        Hecho::Repaso(Repaso {
            fase: FaseRepaso::Termina,
            llaves: corto(8),
            ruedas: corto(8),
            aciertos: corto(6),
            tiempo_s: Redondeado::redondear(500),
        }),
        Hecho::Taller(Taller {
            reto: IdRetoTaller::nuevo("J03").unwrap(),
            compilaciones: Acotado::nuevo(4).unwrap(),
            errores: vec![CodigoError::nuevo("E0382").unwrap()]
                .try_into()
                .unwrap(),
            pruebas_pasan: Acotado::nuevo(3).unwrap(),
            pruebas_total: Acotado::nuevo(3).unwrap(),
            resultado: ResultadoTaller::Resuelto,
            tiempo_s: Redondeado::redondear(900),
        }),
        Hecho::Error(ErrorSistema {
            error: IdErrorSistema::nuevo("P28-5").unwrap(),
            pantalla: IdPantalla::nuevo("P14").unwrap(),
        }),
        Hecho::Arranque(Arranque {
            primera_pantalla_ms: Redondeado::redondear(1250),
        }),
    ];
    (1..)
        .zip(hechos)
        .map(|(n, hecho)| HechoEnSesion {
            n,
            t: SegundosSesion::redondear(n * 30),
            hecho,
        })
        .collect()
}

fn inicio(azar: &mut Azar) -> Inicio {
    Inicio {
        pantalla: azar.de(Pantalla::TODOS),
        dificultad: azar.de(Dificultad::TODOS),
        ajuste_automatico: azar.si(70),
        ofrecer_pista: azar.de(OfrecerPista::TODOS),
        preguntar_seguridad: azar.si(50),
        porques: azar.de(Porques::TODOS),
        prologo_terminado: true,
        distritos_terminados: azar.de(TramoDistritos::TODOS),
        antiguedad: azar.de(Antiguedad::TODOS),
        ausencia: azar.de(Ausencia::TODOS),
        noches: azar.de(Noches::TODOS),
    }
}

fn caja_de(azar: &mut Azar, numero: u32) -> IdCaja {
    let distrito = 1 + azar.hasta(9);
    let id = match azar.hasta(3) {
        0 => format!("J{distrito:02}"),
        1 => format!("J{distrito:02}m"),
        _ => format!("{distrito:02}-el-puerto/caja-{numero}"),
    };
    IdCaja::nuevo(&id).unwrap()
}

fn rueda(azar: &mut Azar, caja: &IdCaja, posicion: u16, total: u16) -> Rueda {
    let capitulo = 1 + azar.hasta(15);
    let reto = IdReto::nuevo(&format!("R{capitulo:02}.{}", 1 + azar.hasta(40))).unwrap();
    let tipo_reto = azar.de(TipoReto::TODOS);
    let resultado = azar.de(&[
        ResultadoRueda::Acierto,
        ResultadoRueda::Acierto,
        ResultadoRueda::Fallo,
        ResultadoRueda::Casi,
        ResultadoRueda::NoLoSe,
    ]);
    let con_eleccion = matches!(
        tipo_reto,
        TipoReto::T01 | TipoReto::T03 | TipoReto::T07 | TipoReto::T09 | TipoReto::T12
    );
    let repaso = azar.si(20);
    Rueda {
        reto,
        revision: Acotado::nuevo(1 + azar.hasta(3) as u16).unwrap(),
        tipo_reto,
        nivel: azar.de(Nivel::TODOS),
        caja: Some(caja.clone()),
        posicion: Acotado::nuevo(posicion).unwrap(),
        total: Acotado::nuevo(total).unwrap(),
        intercalada: azar.si(30),
        vez: Acotado::nuevo(1 + azar.hasta(3) as u16).unwrap(),
        vuelve: azar.si(15),
        visto_hace: azar.de(VistoHace::TODOS),
        resultado,
        eleccion: con_eleccion.then(|| {
            Eleccion::nueva(
                (0..1 + azar.hasta(4))
                    .map(|_| azar.hasta(12) as u8)
                    .collect(),
            )
            .unwrap()
        }),
        malentendido: (resultado == ResultadoRueda::Fallo && azar.si(50)).then(|| {
            IdMalentendido::nuevo(azar.de(&["mover-borra-datos", "prestar-copia", "mut-es-global"]))
                .unwrap()
        }),
        porque: azar.si(60).then(|| azar.de(ResultadoPorque::TODOS)),
        seguridad: azar.si(50).then(|| azar.de(Seguridad::TODOS)),
        pista: Acotado::nuevo(azar.hasta(4) as u16).unwrap(),
        estetoscopio_gratis: azar.si(10),
        silenciador: azar.si(10),
        lamina_antes: azar.si(20),
        modo_respuesta: matches!(tipo_reto, TipoReto::T04 | TipoReto::T06)
            .then(|| azar.de(ModoRespuesta::TODOS)),
        tiempo_s: Redondeado::redondear(5 + azar.hasta(240)),
        tanteo: azar.si(5),
        leitner: repaso.then(|| Acotado::nuevo(azar.hasta(6) as u16).unwrap()),
        intervalo: repaso.then(|| azar.de(Intervalo::TODOS)),
    }
}

fn explicacion(azar: &mut Azar, rueda: u32) -> Explicacion {
    let pasos_total = azar.hasta(8) as u16;
    let segundos = azar.hasta(90);
    Explicacion {
        rueda,
        ficha: azar.si(80).then(|| azar.de(Ficha::TODOS)),
        ficha_s: if segundos < 3 {
            Redondeado::redondear(0)
        } else {
            Redondeado::redondear(segundos.max(5))
        },
        guion: (pasos_total > 0)
            .then(|| IdGuion::nuevo(&format!("G{:02}-guion", 1 + azar.hasta(15))).unwrap()),
        pasos_vistos: Acotado::nuevo(azar.hasta(pasos_total as u32 + 1) as u16).unwrap(),
        pasos_total: Acotado::nuevo(pasos_total).unwrap(),
        mensaje_original: azar.si(20),
        inspectora: azar.si(10),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_lote_de_100_es_valido_y_determinista() {
        let lote = lote_de_100();
        assert_eq!(lote.hechos.len(), 100);
        lote.validar().unwrap();
        assert_eq!(
            serde_json::to_string(&lote).unwrap(),
            serde_json::to_string(&lote_de_100()).unwrap()
        );
        let ruedas = lote
            .hechos
            .iter()
            .filter(|h| matches!(h.hecho, Hecho::Rueda(_)))
            .count();
        assert!((30..=48).contains(&ruedas), "{ruedas} ruedas");
    }

    /// Los 17 del catálogo, en su orden, y cada uno se lee igual de su fila de la base.
    #[test]
    fn un_hecho_de_cada_clase() {
        let hechos = uno_de_cada();
        let nombres: Vec<&str> = hechos.iter().map(|h| h.hecho.nombre()).collect();
        assert_eq!(nombres, Hecho::NOMBRES);
        for (i, h) in hechos.iter().enumerate() {
            assert_eq!(h.hecho.codigo(), format!("H{:02}", i + 1));
            let de_vuelta = Hecho::de_fila(h.hecho.nombre(), &h.hecho.datos_json());
            assert_eq!(de_vuelta.unwrap(), h.hecho);
        }
        let mut lote = lote_de_100();
        lote.hechos = hechos;
        let json = serde_json::to_vec(&lote).unwrap();
        assert_eq!(Lote::desde_json(&json).unwrap(), lote);
        assert!(Hecho::de_fila("rueda", "{}").is_err() && Hecho::de_fila("otro", "{}").is_err());
    }

    #[test]
    fn lotes_seguidos_de_una_sesion() {
        let primero = lote_de_ejemplo(7, 1, 1, 40);
        let segundo = lote_de_ejemplo(7, 2, 41, 40);
        assert_eq!(primero.sesion, segundo.sesion);
        assert_eq!(segundo.hechos[0].n, 41);
        segundo.validar().unwrap();
        assert!(segundo.inicio().is_none() && primero.inicio().is_some());
    }
}

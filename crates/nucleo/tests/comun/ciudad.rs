//! Una ciudad de mentira para probar las reglas: las paradas 1, 2 y 6 y el Banco Central, con dos
//! llaves cada una. Todos sus retos son de elegir entre cuatro opciones y la buena es siempre la
//! misma, así que lo único que cambia de una prueba a otra es la regla que se mira.

use super::*;

pub const UNO: Parada = Parada::Numero(1);
pub const DOS: Parada = Parada::Numero(2);
pub const SEIS: Parada = Parada::Numero(6);
const DIA: u32 = 24 * 60;

pub struct Ciudad {
    pub catalogo: Catalogo,
    pub partida: Partida,
    /// El reloj, en minutos. Empieza a las 10 de la mañana del día 100.
    pub ahora: u32,
}

/// Lo que se ve de una cerradura con ruedas.
pub struct Cerradura {
    pub ruedas: Vec<VistaRueda>,
    pub llaves: Vec<ConceptoId>,
    pub reto: Option<Box<VistaReto>>,
    pub pilotos: Option<u8>,
    pub bolsa: u32,
    pub turno: Turno,
    pub marcha: Marcha,
    pub silenciador: Option<Silenciador>,
    pub tuerto: Option<VistaTuerto>,
    pub refuerzo: Option<ConceptoId>,
    pub sin_alarma: bool,
    pub viene_de: Option<Parada>,
    pub tiempo_ms: Option<u32>,
    pub resumen: Option<Box<VistaResumen>>,
}

pub fn llave(id: &str) -> ConceptoId {
    ConceptoId(id.into())
}

fn pista(texto: &str) -> Pista {
    Pista {
        texto: texto.into(),
        lineas: Vec::new(),
        paso_guion: None,
        ejemplo: None,
    }
}

/// Un reto de la llave `concepto`. Los impares son de opción múltiple y los pares, de predecir la
/// salida: para pulir una llave hacen falta dos tipos.
fn reto_de(id: String, numero: usize, concepto: &str, nivel: Nivel) -> Reto {
    let idea = || format!("idea-{concepto}");
    let cuerpo = if numero % 2 == 1 {
        Cuerpo::OpcionMultiple {
            varias: false,
            orden_fijo: false,
            opciones: vec![
                buena("Bien".into()),
                mala("Mal".into(), &idea()),
                mala("Regular".into(), &idea()),
                mala("Fatal".into(), &idea()),
            ],
        }
    } else {
        Cuerpo::PredecirSalida {
            modo: ModoRespuesta::Elegir,
            salidas: vec![
                mala(salida("2 1\n", false), &idea()),
                mala(salida("1\n", false), &idea()),
                mala(salida("2\n", false), &idea()),
            ],
            mostrar_espacios: false,
            mensajes: Vec::new(),
        }
    };
    Reto {
        id: RetoId(id),
        nivel,
        conceptos: vec![llave(concepto)],
        pistas: ["Escucha", "Mira dentro", "Copia"].map(pista).to_vec(),
        ..reto(cuerpo, compila("1 2\n"))
    }
}

/// La caja `id` con sus ranuras: la llave y el nivel de cada una. Cada ranura lleva 4 variantes.
fn caja(
    retos: &mut Vec<Reto>,
    id: &str,
    parada: Parada,
    clase: ClaseCaja,
    llaves: &[&str],
) -> Caja {
    let del_distrito = matches!(clase, ClaseCaja::Sala | ClaseCaja::Distrito);
    let ranuras = llaves
        .iter()
        .enumerate()
        .map(|(n, llave)| {
            let nivel = match (del_distrito, n) {
                (true, _) => Nivel::J,
                (_, 0) => Nivel::N1,
                (_, 1 | 2) => Nivel::N2,
                _ => Nivel::N3,
            };
            let variantes = if del_distrito { 1 } else { 4 };
            let variantes = (0..variantes).map(|_| {
                let numero = retos.len() + 1;
                let reto = reto_de(format!("{id}.{numero}"), numero, llave, nivel);
                retos.push(reto);
                retos.last().unwrap().id.clone()
            });
            Ranura {
                concepto: super::ciudad::llave(llave),
                nivel,
                variantes: variantes.collect(),
            }
        })
        .collect();
    Caja {
        id: CajaId(id.into()),
        parada,
        sala: None,
        nombre: format!("La caja {id}"),
        clase,
        ranuras,
        intercaladas: 0,
        montaje: None,
        reto: None,
    }
}

/// El índice y sus archivos, uno por distrito. `cambiar` retoca los retos antes de cerrarlos.
pub fn ciudad_por_partes(cambiar: impl Fn(&mut Reto)) -> (Indice, Vec<ArchivoDistrito<()>>) {
    use ClaseCaja::*;
    let sitios = [
        ("01-descampado", UNO, vec![], ["C01.1", "C01.2"]),
        ("02-metro", DOS, vec![UNO], ["C02.1", "C02.2"]),
        ("06-archivo", SEIS, vec![DOS], ["C06.1", "C06.2"]),
        ("banco", Parada::Banco, vec![SEIS], ["C16.1", "C16.2"]),
    ];
    let mut indice = Indice {
        version: VERSION_CONTENIDO,
        distritos: Vec::new(),
        cajas: Vec::new(),
        conceptos: Vec::new(),
        libro: Vec::new(),
        rarezas: Vec::new(),
        coleccion: None,
        renombres: Renombres::default(),
    };
    let mut archivos = Vec::new();
    for (id, parada, tras, [a, b]) in sitios {
        let mut retos = Vec::new();
        let prefijo = &id[..id.find('-').unwrap_or(id.len())];
        let nombre = |cual: &str| format!("{prefijo}/{cual}");
        let mut cajas = vec![
            caja(&mut retos, &nombre("hucha"), parada, Hucha, &[a, b, a, b]),
            caja(
                &mut retos,
                &nombre("fuerte"),
                parada,
                CajaFuerte,
                &[b, a, b, a],
            ),
            caja(&mut retos, &nombre("otra"), parada, CajaFuerte, &[a, b, a]),
        ];
        if parada == Parada::Banco {
            cajas.push(caja(&mut retos, "banco/camara", parada, Sala, &[a, b]));
        }
        cajas.push(caja(&mut retos, &nombre("J"), parada, Distrito, &[a, b, a]));
        for caja in &mut cajas {
            caja.intercaladas = if parada == SEIS { 2 } else { 0 };
        }
        // La caja del distrito también se puede escribir entera en el taller.
        let escribir = Reto {
            id: RetoId(format!("{prefijo}/escribir")),
            conceptos: vec![llave(a), llave(b)],
            ..reto(
                Cuerpo::Encargo {
                    etapa: "01".into(),
                    texto: None,
                },
                compila("1 2\n"),
            )
        };
        cajas.last_mut().unwrap().reto = Some(escribir.id.clone());
        retos.push(escribir);
        retos.iter_mut().for_each(&cambiar);

        let mut distrito = distrito(id, parada, &tras);
        distrito.pestillo = (parada != Parada::Banco).then(|| "Lección".into());
        indice.distritos.push(distrito);
        indice.conceptos.extend([a, b].map(|id| Concepto {
            id: llave(id),
            nombre: format!("El concepto {id}"),
            llave: format!("La llave {id}"),
            parada,
            libro: "1.1".into(),
            prerrequisitos: Vec::new(),
            guion: None,
        }));
        let malentendidos = [a, b].map(|id| Malentendido {
            id: format!("idea-{id}"),
            concepto: llave(id),
            cuaderno: format!("La idea equivocada de {id}"),
            contraste: vec![cajas[1].ranuras[usize::from(id == a)].variantes[0].clone()],
        });
        archivos.push(ArchivoDistrito {
            malentendidos: malentendidos.to_vec(),
            ..archivo(id, None, retos)
        });
        indice.cajas.extend(cajas);
    }
    (indice, archivos)
}

impl Ciudad {
    pub fn nueva(semilla: u64) -> Ciudad {
        Ciudad::con_retos(semilla, |_| {})
    }

    /// La ciudad con los retos retocados.
    pub fn con_retos(semilla: u64, cambiar: impl Fn(&mut Reto)) -> Ciudad {
        Ciudad::por_partes(semilla, ciudad_por_partes(cambiar))
    }

    pub fn por_partes(
        semilla: u64,
        (indice, archivos): (Indice, Vec<ArchivoDistrito<()>>),
    ) -> Ciudad {
        let mut catalogo = Catalogo::nuevo(indice).unwrap();
        for archivo in archivos {
            catalogo.cargar(archivo).unwrap();
        }
        Ciudad {
            catalogo,
            partida: Partida::nueva(semilla),
            ahora: 100 * DIA + 10 * 60,
        }
    }

    pub fn hacer(&mut self, accion: Accion) -> Vec<Evento> {
        let resultado = self.partida.despachar(&self.catalogo, accion, self.ahora);
        resultado.unwrap().eventos
    }

    pub fn error(&mut self, accion: Accion) -> ErrorNucleo {
        let antes = self.partida.clone();
        let resultado = self.partida.despachar(&self.catalogo, accion, self.ahora);
        assert_eq!(self.partida, antes, "un error no cambia nada");
        resultado.expect_err("esto no se podía hacer")
    }

    pub fn vista(&self) -> VistaPartida {
        self.partida.vista(&self.catalogo)
    }

    pub fn parada(&self, parada: Parada) -> VistaParada {
        let paradas = self.vista().paradas;
        paradas.into_iter().find(|p| p.parada == parada).unwrap()
    }

    pub fn cerradura(&self) -> Cerradura {
        match self
            .vista()
            .en_juego
            .expect("no hay nada delante")
            .cerradura
        {
            VistaCerradura::Ruedas {
                ruedas,
                llaves,
                reto,
                pilotos,
                bolsa,
                turno,
                marcha,
                silenciador,
                tuerto,
                refuerzo,
                sin_alarma,
                viene_de,
                tiempo_ms,
                resumen,
                ..
            } => Cerradura {
                ruedas,
                llaves,
                reto,
                pilotos,
                bolsa,
                turno,
                marcha,
                silenciador,
                tuerto,
                refuerzo,
                sin_alarma,
                viene_de,
                tiempo_ms,
                resumen,
            },
            VistaCerradura::Taquilla { .. } => panic!("es la taquilla"),
        }
    }

    pub fn reto(&self) -> &Reto {
        let id = self.cerradura().reto.expect("hay un reto").id;
        self.catalogo.reto(&id).unwrap()
    }

    /// Cambia los ajustes de juego.
    pub fn ajustar(&mut self, cambiar: impl Fn(&mut AjustesDeJuego)) {
        let mut ajustes = self.vista().ajustes;
        cambiar(&mut ajustes);
        self.hacer(Accion::CambiarAjustesDeJuego { ajustes });
    }

    pub fn dificultad(&mut self, dificultad: Dificultad) {
        self.ajustar(|a| a.dificultad = dificultad);
    }

    /// Cambia a mano la partida guardada y la vuelve a cargar.
    pub fn retocar(&mut self, cambiar: impl Fn(&mut serde_json::Value)) {
        let mut json = guardada(&self.partida);
        cambiar(&mut json);
        self.partida = Partida::cargar(&json.to_string(), &self.catalogo)
            .unwrap()
            .partida;
    }

    /// Da por terminadas estas paradas, con sus cajas abiertas.
    pub fn terminar(&mut self, paradas: &[u8]) {
        let cajas: Vec<(Parada, CajaId)> = self
            .catalogo
            .cajas()
            .iter()
            .map(|c| (c.parada, c.id.clone()))
            .collect();
        self.retocar(|json| {
            for numero in paradas {
                let suyas = cajas.iter().filter(|(p, _)| *p == Parada::Numero(*numero));
                let suyas: Vec<&str> = suyas.map(|(_, id)| id.0.as_str()).collect();
                json["historia"]["paradas"][numero.to_string()] = serde_json::json!({
                    "cajas_abiertas": suyas, "escritas": [], "terminada": true,
                    "convalidada": false, "examen": false, "dorado": false, "dia_prueba": null,
                    "alarmas": 1, "ultimas": [], "primeras": [0, 0],
                });
            }
        });
    }

    /// Pone una llave en una caja de Leitner, con su próximo repaso dentro de unos días (o hace unos,
    /// con números negativos).
    pub fn poner_llave(&mut self, id: &str, caja: u8, dentro_de: i32, pulida: bool) {
        let hoy = i64::from(self.ahora - 4 * 60) / i64::from(DIA);
        let proximo = hoy + i64::from(dentro_de);
        self.retocar(|json| {
            json["conceptos"][id] = serde_json::json!({
                "caja": caja, "proximo_repaso": proximo, "aciertos": 3, "fallos_seguidos": 0,
                "tipos_limpios": if pulida { vec!["opcion_multiple", "compila"] } else { vec![] },
                "dias_limpios": if pulida { 2 } else { 0 },
                "pulida_el": if pulida { Some(hoy - 20) } else { None },
            });
        });
    }

    pub fn empezar(&mut self, caja: &str) {
        let caja = self.catalogo.caja(&CajaId(caja.into())).unwrap();
        let empezar = Accion::EmpezarCaja {
            parada: caja.parada,
            caja: caja.id.clone(),
        };
        self.hacer(empezar);
    }

    pub fn ronda(&mut self, asunto: Asunto) -> Vec<Evento> {
        self.hacer(Accion::EmpezarRonda { asunto })
    }

    pub fn responder(&self, bien: bool, seguridad: Option<Seguridad>, tiempo_ms: u32) -> Accion {
        let Accion::Responder {
            reto, respuesta, ..
        } = contestar(&self.catalogo, &self.partida, bien)
        else {
            unreachable!()
        };
        Accion::Responder {
            reto,
            respuesta,
            seguridad,
            tiempo_ms,
            compilada: None,
        }
    }

    pub fn contestar(&mut self, bien: bool) -> Vec<Evento> {
        let accion = self.responder(bien, None, 60_000);
        self.hacer(accion)
    }

    /// Contesta bien hasta que se abra lo que hay delante. Devuelve los eventos de la última.
    pub fn acertar_todo(&mut self) -> Vec<Evento> {
        loop {
            let eventos = self.contestar(true);
            if self.vista().en_juego.unwrap().abierta {
                return eventos;
            }
        }
    }

    pub fn abrir(&mut self, caja: &str) -> Vec<Evento> {
        self.empezar(caja);
        self.acertar_todo()
    }

    pub fn pasar_dias(&mut self, dias: u32) {
        self.ahora += dias * DIA;
    }

    /// Lo guardado de una llave.
    pub fn guardado_de(&self, id: &str) -> serde_json::Value {
        guardada(&self.partida)["conceptos"][id].clone()
    }
}

/// ¿Está este evento?
#[macro_export]
macro_rules! hay {
    ($eventos:expr, $patron:pat $(if $guarda:expr)?) => {
        $eventos.iter().any(|e| matches!(e, $patron $(if $guarda)?))
    };
}

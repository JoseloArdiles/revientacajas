//! Lo que no es memoria: firmas, formularios y los tableros (las rampas de un `match`, la cinta de
//! un iterador, el organigrama de los módulos, las insignias, los ensayos y la máquina).
//!
//! También aquí manda el compilador: E0004 (un `match` al que le falta una puerta), E0046 y E0277
//! (insignias), E0106 (un pase devuelto sin decir de quién sale) y E0603 y E0616 (lo privado) los
//! calcula el motor con las mismas reglas que `rustc`.

use super::{Hecho, Mesa};
use crate::escena::{
    Aguja, ClaseTablero, ClaseTarjeta, Despacho, EstadoTarjeta, Id, Tablero, Taller, Tarjeta,
};
use crate::guion::{ClaseDespacho, Etapa, FormaRampas, Op, Prestamo, TipoPase, Valor};
use crate::mal::mal;
use crate::patrones::{Patron, Selectores, encaja, etiquetas, faltan, sobra};
use crate::texto::Texto;

/// El casillero de lo que la cinta tiene cogido mientras dura.
const DE_LA_CINTA: &str = "cinta";

impl Mesa<'_> {
    pub(super) fn en_el_tablero(&mut self, op: &Op) -> Hecho {
        match op {
            Op::DeclararFuncion {
                nombre,
                parametros,
                retorno,
            } => {
                self.declarar_funcion(nombre, parametros, retorno);
                Ok(())
            }
            Op::DeclararFormulario {
                nombre,
                campos,
                copia,
            } => {
                self.declarar_formulario(nombre, campos, *copia);
                Ok(())
            }
            Op::DeclararSelector {
                nombre,
                variantes,
                copia,
            } => {
                self.declarar_selector(nombre, variantes, *copia);
                Ok(())
            }
            Op::Rampas {
                sobre,
                selector,
                puertas,
                forma,
            } => self.rampas(sobre, selector, puertas, *forma),
            Op::SoltarFicha { valor, puerta } => self.soltar_ficha(valor, *puerta),
            Op::Cinta { de, estaciones } => self.cinta(de, estaciones),
            Op::Arrancar { con, en } => self.arrancar(con, en.as_deref()),
            Op::Pasar {
                pieza,
                pasos,
                sigue,
            } => self.pasar(pieza, pasos, *sigue),
            Op::Recoger { resultado } => self.recoger(resultado),
            Op::Despacho {
                ruta,
                clase,
                publico,
            } => self.despacho(ruta, *clase, *publico),
            Op::Visitar { ruta, desde } => self.visitar(ruta, desde),
            Op::TarjetaDeVisita { ruta, como, desde } => {
                self.tarjeta_de_visita(ruta, como.as_deref(), desde)
            }
            Op::Insignia {
                nombre,
                exige,
                regala,
            } => self.insignia(nombre, exige, regala),
            Op::Otorgar {
                insignia,
                a,
                metodos,
            } => self.otorgar(insignia, a, metodos),
            Op::Tallar {
                funcion,
                tipo,
                insignias,
            } => self.tallar(funcion, tipo, insignias),
            Op::Oferta {
                nombre,
                firma,
                pide,
            } => self.oferta(nombre, firma, pide),
            Op::Trabajar {
                quien,
                con,
                insignia,
            } => self.trabajar(quien, con, insignia.as_deref()),
            Op::Contratar { en, a } => self.contratar(en, a),
            Op::Sellar { regla } => self.sellar(*regla),
            Op::Salir { de } => self.sale_por(de),
            Op::Ensayo {
                nombre,
                pasa,
                mensaje,
            } => self.ensayo(nombre, *pasa, mensaje.as_deref()),
            Op::Etapa { etapa, texto } => self.etapa(*etapa, texto),
            // Estas ya las han aplicado `hacer` y `en_las_vias`. Van con su nombre, y no con un `_`, para que una
            // operación nueva no compile hasta que alguien la aplique.
            Op::Entrar { .. }
            | Op::Volver { .. }
            | Op::Entregar { .. }
            | Op::AbrirAmbito
            | Op::CerrarAmbito
            | Op::Declarar { .. }
            | Op::Asignar { .. }
            | Op::Calcular { .. }
            | Op::Mover { .. }
            | Op::Copiar { .. }
            | Op::Clonar { .. }
            | Op::Prestar { .. }
            | Op::Usar { .. }
            | Op::Modificar { .. }
            | Op::Empujar { .. }
            | Op::Insertar { .. }
            | Op::Sacar { .. }
            | Op::Recorrer { .. }
            | Op::Llamar { .. }
            | Op::Imprimir { .. }
            | Op::Decidir { .. }
            | Op::Vuelta { .. }
            | Op::Panico { .. }
            | Op::Rechazar { .. }
            | Op::Circuito { .. }
            | Op::Frenar { .. }
            | Op::Saltar { .. }
            | Op::Acabar => Ok(()),
        }
    }

    // -----------------------------------------------------------------------------------------
    // Tarjetas
    // -----------------------------------------------------------------------------------------

    /// El tablero, si es el que toca.
    pub(super) fn tablero(&mut self, clase: ClaseTablero, op: &str) -> Hecho<&mut Tablero> {
        match &mut self.e.tablero {
            Some(tablero) if tablero.clase == clase => Ok(tablero),
            _ => Err(mal!("la operación `{op}` no es de esta escena")),
        }
    }

    /// Pone una tarjeta en el tablero, si lo hay. Lo cuenta con `frase`.
    pub(super) fn tarjeta(&mut self, tarjeta: Tarjeta, frase: String) -> Id {
        let id = self.e.nuevo_id('j');
        self.cambio(&id, frase);
        if let Some(tablero) = &mut self.e.tablero {
            tablero.tarjetas.push(Tarjeta {
                id: id.clone(),
                ..tarjeta
            });
        }
        id
    }

    /// La fila que viene después de la última.
    pub(super) fn fila_nueva(&self) -> u16 {
        let tarjetas = self.e.tablero.iter().flat_map(|t| &t.tarjetas);
        // La ficha no tiene fila suya: está en la de su rampa.
        let puestas = tarjetas.filter(|t| t.clase != ClaseTarjeta::Ficha);
        puestas.map(|t| t.fila + 1).max().unwrap_or(0)
    }

    pub(super) fn poner_estado(&mut self, id: &str, estado: EstadoTarjeta) {
        let tarjetas = self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas);
        if let Some(t) = tarjetas.into_iter().find(|t| t.id == id) {
            t.estado = estado;
        }
    }

    /// Lo que estaba pasando ya pasó.
    fn calmar(&mut self) {
        for t in self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas) {
            if t.estado == EstadoTarjeta::Activa {
                t.estado = EstadoTarjeta::Quieta;
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // Firmas y formularios
    // -----------------------------------------------------------------------------------------

    /// E0106: el tipo que devuelve lleva un pase y la firma no dice de cuál de los que recibe sale.
    fn declarar_funcion(&mut self, nombre: &str, parametros: &[String], retorno: &str) {
        let tipo_de = |p: &str| p.split_once(':').map_or(p, |(_, t)| t).trim().to_string();
        let tipos: Vec<String> = parametros.iter().map(|p| tipo_de(p)).collect();
        let prestados: usize = tipos.iter().map(|t| pases_sin_nombre(t)).sum();
        let con_self = parametros.iter().any(|p| {
            let p = p.trim();
            p.starts_with('&') && p.ends_with("self")
        });
        let flecha = if retorno.is_empty() {
            String::new()
        } else {
            format!(" -> {retorno}")
        };
        self.cambio(
            "",
            format!(
                "Se declara `fn {nombre}({}){flecha}`.",
                parametros.join(", ")
            ),
        );
        if self.e.con_talleres {
            let id = self.e.nuevo_id('o');
            self.cambio(&id, String::new());
            self.e.talleres.push(Taller {
                id,
                nombre: nombre.into(),
                linea: self.ctx.linea,
                ventanillas: parametros.to_vec(),
                retorno: retorno.into(),
                entra: Vec::new(),
                sale: None,
            });
        }
        // Aquí lo decide el último sello.
        if self.hay_sellos() {
            self.colgar_firma("fn", nombre, parametros, retorno);
            return;
        }
        if pases_sin_nombre(retorno) > 0 && !con_self && prestados != 1 {
            self.sin_saber_de_quien(nombre, prestados, "");
        }
    }

    fn hay_sellos(&self) -> bool {
        (self.e.tablero.as_ref()).is_some_and(|t| t.clase == ClaseTablero::Sellos)
    }

    /// E0106: la función devuelve un pase y no se sabe de cuál de los que recibe sale.
    pub(super) fn sin_saber_de_quien(&mut self, nombre: &str, prestados: usize, culpable: &str) {
        let motivo = if prestados == 0 {
            "no recibe ningún pase del que pueda salir".to_string()
        } else {
            format!("recibe {prestados} y la firma no dice de cuál sale")
        };
        self.falla(
            "E0106",
            &[],
            format!("`{nombre}` devuelve un pase, pero {motivo}."),
            culpable,
            Vec::new(),
        );
    }

    fn declarar_formulario(&mut self, nombre: &str, campos: &[String], copia: bool) {
        let limpio = nombre.split('<').next().unwrap_or(nombre).to_string();
        if copia {
            self.e.definiciones.copiables.push(limpio.clone());
        }
        self.e
            .definiciones
            .formularios
            .push((limpio, campos.to_vec()));
        let detalle = campos.join(", ");
        let frase = format!("Se declara el formulario `{nombre}`: {detalle}.");
        let mut id = Id::new();
        if self.hay_sellos() {
            self.cambio("", frase);
            id = self.colgar_firma("struct", nombre, campos, "");
        } else {
            self.molde(nombre, detalle, frase);
        }
        // E0106: un campo que guarda un pase tiene que decir cuánto dura. `rustfmt` pone cada campo
        // en su línea, detrás de la del nombre.
        for (n, campo) in campos.iter().enumerate() {
            let tipo = campo.split_once(':').map_or("", |(_, t)| t);
            if pases_sin_nombre(tipo) > 0 {
                self.poner_estado(&id, EstadoTarjeta::Mal);
                self.falla_en(
                    self.ctx.linea + n as u16 + 1,
                    "E0106",
                    &[],
                    format!("`{nombre}` guarda un pase en `{campo}` y no dice cuánto dura."),
                    &id,
                    Vec::new(),
                );
            }
        }
    }

    fn declarar_selector(&mut self, nombre: &str, variantes: &[String], copia: bool) {
        if copia {
            self.e.definiciones.copiables.push(nombre.into());
        }
        self.e
            .definiciones
            .selectores
            .push((nombre.into(), variantes.to_vec()));
        let detalle = variantes.join(" · ");
        let frase = format!("Se declara el selector `{nombre}`, con estas posiciones: {detalle}.");
        self.molde(nombre, detalle, frase);
    }

    fn molde(&mut self, nombre: &str, detalle: String, frase: String) {
        let fila = self.fila_nueva();
        self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Molde,
                titulo: nombre.into(),
                detalle,
                estado: EstadoTarjeta::Quieta,
                fila,
                sangria: 0,
            },
            frase,
        );
    }

    // -----------------------------------------------------------------------------------------
    // Rampas
    // -----------------------------------------------------------------------------------------

    fn rampas(
        &mut self,
        sobre: &str,
        selector: &str,
        puertas: &[String],
        forma: FormaRampas,
    ) -> Hecho {
        self.tablero(ClaseTablero::Rampas, "rampas")?;
        self.apartado(selector);
        let patrones: Vec<Patron> = puertas.iter().map(|p| patron(p)).collect::<Hecho<_>>()?;
        self.colocar_rampas(puertas, forma);
        self.e.definiciones.sobre = sobre.into();
        let selectores: Selectores = &self.e.definiciones.selectores;
        // Las que no reciben ninguna ficha, porque las de antes se las llevan todas. Ahí `rustc` avisa.
        let apagadas: Vec<usize> = (0..puertas.len())
            .filter(|&n| sobra(&patrones[..n], &patrones[n], selector, selectores))
            .collect();
        let faltan = match forma {
            FormaRampas::Match => faltan(&patrones, selector, selectores),
            _ => Vec::new(),
        };
        self.cambio("", como_son(sobre, puertas, forma, &apagadas));
        for &n in &apagadas {
            let id = self.e.definiciones.puertas[n].1.clone();
            self.en_la_rampa(&id, EstadoTarjeta::Apagada, "aquí no llega ninguna ficha");
        }
        if faltan.is_empty() {
            return Ok(());
        }
        let fila = self.fila_nueva();
        let mut piezas = Vec::new();
        for (n, falta) in faltan.iter().enumerate() {
            let tarjeta = Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Rampa,
                titulo: falta.clone(),
                detalle: "sin rampa".into(),
                estado: EstadoTarjeta::Falta,
                fila: fila + n as u16,
                sangria: 0,
            };
            piezas.push(self.tarjeta(tarjeta, String::new()));
        }
        self.falla(
            "E0004",
            &[],
            format!(
                "este `match` no tiene rampa para {}: una ficha así no sabría por dónde bajar.",
                en_lista(&faltan)
            ),
            "",
            piezas,
        );
        Ok(())
    }

    /// `Option` y `Result` no los declara nadie: vienen con Rust. En la mesa, su apartado o su telegrama aparece con el
    /// primero que haya.
    pub(super) fn apartado(&mut self, selector: &str) {
        let mesa = self.e.tablero.as_ref();
        if mesa.is_none_or(|t| t.clase != ClaseTablero::Rampas) {
            return;
        }
        let selector = crate::tipos::mirado(selector);
        let dentro = crate::tipos::partes(selector);
        let (suyo, detalle) = match dentro.as_slice() {
            [dato] if selector.starts_with("Option<") => {
                ("Option<", format!("Some({dato}) · None"))
            }
            [dato, motivo] if selector.starts_with("Result<") => {
                ("Result<", format!("Ok({dato}) · Err({motivo})"))
            }
            _ => return,
        };
        let tarjetas = self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas);
        let puesto = tarjetas
            .into_iter()
            .find(|t| t.clase == ClaseTarjeta::Molde && t.titulo.starts_with(suyo));
        match puesto {
            Some(t) => (t.titulo, t.detalle) = (selector.into(), detalle),
            None => self.molde(selector, detalle, String::new()),
        }
    }

    /// Pone las rampas, o vuelve a dejar quietas las que hay si son las mismas: el mismo `match`, otra vez.
    fn colocar_rampas(&mut self, puertas: &[String], forma: FormaRampas) {
        let puestas = &self.e.definiciones.puertas;
        let mismas = self.e.definiciones.forma == forma
            && puestas.len() == puertas.len()
            && puestas.iter().zip(puertas).all(|((p, _), q)| p == q);
        self.e.definiciones.forma = forma;
        let tarjetas = self.e.tablero.iter_mut().map(|t| &mut t.tarjetas);
        for tarjetas in tarjetas {
            tarjetas.retain(|t| match t.clase {
                ClaseTarjeta::Rampa => mismas,
                clase => clase == ClaseTarjeta::Molde,
            });
        }
        if mismas {
            return self.nadie_baja();
        }
        let fila = self.fila_nueva();
        let mut colocadas = Vec::new();
        for (n, puerta) in puertas.iter().enumerate() {
            let tarjeta = Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Rampa,
                titulo: puerta.clone(),
                detalle: String::new(),
                estado: EstadoTarjeta::Quieta,
                fila: fila + n as u16,
                sangria: 0,
            };
            let id = self.tarjeta(tarjeta, String::new());
            colocadas.push((puerta.clone(), id));
        }
        self.e.definiciones.puertas = colocadas;
    }

    /// Las rampas, como antes de soltar nada. Las apagadas siguen apagadas.
    fn nadie_baja(&mut self) {
        for t in self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas) {
            let usada = matches!(t.estado, EstadoTarjeta::Activa | EstadoTarjeta::Mal);
            if t.clase == ClaseTarjeta::Rampa && usada {
                t.estado = EstadoTarjeta::Quieta;
                t.detalle.clear();
            }
        }
    }

    fn en_la_rampa(&mut self, id: &str, estado: EstadoTarjeta, detalle: &str) {
        let tarjetas = self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas);
        if let Some(t) = tarjetas.into_iter().find(|t| t.id == id) {
            t.estado = estado;
            t.detalle = detalle.into();
        }
    }

    fn soltar_ficha(&mut self, valor: &str, puerta: Option<usize>) -> Hecho {
        self.tablero(ClaseTablero::Rampas, "soltar_ficha")?;
        self.nadie_baja();
        let puertas = self.e.definiciones.puertas.clone();
        let forma = self.e.definiciones.forma;
        let ficha = patron(valor)?;
        let mut elegida = None;
        let mut portero = None;
        for (n, (escrita, id)) in puertas.iter().enumerate() {
            let patron = patron(escrita)?;
            if !encaja(&patron, &ficha) {
                self.en_la_rampa(id, EstadoTarjeta::Mal, "no encaja");
                continue;
            }
            match puerta {
                // Con `if`, el motor no sabe si se cumple: lo dice el guion.
                Some(p) if p != n + 1 => {
                    if !patron.condicion {
                        return Err(mal!(
                            "`{valor}` se queda en la rampa {} (`{escrita}`): no llega a la {p}",
                            n + 1
                        ));
                    }
                    portero = Some(n + 1);
                    self.en_la_rampa(
                        id,
                        EstadoTarjeta::Mal,
                        "encaja, pero el portero no la deja pasar",
                    );
                    continue;
                }
                None if patron.condicion => {
                    return Err(mal!(
                        "la rampa {} (`{escrita}`) tiene una condición: di con `puerta` por cuál baja `{valor}`",
                        n + 1
                    ));
                }
                _ => {}
            }
            elegida = Some((n, escrita.clone(), id.clone()));
            break;
        }
        self.apuntar_aguja(valor);
        let Some((n, escrita, id)) = elegida else {
            if forma == FormaRampas::Match {
                return Err(mal!("`{valor}` no encaja en ninguna rampa"));
            }
            let sola = puertas.first().map_or("", |(p, _)| p);
            let frase = format!("`{valor}` no encaja en `{sola}`: el programa sigue de largo.");
            // Por debajo de la última rampa: al final del tubo.
            self.poner_ficha(valor, u16::MAX, frase);
            return Ok(());
        };
        let salen: Vec<String> = etiquetas(&escrita, valor)
            .iter()
            .map(|(nombre, valor)| format!("{nombre} = {valor}"))
            .collect();
        let detalle = match salen.is_empty() {
            true => "por aquí".to_string(),
            false => format!("sale {}", salen.join(", ")),
        };
        self.en_la_rampa(&id, EstadoTarjeta::Activa, &detalle);
        let mut frase = match (forma, n) {
            (FormaRampas::Match, 0) => format!("`{valor}` baja por la primera rampa, `{escrita}`."),
            (FormaRampas::Match, _) => {
                let baja = format!(
                    "`{valor}` prueba las rampas de arriba abajo y baja por la {}, `{escrita}`",
                    n + 1
                );
                match portero {
                    Some(otra) => {
                        format!("{baja}. En la {otra} encajaba, pero no se cumple su condición.")
                    }
                    None => format!("{baja}: es la primera en la que encaja."),
                }
            }
            (_, 0) => format!("`{valor}` encaja en `{escrita}`."),
            _ => {
                let sola = puertas.first().map_or("", |(p, _)| p);
                format!("`{valor}` no encaja en `{sola}`: va al `else`.")
            }
        };
        if !salen.is_empty() {
            frase.push_str(&format!(" Sale {}.", en_lista(&salen)));
        }
        let tarjetas = self.e.tablero.iter().flat_map(|t| &t.tarjetas);
        let fila = tarjetas
            .into_iter()
            .find(|t| t.id == id)
            .map_or(0, |t| t.fila);
        self.poner_ficha(valor, fila, frase);
        Ok(())
    }

    /// La ficha es siempre la misma pieza: así se la ve ir de una rampa a otra.
    fn poner_ficha(&mut self, valor: &str, fila: u16, frase: String) {
        let tarjetas = self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas);
        if let Some(t) = tarjetas
            .into_iter()
            .find(|t| t.clase == ClaseTarjeta::Ficha)
        {
            t.titulo = valor.into();
            t.fila = fila;
            let id = t.id.clone();
            return self.cambio(&id, frase);
        }
        self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Ficha,
                titulo: valor.into(),
                detalle: String::new(),
                estado: EstadoTarjeta::Activa,
                fila,
                sangria: 0,
            },
            frase,
        );
    }

    /// Gira el selector hasta la posición de `valor`: `Ficha::Roja(7)`, `Some(3)`...
    fn apuntar_aguja(&mut self, valor: &str) {
        let ruta = valor.split(['(', '{', ' ']).next().unwrap_or(valor);
        let (selector, variante) = match ruta.partido_al_final("::") {
            Some((selector, variante)) => (selector, variante),
            None if matches!(ruta, "Some" | "None") => ("Option", ruta),
            None => return,
        };
        self.e.definiciones.aguja = Some(Aguja {
            selector: selector.ultimo_nombre().into(),
            variante: variante.into(),
            valor: valor.into(),
        });
    }

    // -----------------------------------------------------------------------------------------
    // La cinta
    // -----------------------------------------------------------------------------------------

    fn cinta(&mut self, de: &str, estaciones: &[String]) -> Hecho {
        self.tablero(ClaseTablero::Cinta, "cinta")?.tarjetas.clear();
        let pieza = |clase, titulo: &str, detalle: &str| Tarjeta {
            id: Id::new(),
            clase,
            titulo: titulo.into(),
            detalle: detalle.into(),
            estado: EstadoTarjeta::Quieta,
            fila: 0,
            sangria: 0,
        };
        // Lo que pone en la cinta cada manera de recorrer. Si sale de una variable, la cinta se queda, mientras dure, un pase
        // suyo o la colección entera.
        let pase = |de: &str, tipo| {
            Valor::Pase(Prestamo {
                de: de.into(),
                tipo,
                elemento: None,
                tramo: None,
            })
        };
        let (salen, lleva) = if let Some(v) = de.strip_suffix(".iter()") {
            ("pases de visita", Some((v, pase(v, TipoPase::Visita))))
        } else if let Some(v) = de.strip_suffix(".iter_mut()") {
            ("pases de obra", Some((v, pase(v, TipoPase::Obra))))
        } else if let Some(v) = de.strip_suffix(".into_iter()") {
            ("con su llave", Some((v, Valor::Mover(v.into()))))
        } else {
            ("de aquí salen", None)
        };
        if let Some((variable, valor)) = lleva
            && self.e.buscar(variable).is_some()
        {
            self.recibir(&valor, DE_LA_CINTA, false)?;
        }
        let frase = format!(
            "Se monta una cinta que saldrá de `{de}`. Está parada: nadie recoge todavía al final."
        );
        self.tarjeta(pieza(ClaseTarjeta::Extremo, de, salen), frase);
        let mut ids = Vec::new();
        for estacion in estaciones {
            let quien = if estacion.starts_with("filter") {
                "operaria"
            } else {
                "estación"
            };
            ids.push(self.tarjeta(
                pieza(ClaseTarjeta::Estacion, estacion, quien),
                String::new(),
            ));
        }
        // El sitio de quien recoge, vacío hasta que llegue.
        let vacio = Tarjeta {
            estado: EstadoTarjeta::Falta,
            ..pieza(ClaseTarjeta::Extremo, "¿quién recoge?", "nadie")
        };
        self.e.definiciones.recoge = self.tarjeta(vacio, String::new());
        self.e.definiciones.estaciones = ids;
        self.e.definiciones.en_marcha = false;
        Ok(())
    }

    fn arrancar(&mut self, con: &str, en: Option<&str>) -> Hecho {
        self.tablero(ClaseTablero::Cinta, "arrancar")?;
        // Un carro sin cartel: `collect` no sabe qué llenar.
        let sin_cartel = en == Some("?");
        self.e.definiciones.en_marcha = !sin_cartel;
        let recoge = self.e.definiciones.recoge.clone();
        let tarjetas = self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas);
        for t in tarjetas {
            if t.id == recoge {
                t.titulo = con.into();
                (t.detalle, t.estado) = match en {
                    Some("?") => ("¿en qué lo meto?".into(), EstadoTarjeta::Falta),
                    Some(carro) => (format!("en: {carro}"), EstadoTarjeta::Activa),
                    None => ("recoge".into(), EstadoTarjeta::Activa),
                };
            } else if t.clase == ClaseTarjeta::Estacion && !sin_cartel {
                // En marcha.
                t.estado = EstadoTarjeta::Bien;
            }
        }
        let frase = if sin_cartel {
            format!("`{con}` viene a recoger con un carro sin cartel: no se sabe de qué tipo es.")
        } else {
            format!("`{con}` recoge al final: ahora sí se mueve la cinta.")
        };
        self.cambio(&recoge, frase);
        Ok(())
    }

    fn pasar(&mut self, pieza: &str, pasos: &[String], sigue: bool) -> Hecho {
        let tarjetas = &self.tablero(ClaseTablero::Cinta, "pasar")?.tarjetas;
        // Una lata que se quedó a medias está activa: esta tiene que ser la misma, un poco más adelante.
        let a_medias = tarjetas
            .last()
            .filter(|t| t.clase == ClaseTarjeta::Lata && t.estado == EstadoTarjeta::Activa);
        let a_medias = a_medias.map(|t| t.fila);
        let recorrido = [pieza].into_iter().chain(pasos.iter().map(String::as_str));
        let mut puestas = 0;
        if a_medias.is_some() {
            let mut pasadas = tarjetas.iter().filter(|t| Some(t.fila) == a_medias);
            for texto in recorrido.clone() {
                match pasadas.next() {
                    Some(t) if t.titulo == texto => puestas += 1,
                    Some(_) => {
                        return Err(mal!(
                            "`pasar`: `{pieza}` no sigue el camino de la lata que está a medias"
                        ));
                    }
                    None => break,
                }
            }
            if pasadas.next().is_some() {
                return Err(mal!("`pasar`: `{pieza}` ya iba más adelante"));
            }
        }
        if !self.e.definiciones.en_marcha {
            return Err(mal!(
                "`pasar` con la cinta parada: hasta que alguien recoge (`arrancar`) no se mueve nada"
            ));
        }
        let estaciones = self.e.definiciones.estaciones.len();
        if pasos.len() > estaciones {
            return Err(mal!(
                "`pasar`: {} pasos y solo hay {estaciones} estaciones",
                pasos.len()
            ));
        }
        self.calmar();
        let ultimo = pasos.last().map_or(pieza, String::as_str);
        let se_cae = !sigue && pasos.len() < estaciones;
        let fin = if se_cae {
            format!("la retiran en la estación {}", pasos.len() + 1)
        } else if sigue && pasos.is_empty() {
            "todavía no ha pasado por ninguna estación".into()
        } else if sigue {
            format!("sale de la estación {} como {ultimo}", pasos.len())
        } else {
            format!("llega al final como {ultimo}")
        };
        let mut frase = if a_medias.is_some() {
            format!("{pieza} sigue adelante: {fin}.")
        } else {
            format!("{pieza} entra en la cinta: {fin}.")
        };
        let fila = a_medias.unwrap_or_else(|| self.fila_nueva());
        let total = pasos.len() + 1;
        // La que retiran se ve en la estación que la retira, con lo que llevaba al entrar en ella.
        let retirada = se_cae.then_some(ultimo);
        for (n, texto) in recorrido.chain(retirada).enumerate().skip(puestas) {
            let estado = if n == total {
                EstadoTarjeta::Mal
            } else if n + 1 < total || se_cae {
                EstadoTarjeta::Quieta
            } else if sigue {
                EstadoTarjeta::Activa
            } else {
                EstadoTarjeta::Bien
            };
            self.tarjeta(
                Tarjeta {
                    id: Id::new(),
                    clase: ClaseTarjeta::Lata,
                    titulo: texto.into(),
                    detalle: if n == total { "fuera" } else { "" }.into(),
                    estado,
                    fila,
                    sangria: 0,
                },
                std::mem::take(&mut frase),
            );
        }
        Ok(())
    }

    fn recoger(&mut self, resultado: &str) -> Hecho {
        self.tablero(ClaseTablero::Cinta, "recoger")?;
        if !self.e.definiciones.en_marcha {
            return Err(mal!(
                "`recoger` con la cinta parada: falta `arrancar` antes"
            ));
        }
        self.calmar();
        self.soltar(DE_LA_CINTA);
        let fila = self.fila_nueva();
        self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Extremo,
                titulo: resultado.into(),
                detalle: "resultado".into(),
                estado: EstadoTarjeta::Activa,
                fila,
                sangria: 0,
            },
            format!("La cinta se para. Al final queda {resultado}."),
        );
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // El organigrama
    // -----------------------------------------------------------------------------------------

    fn despacho(&mut self, ruta: &str, clase: ClaseDespacho, publico: bool) -> Hecho {
        self.tablero(ClaseTablero::Organigrama, "despacho")?;
        self.calmar();
        let publico = publico || clase == ClaseDespacho::Variante;
        let despachos = &mut self.e.definiciones.despachos;
        if let Some(d) = despachos.iter_mut().find(|d| d.ruta == ruta) {
            if (d.clase, clase) != (ClaseDespacho::Archivo, ClaseDespacho::Modulo) {
                return Err(mal!("`{ruta}` ya está en el organigrama"));
            }
            (d.clase, d.publico) = (clase, publico);
            d.nota = Some(format!("{ruta}.rs"));
            let tarjeta = d.tarjeta.clone();
            let frase = format!("`{ruta}.rs` queda dado de alta: ya es el módulo `{ruta}`.");
            self.cambio(&tarjeta, frase);
            return Ok(());
        }
        if let Some((padre, _)) = ruta.partido_al_final("::")
            && !despachos.iter().any(|d| d.ruta == padre)
        {
            return Err(mal!("`{ruta}`: falta antes el despacho de `{padre}`"));
        }
        let como = match (clase, publico) {
            (ClaseDespacho::Archivo, _) => "está en la carpeta, sin dar de alta",
            (ClaseDespacho::Edificio, false) => "es otro *crate*, y `Cargo.toml` no lo apunta",
            (ClaseDespacho::Edificio, true) => "es otro *crate*, apuntado en `Cargo.toml`",
            _ if ruta == "main" => "es la puerta a la calle",
            (_, true) => "es para el público (`pub`)",
            (_, false) => "es privado",
        };
        self.nuevo_despacho(ruta, clase, publico, None, format!("`{ruta}` {como}."));
        Ok(())
    }

    fn nuevo_despacho(
        &mut self,
        ruta: &str,
        clase: ClaseDespacho,
        publico: bool,
        nota: Option<String>,
        frase: String,
    ) {
        let tarjeta = self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Despacho,
                titulo: ruta.ultimo_nombre().into(),
                detalle: String::new(),
                estado: EstadoTarjeta::Quieta,
                fila: 0,
                sangria: 0,
            },
            frase,
        );
        self.e.definiciones.despachos.push(Despacho {
            ruta: ruta.into(),
            clase,
            publico,
            tarjeta,
            nota,
        });
    }

    fn visitar(&mut self, ruta: &str, desde: &str) -> Hecho {
        self.tablero(ClaseTablero::Organigrama, "visitar")?;
        if let Some((_, id)) = self.recorrer_ruta(ruta, desde, false)? {
            let frase = format!("El camino `{ruta}` está abierto hasta el final.");
            self.cambio(&id, frase);
        }
        Ok(())
    }

    /// `use`: se recorre el camino una vez y queda apuntado. No copia nada.
    fn tarjeta_de_visita(&mut self, ruta: &str, como: Option<&str>, desde: &str) -> Hecho {
        self.tablero(ClaseTablero::Organigrama, "tarjeta_de_visita")?;
        if let Some((entera, _)) = self.recorrer_ruta(ruta, desde, true)? {
            let nombre = como.unwrap_or(ruta.ultimo_nombre());
            let frase = if nombre == entera {
                format!("Desde aquí ya se puede decir `{nombre}`, sin más.")
            } else {
                format!("En adelante, `{nombre}` es `{entera}`.")
            };
            let suya = dentro_de(desde, nombre);
            self.nuevo_despacho(&suya, ClaseDespacho::Visita, false, Some(entera), frase);
        }
        Ok(())
    }

    /// De puerta en puerta. Devuelve la ruta desde la raíz y la última puerta, o `None` si no se llega.
    ///
    /// E0603 y E0616: lo privado solo se ve desde su propio módulo y los de dentro. E0432 y E0433: ahí no hay nada con ese
    /// nombre.
    fn recorrer_ruta(
        &mut self,
        ruta: &str,
        desde: &str,
        en_use: bool,
    ) -> Hecho<Option<(String, Id)>> {
        self.calmar();
        let despachos = self.e.definiciones.despachos.clone();
        let buscar = |ruta: &str| despachos.iter().find(|d| d.ruta == ruta);
        // La raíz no tiene despacho: se sale de la puerta a la calle.
        let puerta = |ruta: &str| buscar(if ruta.is_empty() { "main" } else { ruta });
        let mut camino: Vec<Id> = Vec::new();
        camino.extend(puerta(desde).map(|d| d.tarjeta.clone()));
        let mut aqui = String::from(desde);
        let mut resto = ruta;
        let mut final_ = None;
        while !resto.is_empty() {
            let (nombre, sigue) = resto.partido("::").unwrap_or((resto, ""));
            let primero = resto.len() == ruta.len();
            resto = sigue;
            match nombre {
                "self" => continue,
                "crate" | "super" => {
                    let padre = aqui.partido_al_final("::").map_or("", |(padre, _)| padre);
                    aqui = if nombre == "super" { padre } else { "" }.into();
                    camino.extend(puerta(&aqui).map(|d| d.tarjeta.clone()));
                    continue;
                }
                _ => {}
            }
            let entera = dentro_de(&aqui, nombre);
            // Los otros edificios se ven desde cualquier despacho.
            let otro = |d: &&Despacho| primero && d.clase == ClaseDespacho::Edificio;
            let d = buscar(&entera).or_else(|| buscar(nombre).filter(otro));
            let falta = d.is_none_or(|d| match d.clase {
                ClaseDespacho::Archivo => true,
                ClaseDespacho::Edificio => !d.publico,
                _ => false,
            });
            if falta {
                // Lo que hay con ese nombre en otro sitio, o el despacho desde el que se busca.
                let Some(d) = d.or_else(|| buscar(nombre).and(puerta(desde))) else {
                    return Err(mal!(
                        "no hay ningún despacho `{entera}`: falta un `despacho` antes"
                    ));
                };
                camino.push(d.tarjeta.clone());
                let motivo = match d.clase {
                    ClaseDespacho::Archivo => {
                        format!("`{nombre}.rs` existe, pero falta `mod {nombre};`")
                    }
                    ClaseDespacho::Edificio => {
                        format!("`{nombre}` es otro *crate*, y `Cargo.toml` no lo apunta")
                    }
                    _ => format!("dentro de `{desde}` no hay ningún `{nombre}`"),
                };
                let codigo = if en_use { "E0432" } else { "E0433" };
                let id = d.tarjeta.clone();
                self.no_se_llega(camino, codigo, EstadoTarjeta::Falta, motivo, &id);
                return Ok(None);
            }
            let Some(d) = d else { break };
            camino.push(d.tarjeta.clone());
            // Lo privado se ve en todo el módulo en el que está, aunque esté dentro de un tipo.
            let mut modulo = entera.as_str();
            loop {
                modulo = modulo.partido_al_final("::").map_or("", |(padre, _)| padre);
                if buscar(modulo).is_none_or(|m| m.clase == ClaseDespacho::Modulo) {
                    break;
                }
            }
            let sobra = desde.strip_prefix(modulo);
            let es_de_dentro =
                sobra.is_some_and(|s| modulo.is_empty() || s.is_empty() || s.starts_with("::"));
            if !d.publico && !es_de_dentro {
                let quien = if desde.is_empty() { "la raíz" } else { desde };
                let motivo = format!("`{entera}` es privado: desde {quien} no se puede pasar");
                let codigo = if d.clase == ClaseDespacho::Campo {
                    "E0616"
                } else {
                    "E0603"
                };
                self.no_se_llega(camino, codigo, EstadoTarjeta::Mal, motivo, &d.tarjeta);
                return Ok(None);
            }
            final_ = Some(d.tarjeta.clone());
            aqui = entera;
            if d.clase == ClaseDespacho::Visita {
                // La tarjeta ya sabe el camino.
                aqui = d.nota.clone().unwrap_or_default();
                final_ = buscar(&aqui).map(|d| d.tarjeta.clone());
                camino.extend(final_.clone());
            } else if d.clase == ClaseDespacho::Edificio {
                // Lo que hay dentro de otro edificio no se dibuja.
                aqui = ruta.into();
                break;
            }
        }
        for id in &camino {
            self.poner_estado(id, EstadoTarjeta::Activa);
        }
        self.e.definiciones.camino = camino;
        Ok(final_.map(|id| (aqui, id)))
    }

    fn no_se_llega(
        &mut self,
        camino: Vec<Id>,
        codigo: &str,
        estado: EstadoTarjeta,
        motivo: String,
        donde: &Id,
    ) {
        for id in &camino {
            self.poner_estado(id, EstadoTarjeta::Activa);
        }
        self.poner_estado(donde, estado);
        self.e.definiciones.camino = camino;
        self.falla(codigo, &[], format!("{motivo}."), donde, Vec::new());
    }

    // -----------------------------------------------------------------------------------------
    // Los ensayos y la máquina
    // -----------------------------------------------------------------------------------------

    /// Una prueba empieza o, si ya estaba en marcha, acaba.
    fn ensayo(&mut self, nombre: &str, pasa: Option<bool>, mensaje: Option<&str>) -> Hecho {
        self.solo_si_compila("ensayo")?;
        let tablero = self.tablero(ClaseTablero::Ensayos, "ensayo")?;
        let puesta = tablero.tarjetas.iter().position(|t| t.titulo == nombre);
        let (estado, como) = match pasa {
            None => (EstadoTarjeta::Activa, "está en marcha"),
            Some(true) => (EstadoTarjeta::Bien, "sale verde"),
            Some(false) => (EstadoTarjeta::Mal, "sale rojo"),
        };
        let detalle = mensaje.unwrap_or_default().trim_end();
        let mut frase = format!("El ensayo `{nombre}` {como}.");
        if !detalle.is_empty() {
            frase = format!("{frase} {}.", detalle.replace('\n', ", "));
        }
        if let Some(tarjeta) = puesta.and_then(|n| tablero.tarjetas.get_mut(n)) {
            tarjeta.estado = estado;
            tarjeta.detalle = detalle.into();
            let id = tarjeta.id.clone();
            self.cambio(&id, frase);
            return Ok(());
        }
        let tarjeta = Tarjeta {
            id: Id::new(),
            clase: ClaseTarjeta::Ensayo,
            titulo: nombre.into(),
            detalle: detalle.into(),
            estado,
            fila: self.fila_nueva(),
            sangria: 0,
        };
        self.tarjeta(tarjeta, frase);
        Ok(())
    }

    fn etapa(&mut self, etapa: Etapa, texto: &str) -> Hecho {
        self.tablero(ClaseTablero::Maquina, "etapa")?;
        let (orden, titulo) = match etapa {
            Etapa::Codigo => (0, "Código"),
            Etapa::Revision => (1, "Revisión"),
            Etapa::Maletin => (2, "Maletín"),
            Etapa::Ejecucion => (3, "Ejecución"),
        };
        // Del código no sale ningún ejecutable si no pasa la revisión.
        if orden >= 2 {
            self.solo_si_compila(if orden == 2 {
                "etapa maletin"
            } else {
                "etapa ejecucion"
            })?;
        }
        for t in self.e.tablero.iter_mut().flat_map(|t| &mut t.tarjetas) {
            if t.estado == EstadoTarjeta::Activa {
                t.estado = EstadoTarjeta::Bien;
            }
        }
        self.tarjeta(
            Tarjeta {
                id: Id::new(),
                clase: ClaseTarjeta::Etapa,
                titulo: titulo.into(),
                detalle: texto.into(),
                estado: EstadoTarjeta::Activa,
                fila: orden,
                sangria: 0,
            },
            format!("{titulo}: {texto}"),
        );
        Ok(())
    }
}

/// Cuántos `&` de un tipo no llevan su `'a`: `&str` uno, `&'a str` ninguno.
pub(super) fn pases_sin_nombre(tipo: &str) -> usize {
    tipo.split('&')
        .skip(1)
        .filter(|resto| !resto.trim_start().starts_with('\''))
        .count()
}

/// «`a`», «`a` y `b`», «`a`, `b` y `c`».
pub(super) fn en_lista(cosas: &[String]) -> String {
    let entre_comillas: Vec<String> = cosas.iter().map(|c| format!("`{c}`")).collect();
    match entre_comillas.split_last() {
        None => String::new(),
        Some((ultima, [])) => ultima.clone(),
        Some((ultima, resto)) => format!("{} y {ultima}", resto.join(", ")),
    }
}

/// «`match caja` pone 3 rampas, de arriba abajo.»
fn como_son(sobre: &str, puertas: &[String], forma: FormaRampas, apagadas: &[usize]) -> String {
    let primera = puertas.first().map_or("", String::as_str);
    let mut frase = match (forma, puertas.len()) {
        (FormaRampas::Match, 1) => format!("`match {sobre}` pone una sola rampa."),
        (FormaRampas::Match, n) => format!("`match {sobre}` pone {n} rampas, de arriba abajo."),
        (_, 1) => format!(
            "`{}` mira `{sobre}` y pone una sola rampa, `{primera}`.",
            forma.escrita()
        ),
        _ => format!(
            "`{}` mira `{sobre}` y pone una sola rampa, `{primera}`. Lo que no encaje irá al `else`.",
            forma.escrita()
        ),
    };
    for n in apagadas {
        frase.push_str(&format!(
            " A la rampa {} no llega ninguna ficha: las de encima se las llevan todas. El Escribano avisa.",
            n + 1
        ));
    }
    frase
}
/// `nombre` dentro del módulo `padre`; vacío, la raíz.
fn dentro_de(padre: &str, nombre: &str) -> String {
    if padre.is_empty() {
        nombre.into()
    } else {
        format!("{padre}::{nombre}")
    }
}

/// Un patrón de los que escribe el guion.
fn patron(escrito: &str) -> Hecho<Patron> {
    Patron::leer(escrito).ok_or_else(|| mal!("hay un patrón vacío"))
}

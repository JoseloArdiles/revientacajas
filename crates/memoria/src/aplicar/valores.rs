//! Los valores del guion: de `{ texto = "oro" }` a una taquilla con su llave.
//!
//! Un valor puede llevar otros dentro, como una tupla de textos: `evaluar` se llama a sí misma con
//! cada uno, y `vaciar` hace lo mismo al revés, como cuando Rust libera un `Vec<String>`
//! (parada 5).
//!
//! **Rust que se ve aquí:** un `match` es una expresión. El de `evaluar` da dos cosas a la vez, el
//! contenido y su tipo, en una tupla (parada 8).

use super::comprobar::{Acceso, clase};
use super::{Hecho, Mesa};
use crate::escena::{
    Aguja, CampoCompuesto, ClaseCompuesto, Contenido, Destino, Deuda, EstadoCasillero,
    EstadoTaquilla, FormaTaquilla, Id, Pase, Percha, Rotulo, Taquilla,
};
use crate::guion::{Prestamo, TipoPase, Valor};
use crate::mal::{Mal, mal};
use crate::texto::Texto;
use crate::tipos;

/// Un valor ya puesto en la escena, a falta de guardarlo en su sitio.
#[derive(Debug, Clone)]
pub(super) struct Hallado {
    pub contenido: Contenido,
    pub tipo: String,
    /// Ya se ha contado de dónde sale («la llave pasa de `botin` a `maleta`»).
    pub contado: bool,
}

impl Mesa<'_> {
    /// Calcula un valor. `pista`: el tipo, si se sabe. `para`: el sitio que lo va a recibir, tal como
    /// se escribe; da nombre a las taquillas nuevas.
    pub fn evaluar(&mut self, valor: &Valor, pista: Option<&str>, para: &str) -> Hecho<Hallado> {
        let tipo_o = |tipo: &str| pista.unwrap_or(tipo).to_string();
        let suelto = |texto: String| Contenido::Valor { texto };
        let (contenido, tipo) = match valor {
            Valor::Mover(de) => return self.entregar(de, para),
            Valor::Copiar(de) => return self.fotocopiar(de, para),
            Valor::Clonar(de) => return self.clonado(de, para),
            Valor::Pase(prestamo) => return self.dar_pase(prestamo, Some(para), None),

            Valor::Entero(n) => {
                let tipo = tipo_o("i32");
                if !tipos::cabe(&tipo, *n) {
                    return Err(mal!(
                        "el número {n} no cabe en un `{tipo}`: ese programa no compila"
                    ));
                }
                (suelto(n.to_string()), tipo)
            }
            Valor::Decimal(n) => (suelto(n.clone()), tipo_o("f64")),
            Valor::Booleano(b) => (suelto(b.to_string()), "bool".into()),
            Valor::Caracter(c) => (suelto(format!("'{c}'")), "char".into()),
            Valor::Literal(texto) => (self.rotulo(texto), "&str".into()),
            Valor::Texto(texto) => {
                let forma = FormaTaquilla::Texto {
                    texto: texto.clone(),
                };
                (self.nueva_taquilla(forma, para), "String".into())
            }
            Valor::Lista(numeros) => {
                let valores: Vec<Valor> = numeros.iter().map(|n| Valor::Entero(*n)).collect();
                self.estante(&valores, pista.or(Some("Vec<i32>")), para)?
            }
            Valor::Estante(valores) => self.estante(valores, pista, para)?,
            Valor::Guardarropa(parejas) => self.guardarropa(parejas, pista, para)?,
            Valor::Tupla(valores) => {
                let pistas = pista.map(tipos::partes).unwrap_or_default();
                let con_nombre = numerados(valores);
                let (contenido, tipos) =
                    self.compuesto(ClaseCompuesto::Tupla, "", &con_nombre, &pistas, para)?;
                let coma = if tipos.len() == 1 { "," } else { "" };
                (contenido, format!("({}{coma})", tipos.join(", ")))
            }
            Valor::Fila(valores) => {
                let pistas = vec![pista.map_or("", tipos::elemento); valores.len()];
                let con_nombre = numerados(valores);
                let (contenido, tipos) =
                    self.compuesto(ClaseCompuesto::Fila, "", &con_nombre, &pistas, para)?;
                let elemento = tipos.first().map_or("_", String::as_str);
                (contenido, format!("[{elemento}; {}]", valores.len()))
            }
            Valor::Formulario { tipo, campos } => {
                let declarados = self.campos_declarados(tipo);
                let pistas: Vec<&str> = campos
                    .iter()
                    .map(|(nombre, _)| {
                        declarados
                            .iter()
                            .find_map(|c| c.split_once(':').filter(|(n, _)| n.trim() == nombre))
                            .map_or("", |(_, tipo)| tipo.trim())
                    })
                    .collect();
                let clase = ClaseCompuesto::Formulario;
                let campos: Vec<(String, &Valor)> =
                    campos.iter().map(|(n, v)| (n.clone(), v)).collect();
                let titulo = tipo.split('<').next().unwrap_or(tipo);
                // `struct Aviso<'a>`: la ficha va atada a los dueños de lo que miran sus campos.
                let atada = pistas.iter().any(|p| p.contains('\''));
                let (contenido, _) = self.compuesto(clase, titulo, &campos, &pistas, para)?;
                if atada {
                    let mut suyos = Vec::new();
                    self.pases_guardados(&contenido, &mut suyos);
                    for p in self.e.pases.iter_mut().filter(|p| suyos.contains(&p.id)) {
                        p.hilo = Some("'a".into());
                    }
                }
                (contenido, tipo.clone())
            }
            Valor::Variante {
                tipo,
                nombre,
                datos,
            } => {
                let clase = match tipo.split('<').next() {
                    Some("Option") => ClaseCompuesto::Apartado,
                    Some("Result") => ClaseCompuesto::Telegrama,
                    _ => ClaseCompuesto::Selector,
                };
                let tipo = pista
                    .filter(|p| p.starts_with(tipo.as_str()))
                    .unwrap_or(tipo);
                let declarados = self.datos_de_variante(tipo, nombre);
                // `segundos: u32` si la variante pone nombre a sus datos, o solo `u32`.
                let pistas: Vec<&str> = declarados.iter().map(|d| tipo_del_dato(d).1).collect();
                let con_nombre = numerados(datos).into_iter().enumerate();
                let con_nombre: Vec<(String, &Valor)> = con_nombre
                    .map(|(n, (numero, valor))| {
                        let nombre = declarados.get(n).and_then(|d| tipo_del_dato(d).0);
                        (nombre.map_or(numero, String::from), valor)
                    })
                    .collect();
                let (contenido, _) = self.compuesto(clase, nombre, &con_nombre, &pistas, para)?;
                // La aguja sigue al valor de una variable, no a cada uno de los que hay en un *array* o un `struct`.
                if !para.contains(['[', '.']) {
                    self.e.definiciones.aguja = Some(Aguja {
                        selector: tipo.split('<').next().unwrap_or(tipo).into(),
                        variante: nombre.clone(),
                        valor: self.e.escrito(&contenido),
                    });
                    self.apartado(tipo);
                }
                (contenido, tipo.to_string())
            }
            Valor::Navaja(bolsillo) => {
                let campos: Vec<(String, &Valor)> =
                    bolsillo.iter().map(|(n, v)| (n.clone(), v)).collect();
                let clase = ClaseCompuesto::Navaja;
                let (contenido, _) = self.compuesto(clase, "navaja", &campos, &[], para)?;
                (contenido, "navaja".into())
            }
        };
        Ok(Hallado {
            contenido,
            tipo,
            contado: false,
        })
    }

    fn campos_declarados(&self, tipo: &str) -> Vec<String> {
        let nombre = tipo.split('<').next().unwrap_or(tipo);
        self.e
            .definiciones
            .formularios
            .iter()
            .find(|(n, _)| n == nombre)
            .map(|(_, campos)| campos.clone())
            .unwrap_or_default()
    }

    /// Los tipos de lo que lleva dentro una variante: `Some` de `Option<u8>`, `["u8"]`.
    pub fn datos_de_variante(&self, tipo: &str, nombre: &str) -> Vec<String> {
        let partes = tipos::partes(tipo);
        let uno = |n: usize| partes.get(n).map(ToString::to_string).into_iter().collect();
        match nombre {
            "Some" | "Ok" => return uno(0),
            "Err" => return uno(1),
            _ => {}
        }
        self.e
            .definiciones
            .selectores
            .iter()
            .filter(|(selector, _)| selector == tipo)
            .flat_map(|(_, variantes)| variantes)
            .find(|v| v.split(['(', '{', ' ']).next() == Some(nombre))
            .map(|v| {
                let datos = v.strip_prefix(nombre).unwrap_or_default().trim();
                // `Sonando { segundos: u32 }` se separa igual que `Sonando(u32)`.
                let datos = datos.replace('{', "(").replace('}', ")");
                tipos::partes(&datos)
                    .iter()
                    .map(ToString::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Varias piezas juntas. Devuelve también el tipo de cada una.
    fn compuesto(
        &mut self,
        clase: ClaseCompuesto,
        titulo: &str,
        valores: &[(String, &Valor)],
        pistas: &[&str],
        para: &str,
    ) -> Hecho<(Contenido, Vec<String>)> {
        let mut campos = Vec::new();
        let mut tipos = Vec::new();
        for (n, (nombre, valor)) in valores.iter().enumerate() {
            let id = self.e.nuevo_id('f');
            let pista = pistas.get(n).copied().filter(|p| !p.is_empty());
            let suyo = match clase {
                ClaseCompuesto::Fila => format!("{para}[{n}]"),
                _ => format!("{para}.{nombre}"),
            };
            let v = self.evaluar(valor, pista, &suyo)?;
            tipos.push(v.tipo.clone());
            campos.push(CampoCompuesto {
                id,
                nombre: nombre.clone(),
                tipo: v.tipo,
                contenido: v.contenido,
                movido: None,
            });
        }
        let contenido = Contenido::Compuesto {
            clase,
            titulo: titulo.into(),
            campos,
        };
        Ok((contenido, tipos))
    }

    /// Un literal: si ya hay un rótulo con ese texto, es el mismo.
    fn rotulo(&mut self, texto: &str) -> Contenido {
        let rotulo = match self.e.rotulos.iter().find(|r| r.texto == texto) {
            Some(r) => r.id.clone(),
            None => {
                let id = self.e.nuevo_id('r');
                self.e.rotulos.push(Rotulo {
                    id: id.clone(),
                    texto: texto.into(),
                });
                self.cambio(&id, String::new());
                id
            }
        };
        Contenido::Rotulo { rotulo }
    }

    fn estante(
        &mut self,
        valores: &[Valor],
        pista: Option<&str>,
        para: &str,
    ) -> Hecho<(Contenido, String)> {
        // La taquilla del estante va antes que las de sus elementos: su número es el menor.
        let vacio = FormaTaquilla::Estante {
            elementos: Vec::new(),
        };
        let llave = self.nueva_taquilla(vacio, para);
        let mut elementos = Vec::new();
        let mut tipo = "_".to_string();
        for (n, valor) in valores.iter().enumerate() {
            let hueco = format!("{para}[{n}]");
            let v = self.evaluar(valor, pista.map(tipos::elemento), &hueco)?;
            tipo = v.tipo;
            elementos.push(v.contenido);
        }
        self.llenar(&llave, FormaTaquilla::Estante { elementos });
        let tipo = pista.map_or_else(|| format!("Vec<{tipo}>"), String::from);
        Ok((llave, tipo))
    }

    fn guardarropa(
        &mut self,
        parejas: &[(Valor, Valor)],
        pista: Option<&str>,
        para: &str,
    ) -> Hecho<(Contenido, String)> {
        let vacio = FormaTaquilla::Guardarropa {
            perchas: Vec::new(),
        };
        let llave = self.nueva_taquilla(vacio, para);
        let pistas = pista.map(tipos::partes).unwrap_or_default();
        let mut perchas = Vec::new();
        let (mut de_clave, mut de_valor) = ("_".to_string(), "_".to_string());
        for (n, (clave, valor)) in parejas.iter().enumerate() {
            let hueco = format!("{para}[{n}]");
            let clave = self.evaluar(clave, pistas.first().copied(), &hueco)?;
            let valor = self.evaluar(valor, pistas.get(1).copied(), &hueco)?;
            (de_clave, de_valor) = (clave.tipo, valor.tipo);
            perchas.push(Percha {
                clave: clave.contenido,
                valor: valor.contenido,
            });
        }
        self.llenar(&llave, FormaTaquilla::Guardarropa { perchas });
        let tipo = pista.map_or_else(|| format!("HashMap<{de_clave}, {de_valor}>"), String::from);
        Ok((llave, tipo))
    }

    /// Una taquilla nueva con su llave.
    fn nueva_taquilla(&mut self, forma: FormaTaquilla, encargo: &str) -> Contenido {
        let id = self.e.nuevo_id('t');
        let llave = self.e.nuevo_id('l');
        let numero = self.e.siguiente_numero_de_taquilla();
        self.e.taquillas.push(Taquilla {
            id: id.clone(),
            numero,
            forma: FormaTaquilla::Texto {
                texto: String::new(),
            },
            ocupado: 0,
            capacidad: None,
            estado: EstadoTaquilla::Ocupada,
            encargo: encargo.into(),
        });
        self.cambio(&id, String::new());
        self.cambio(&llave, String::new());
        let contenido = Contenido::Llave {
            llave,
            taquilla: id,
        };
        self.llenar(&contenido, forma);
        contenido
    }

    /// Pone la forma de una taquilla recién hecha. Con `String::from` y `vec!`, la capacidad es justo
    /// lo que ocupa (comprobado con una sonda, 6.9.3); la de un `HashMap` no se sabe sin preguntarla.
    fn llenar(&mut self, llave: &Contenido, forma: FormaTaquilla) {
        let Contenido::Llave { taquilla, .. } = llave else {
            return;
        };
        if let Some(t) = self.e.taquilla_mut(taquilla) {
            t.ocupado = forma.ocupado();
            t.capacidad = match forma {
                FormaTaquilla::Guardarropa { .. } => None,
                _ => Some(t.ocupado),
            };
            t.forma = forma;
        }
    }

    // -----------------------------------------------------------------------------------------
    // Lo que sale de otra variable
    // -----------------------------------------------------------------------------------------

    /// `de` entrega lo que guarda. Queda «movido».
    pub fn entregar(&mut self, de: &str, para: &str) -> Hecho<Hallado> {
        let sitio = self.sitio(de)?;
        if !sitio.cortado && self.e.es_copia(&sitio.tipo) {
            return Err(mal!(
                "`{de}` es de tipo `{}`, que es `Copy`: se fotocopia, no se mueve. Usa `copiar`",
                sitio.tipo
            ));
        }
        self.con_valor(&sitio);
        if sitio.en_hueco || sitio.lugar.ajeno() {
            let por = if sitio.en_hueco {
                "está en un hueco de su colección"
            } else {
                "solo se tiene un pase, no la llave"
            };
            let mensaje = format!("no se puede sacar `{de}` de donde está: {por}.");
            self.falla("E0507", &[], mensaje, &sitio.raiz, sitio.pases.clone());
        } else {
            self.acceso(&sitio, Acceso::Entregar);
        }
        self.usa(&sitio.raiz);

        // Lo que hubiera sale con el mismo `id`: así la piel puede deslizar la llave.
        let linea = self.ctx.linea;
        let contenido = if sitio.cortado {
            Contenido::Nada
        } else {
            self.e
                .poner(&sitio.destino, Contenido::Nada, Some(linea))
                .unwrap_or(Contenido::Nada)
        };
        if let Destino::Casillero { casillero } = &sitio.destino
            && let Some(c) = self.e.casillero_mut(casillero)
            && c.estado == EstadoCasillero::Vivo
        {
            c.estado = EstadoCasillero::Movido { linea };
        }
        let frase = match &contenido {
            Contenido::Llave { llave, taquilla } => {
                let numero = self.numero(taquilla);
                self.cambio(&llave.clone(), String::new());
                format!(
                    "La llave de la taquilla {numero:02} pasa de `{de}` a `{para}`. `{de}` ya no se puede usar."
                )
            }
            _ => format!("`{de}` entrega lo que guarda a `{para}`. `{de}` ya no se puede usar."),
        };
        self.cambio(&sitio.raiz, frase);
        self.poner_titular(&contenido, None);
        Ok(Hallado {
            contenido,
            tipo: sitio.tipo,
            contado: true,
        })
    }

    /// Una fotocopia de algo `Copy`.
    pub fn fotocopiar(&mut self, de: &str, para: &str) -> Hecho<Hallado> {
        let sitio = self.sitio(de)?;
        if !sitio.cortado && !self.e.es_copia(&sitio.tipo) {
            return Err(mal!(
                "`{de}` es de tipo `{}`, que no es `Copy`: no se fotocopia. Usa `mover` o `clonar`",
                sitio.tipo
            ));
        }
        self.con_valor(&sitio);
        self.acceso(&sitio, Acceso::Fotocopiar);
        self.usa(&sitio.raiz);
        let original = self.e.contenido(&sitio.destino).cloned();
        let contenido = self.gemelo(&original.unwrap_or(Contenido::Nada), para);
        // El de una bandeja de más abajo no cambia ni se ve: solo se cuenta.
        self.cambio(
            "",
            format!("`{para}` recibe una fotocopia de `{de}`: las dos valen."),
        );
        Ok(Hallado {
            contenido,
            tipo: sitio.tipo,
            contado: true,
        })
    }

    /// `de.clone()`. Si `de` es un pase, se clona lo que mira.
    pub fn clonado(&mut self, de: &str, para: &str) -> Hecho<Hallado> {
        let sitio = self.sitio(de)?;
        let sitio = self.hasta_el_final(sitio)?;
        self.con_valor(&sitio);
        // `clone()` mira el valor con un pase de visita temporal: choca con un pase de obra vivo.
        self.acceso(&sitio, Acceso::Mirar);
        self.usa(&sitio.raiz);
        let original = self.e.contenido(&sitio.destino).cloned();
        let original = original.unwrap_or(Contenido::Nada);
        let contenido = self.gemelo(&original, para);
        let frase = match (&original, &contenido) {
            (Contenido::Llave { taquilla: una, .. }, Contenido::Llave { taquilla: otra, .. }) => {
                format!(
                    "`clone()` encarga una taquilla gemela, la {:02}, con lo mismo que la {:02} y una llave propia para `{para}`. Esto cuesta: hay que copiarlo todo.",
                    self.numero(otra),
                    self.numero(una)
                )
            }
            _ => format!("`{para}` recibe una copia de `{de}`."),
        };
        self.cambio("", frase);
        Ok(Hallado {
            contenido,
            tipo: sitio.tipo,
            contado: true,
        })
    }

    /// Lo mismo con piezas nuevas: taquillas gemelas con su propia llave y pases fotocopiados.
    fn gemelo(&mut self, original: &Contenido, para: &str) -> Contenido {
        match original {
            Contenido::Nada | Contenido::Valor { .. } | Contenido::Rotulo { .. } => {
                original.clone()
            }
            Contenido::Pase { pase } => {
                let Some(mut nuevo) = self.e.pase(pase).cloned() else {
                    return Contenido::Nada;
                };
                nuevo.id = self.e.nuevo_id('p');
                nuevo.desde = self.ctx.linea;
                nuevo.titular = None;
                nuevo.coleccion = None;
                let id = nuevo.id.clone();
                self.nuevo_pase(nuevo);
                Contenido::Pase { pase: id }
            }
            Contenido::Llave { taquilla, .. } => {
                let forma = self.e.taquilla(taquilla).map(|t| t.forma.clone());
                let vacia = FormaTaquilla::Texto {
                    texto: String::new(),
                };
                let llave = self.nueva_taquilla(vacia, para);
                let hueco = |n| format!("{para}[{n}]");
                let forma = match forma {
                    None => return Contenido::Nada,
                    Some(FormaTaquilla::Estante { elementos }) => FormaTaquilla::Estante {
                        elementos: (elementos.iter().enumerate())
                            .map(|(n, c)| self.gemelo(c, &hueco(n)))
                            .collect(),
                    },
                    Some(FormaTaquilla::Guardarropa { perchas }) => FormaTaquilla::Guardarropa {
                        perchas: (perchas.iter().enumerate())
                            .map(|(n, p)| Percha {
                                clave: self.gemelo(&p.clave, &hueco(n)),
                                valor: self.gemelo(&p.valor, &hueco(n)),
                            })
                            .collect(),
                    },
                    Some(texto) => texto,
                };
                self.llenar(&llave, forma);
                llave
            }
            Contenido::Compuesto {
                clase,
                titulo,
                campos,
            } => Contenido::Compuesto {
                clase: *clase,
                titulo: titulo.clone(),
                campos: campos
                    .iter()
                    .map(|c| CampoCompuesto {
                        id: self.e.nuevo_id('f'),
                        contenido: self.gemelo(&c.contenido, &format!("{para}.{}", c.nombre)),
                        ..c.clone()
                    })
                    .collect(),
            },
        }
    }

    // -----------------------------------------------------------------------------------------
    // Pases
    // -----------------------------------------------------------------------------------------

    /// Un pase nuevo sobre un sitio. `para`: quién lo recibe; `None`, si es temporal.
    pub fn dar_pase(
        &mut self,
        prestamo: &Prestamo,
        para: Option<&str>,
        motivo: Option<&str>,
    ) -> Hecho<Hallado> {
        let Prestamo {
            de,
            tipo,
            elemento,
            tramo,
        } = prestamo;
        let (mut sitio, mut hacia) = match elemento {
            None => (self.sitio(de)?, format!("sobre `{de}`")),
            Some(n) => (
                self.sitio(&format!("{de}[{n}]"))?,
                format!("al hueco {n} del estante de `{de}`"),
            ),
        };
        if tramo.is_some() {
            sitio = self.hasta_el_final(sitio)?;
        }
        sitio.escrito.clone_from(de);
        self.con_valor(&sitio);
        if *tipo == TipoPase::Obra {
            self.permiso_de_obra(&sitio, "no da pases de obra");
        }
        self.acceso(&sitio, Acceso::Prestar(*tipo));
        self.usa(&sitio.raiz);
        if let Some((desde, hasta)) = tramo {
            let (destino, trozo) = self.tramo(&sitio.destino, *desde, *hasta, de)?;
            sitio.destino = destino;
            sitio.tipo = match sitio.tipo.as_str() {
                "String" | "str" | "&str" => "str".into(),
                coleccion => format!("[{}]", tipos::elemento(coleccion)),
            };
            hacia = format!("sobre un trozo de `{de}`, {trozo}");
        }

        let id = self.e.nuevo_id('p');
        let mut deudas = vec![Deuda {
            orden: self.e.contador,
            saltos: 0,
            lugar: sitio.lugar.clone(),
            linea: self.ctx.linea,
            tipo: *tipo,
        }];
        // Un pase sacado de otro pase también mantiene en pie los préstamos de aquel.
        for otro in &sitio.pases {
            deudas.extend(self.deudas_de(otro));
        }
        self.nuevo_pase(Pase {
            id: id.clone(),
            tipo: *tipo,
            sobre: sitio.destino,
            titular: None,
            desde: self.ctx.linea,
            ultimo_uso: self.ctx.linea,
            paso_final: self.ctx.paso,
            vivo: true,
            motivo: motivo.map(String::from),
            hilo: None,
            deudas,
            usos: Vec::new(),
            coleccion: None,
            roto: sitio.cortado,
        });
        let nombre = clase(*tipo);
        let frase = match para {
            Some(para) => format!(
                "`{para}` recibe un pase {nombre} {hacia}. Su cinta de tiempo empieza aquí."
            ),
            None => {
                let motivo = motivo.map(|m| format!(" ({m})")).unwrap_or_default();
                format!("Se pide un pase {nombre} temporal {hacia}{motivo}.")
            }
        };
        self.cambio(&id, frase);
        let signo = match tipo {
            TipoPase::Visita => "&",
            TipoPase::Obra => "&mut ",
        };
        Ok(Hallado {
            contenido: Contenido::Pase { pase: id },
            tipo: format!("{signo}{}", sitio.tipo),
            contado: true,
        })
    }

    /// Un trozo de un texto o de un estante, y cómo se escribe.
    fn tramo(
        &self,
        sitio: &Destino,
        desde: usize,
        hasta: usize,
        de: &str,
    ) -> Hecho<(Destino, String)> {
        let (taquilla, mas, tope) = match (sitio, self.e.contenido(sitio)) {
            (_, Some(Contenido::Rotulo { rotulo })) | (Destino::Rotulo { rotulo }, _) => {
                let texto = self.e.rotulos.iter().find(|r| r.id == *rotulo);
                let trozo = texto.and_then(|r| r.texto.get(desde..hasta));
                let destino = Destino::Rotulo {
                    rotulo: rotulo.clone(),
                };
                return match trozo {
                    Some(trozo) => Ok((destino, format!("«{trozo}»"))),
                    None => Err(sin_tramo(de, desde, hasta)),
                };
            }
            (_, Some(Contenido::Llave { taquilla, .. })) => (taquilla, 0, usize::MAX),
            (
                Destino::Tramo {
                    taquilla,
                    desde,
                    hasta,
                },
                _,
            ) => (taquilla, *desde, *hasta),
            _ => {
                return Err(mal!(
                    "`{de}` no es un texto ni un estante: `tramo` no vale aquí"
                ));
            }
        };
        let (desde, hasta) = (mas + desde, mas + hasta);
        let forma = self.e.taquilla(taquilla).map(|t| &t.forma);
        let trozo = match forma {
            Some(FormaTaquilla::Texto { texto }) => {
                texto.get(desde..hasta).map(|t| format!("«{t}»"))
            }
            Some(FormaTaquilla::Estante { elementos }) => elementos.get(desde..hasta).map(|e| {
                let e: Vec<String> = e.iter().map(|c| self.e.escrito(c)).collect();
                format!("[{}]", e.join(", "))
            }),
            _ => None,
        };
        match trozo {
            Some(trozo) if hasta <= tope => Ok((
                Destino::Tramo {
                    taquilla: taquilla.clone(),
                    desde,
                    hasta,
                },
                trozo,
            )),
            _ => Err(sin_tramo(de, desde, hasta)),
        }
    }

    /// Las deudas que hereda quien sale del pase `id`.
    pub fn deudas_de(&self, id: &str) -> Vec<Deuda> {
        let deudas = self.e.pase(id).into_iter().flat_map(|p| &p.deudas);
        deudas
            .map(|d| Deuda {
                saltos: d.saltos + 1,
                ..d.clone()
            })
            .collect()
    }

    /// Apunta un pase en la escena, con los usos que tendrá si ya se saben.
    fn nuevo_pase(&mut self, mut pase: Pase) {
        pase.usos = self.ctx.usos(&pase.id).to_vec();
        self.medir_vida(&mut pase);
        self.e.pases.push(pase);
    }

    /// La cinta de un pase: hasta qué línea y qué paso llega, visto desde la bandeja de arriba.
    pub fn medir_vida(&self, pase: &mut Pase) {
        let bandeja = self.e.bandejas.len().saturating_sub(1);
        pase.ultimo_uso = pase.desde;
        pase.paso_final = self.ctx.paso;
        for uso in &pase.usos {
            pase.ultimo_uso = pase.ultimo_uso.max(uso.linea(bandeja));
            pase.paso_final = pase.paso_final.max(uso.paso);
        }
    }

    /// Los pases de `contenido` (también los de sus taquillas) pasan a ser del casillero `titular`.
    pub fn poner_titular(&mut self, contenido: &Contenido, titular: Option<&str>) {
        let mut guardados = Vec::new();
        self.pases_guardados(contenido, &mut guardados);
        for id in guardados {
            if let Some(p) = self.e.pases.iter_mut().find(|p| p.id == id) {
                p.titular = titular.map(String::from);
            }
        }
    }

    /// Los pases que guarda `contenido` y las taquillas que abre, sin seguir más allá.
    pub fn pases_guardados(&self, contenido: &Contenido, ids: &mut Vec<Id>) {
        ids.extend(contenido.pases().into_iter().cloned());
        for taquilla in contenido.taquillas() {
            for dentro in (self.e.taquilla(taquilla).into_iter()).flat_map(|t| t.forma.dentro()) {
                self.pases_guardados(dentro, ids);
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // Vaciar y contar
    // -----------------------------------------------------------------------------------------

    /// Vacía todo lo de `contenido`, en el orden de Rust: primero lo de dentro, en su orden.
    pub fn vaciar(&mut self, contenido: &Contenido) {
        let taquillas: Vec<Id> = contenido.taquillas().into_iter().cloned().collect();
        for id in taquillas {
            let Some(t) = self
                .e
                .taquilla(&id)
                .filter(|t| t.estado == EstadoTaquilla::Ocupada)
            else {
                continue;
            };
            let numero = t.numero;
            let dentro: Vec<Contenido> = t.forma.dentro().into_iter().cloned().collect();
            for c in &dentro {
                self.vaciar(c);
            }
            let linea = self.ctx.linea;
            if let Some(t) = self.e.taquilla_mut(&id) {
                t.estado = EstadoTaquilla::Vaciada { linea };
            }
            self.cambio(&id, format!("La taquilla {numero:02} se vacía."));
        }
    }

    /// El número pintado en una taquilla. Es el que se dice en las frases: el `id` no lo ve nadie.
    pub fn numero(&self, taquilla: &str) -> u16 {
        self.e.taquilla(taquilla).map_or(0, |t| t.numero)
    }

    /// ««lingotes», 8 de 8 bytes» o «un estante con [100, 250], 2 de 2 huecos». Sin capacidad
    /// comprobada por una sonda, «capacidad: suficiente».
    pub fn describir_taquilla(&self, id: &str) -> String {
        let Some(t) = self.e.taquilla(id) else {
            return String::new();
        };
        let (que, [una, varias]) = match &t.forma {
            FormaTaquilla::Texto { texto } => (format!("«{texto}»"), ["byte", "bytes"]),
            FormaTaquilla::Estante { .. } => (
                format!("un estante con {}", self.e.forma_escrita(&t.forma)),
                ["hueco", "huecos"],
            ),
            FormaTaquilla::Guardarropa { .. } => (
                format!("un guardarropa con {}", self.e.forma_escrita(&t.forma)),
                ["percha", "perchas"],
            ),
        };
        match t.capacidad {
            Some(1) => format!("{que}, {} de 1 {una}", t.ocupado),
            Some(c) => format!("{que}, {} de {c} {varias}", t.ocupado),
            None => {
                let unidad = if t.ocupado == 1 { una } else { varias };
                format!("{que}, {} {unidad} (capacidad: suficiente)", t.ocupado)
            }
        }
    }
}

fn sin_tramo(de: &str, desde: usize, hasta: usize) -> Mal {
    mal!(
        "`{de}` no se puede cortar de {desde} a {hasta}: se sale o parte una letra por la mitad. Si ahí el programa entra en pánico, usa `panico`"
    )
}

/// `segundos: u32` → `Some("segundos")` y `u32`; `u32` → `None` y `u32`.
fn tipo_del_dato(dato: &str) -> (Option<&str>, &str) {
    match dato.partido(": ") {
        Some((nombre, tipo)) => (Some(nombre.trim()), tipo.trim()),
        None => (None, dato),
    }
}

/// `[a, b]` → `("0", a), ("1", b)`: los nombres de los campos de una tupla.
fn numerados(valores: &[Valor]) -> Vec<(String, &Valor)> {
    valores
        .iter()
        .enumerate()
        .map(|(n, v)| (n.to_string(), v))
        .collect()
}

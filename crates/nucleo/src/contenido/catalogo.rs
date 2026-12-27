//! El catálogo: el índice comprobado y los distritos que se han ido cargando.
//!
//! Todo lo que entra se comprueba al entrar, y así el resto del núcleo no tiene que volver a
//! mirarlo. No se guarda con la partida.
//!
//! **Rust que se ve aquí:** los campos son privados, y la única manera de llenarlos es pasar por
//! las comprobaciones (parada 9). Buscar presta un `Option<&Reto>`: el reto sigue siendo del
//! catálogo y puede no estar (paradas 6 y 8).

use crate::mapa::{Conjunto, Mapa};

use json::Leer;

use super::coleccion::Coleccionables;
use super::escena::Escena;
use super::escribano::FichaError;
use super::indice::*;
use super::plan::PlanDelJefe;
use super::reto::{CodigoMarcado, Conocida, Cuerpo, Dictamen, ErrorRustc, Nivel, Personaje};
use super::reto::{Plataforma, Reto, RetoId, Salida};
use crate::error::ErrorNucleo;

/// Todo el contenido que el núcleo conoce.
///
/// Se crea con el índice y va recibiendo distritos con [`cargar`](Catalogo::cargar). Sus campos son
/// privados porque un catálogo siempre está comprobado: el resto del núcleo da por hecho que cada
/// caja tiene sus ruedas y que cada variante de un distrito cargado existe.
#[derive(Debug, Clone)]
pub struct Catalogo {
    indice: Indice,
    retos: Mapa<RetoId, Reto>,
    malentendidos: Mapa<String, Malentendido>,
    /// Lo que se sabe de cada código de error.
    escribano: Mapa<String, FichaError>,
    /// El plan del Jefe de cada distrito, por su `id`.
    planes: Mapa<String, PlanDelJefe>,
    /// Las escenas, en el orden de la historia, con la parada en la que pasan. Son unas decenas: se
    /// buscan de una en una.
    escenas: Vec<(Parada, Escena)>,
    /// Las rutas de los archivos ya cargados.
    cargados: Conjunto<String>,
    coleccion: Coleccionables,
}

impl Catalogo {
    /// Las ruedas que caben en una caja: el componente que las dibuja admite 10 (canon d.2).
    pub(crate) const MAX_RUEDAS: usize = 10;

    /// Un catálogo sin ningún distrito cargado. Es un error si el índice no cuadra.
    pub fn nuevo(indice: Indice) -> Result<Catalogo, ErrorNucleo> {
        comprobar_indice(&indice).map_err(ErrorNucleo::ContenidoInvalido)?;
        Ok(Catalogo {
            indice,
            retos: Mapa::new(),
            malentendidos: Mapa::new(),
            escribano: Mapa::new(),
            planes: Mapa::new(),
            escenas: Vec::new(),
            cargados: Conjunto::new(),
            coleccion: Coleccionables::default(),
        })
    }

    /// Lee `indice.json`.
    pub fn desde_json(json: &str) -> Result<Catalogo, ErrorNucleo> {
        Catalogo::nuevo(leer(json)?)
    }

    /// Lee el JSON de un distrito y lo añade. Devuelve sus láminas: el núcleo no las usa.
    pub fn cargar_json<L: Leer>(&mut self, json: &str) -> Result<L, ErrorNucleo> {
        self.cargar(leer(json)?)
    }

    /// Añade los retos de un distrito. O entra el archivo entero o no cambia nada. Cargar dos veces
    /// el mismo no es un error: los retos ya estaban.
    pub fn cargar<L>(&mut self, archivo: ArchivoDistrito<L>) -> Result<L, ErrorNucleo> {
        let (ruta, parada) = self
            .comprobar_archivo(&archivo)
            .map_err(ErrorNucleo::ContenidoInvalido)?;
        if self.cargados.insert(ruta) {
            self.retos
                .extend(archivo.retos.into_iter().map(|r| (r.id.clone(), r)));
            self.malentendidos
                .extend(archivo.malentendidos.into_iter().map(|m| (m.id.clone(), m)));
            // Un mismo error sale en varios distritos: la ficha es la misma.
            self.escribano
                .extend(archivo.escribano.into_iter().map(|f| (f.codigo.clone(), f)));
            self.planes
                .extend(archivo.plan.map(|plan| (archivo.distrito, plan)));
            for escena in archivo.escenas {
                let suyo = self.orden_de(&escena);
                let otras = self.escenas.iter();
                let sitio = otras.filter(|(_, e)| self.orden_de(e) < suyo).count();
                self.escenas.insert(sitio, (parada, escena));
            }
        }
        Ok(archivo.laminas)
    }

    /// Lo que decide el orden de las escenas de una parada: su momento, su caja y, si empatan, su `id`.
    fn orden_de<'a>(&self, escena: &'a Escena) -> (u8, Option<usize>, &'a str) {
        let caja = escena.cuando.caja();
        let caja = caja.and_then(|id| self.cajas().iter().position(|c| c.id == *id));
        (escena.cuando.orden(), caja, &escena.id)
    }

    /// Comprueba un archivo de distrito y dice cuál del índice es y de qué parada.
    fn comprobar_archivo<L>(
        &self,
        archivo: &ArchivoDistrito<L>,
    ) -> Result<(String, Parada), String> {
        comprobar_version(archivo.version)?;
        let distrito = self
            .indice
            .distritos
            .iter()
            .find(|d| d.id == archivo.distrito)
            .ok_or_else(|| format!("el distrito {} no está en el índice", archivo.distrito))?;
        let ruta = &distrito
            .archivos
            .iter()
            .find(|a| a.sala == archivo.sala)
            .ok_or_else(|| format!("el índice no espera ese archivo de {}", distrito.id))?
            .ruta;

        let es_nuevo = !self.cargados.contains(ruta);
        // El plan del Archivo Municipal pregunta también lo de la segunda sala, y cada archivo se basta solo: esos
        // retos van en los dos, iguales. Igual con lo que la caja blindada comparte con las demás.
        let con_otro_archivo = distrito
            .archivos
            .iter()
            .any(|a| self.cargados.contains(&a.ruta));
        let mut ids = Conjunto::new();
        for reto in &archivo.retos {
            let id = &reto.id;
            let ya_estaba = es_nuevo
                && self
                    .retos
                    .get(id)
                    .is_some_and(|otro| !con_otro_archivo || otro != reto);
            if !ids.insert(id) || ya_estaba {
                return Err(format!("el reto {} está repetido", id.0));
            }
            if reto.codigo.as_ref().is_some_and(|c| !c.es_valido()) {
                return Err(format!("el reto {} tiene una marca fuera del código", id.0));
            }
        }
        // Las preguntas del plan se responden sin más descargas.
        let mut preguntas = archivo.plan.iter().flat_map(|p| p.preguntas());
        if let Some(falta) = preguntas.find(|id| !ids.contains(id)) {
            return Err(format!(
                "el plan de {} pregunta el reto {}, que no existe",
                distrito.id, falta.0
            ));
        }
        let mut escenas = Conjunto::new();
        for escena in &archivo.escenas {
            let ya_estaba = es_nuevo && self.escena(&escena.id).is_some();
            if !escenas.insert(&escena.id) || ya_estaba {
                return Err(format!("la escena {} está repetida", escena.id));
            }
            if let Some(falta) = escena.preguntas().find(|id| !ids.contains(id)) {
                return Err(format!(
                    "la escena {} pregunta el reto {}, que no existe",
                    escena.id, falta.0
                ));
            }
            // Si su caja no fuera de aquí, no saldría nunca.
            if let Some(caja) = escena.cuando.caja()
                && self.caja(caja).map(|c| c.parada) != Some(distrito.parada)
            {
                return Err(format!(
                    "la escena {} espera a la caja {}, que no está en {}",
                    escena.id, caja.0, distrito.id
                ));
            }
        }
        // Lo que usan sus cajas tiene que venir aquí: si no, una rueda se quedaría sin pregunta.
        let suyas =
            |c: &&Caja| c.parada == distrito.parada && c.archivo() == archivo.sala.as_deref();
        for caja in self.indice.cajas.iter().filter(suyas) {
            let de_ranuras = caja.ranuras.iter().flat_map(|r| &r.variantes);
            if let Some(falta) = de_ranuras
                .chain(&caja.montaje)
                .chain(&caja.reto)
                .find(|id| !ids.contains(id))
            {
                return Err(format!(
                    "la caja {} usa el reto {}, que no existe",
                    caja.id.0, falta.0
                ));
            }
        }
        Ok((ruta.clone(), distrito.parada))
    }

    /// El archivo que hay que cargar antes de jugar una caja, si falta. La taquilla no necesita
    /// ninguno.
    pub fn por_cargar(&self, caja: &Caja) -> Option<&str> {
        if caja.ranuras.is_empty() {
            return None;
        }
        let distrito = self.distrito(caja.parada)?;
        let mut archivos = distrito.archivos.iter();
        let archivo = archivos.find(|a| a.sala.as_deref() == caja.archivo())?;
        (!self.cargados.contains(&archivo.ruta)).then_some(&archivo.ruta)
    }

    pub fn indice(&self) -> &Indice {
        &self.indice
    }

    /// Las cajas de todas las paradas, en el orden en que se juegan.
    pub fn cajas(&self) -> &[Caja] {
        &self.indice.cajas
    }

    pub fn caja(&self, id: &CajaId) -> Option<&Caja> {
        self.indice.cajas.iter().find(|c| &c.id == id)
    }

    pub fn distrito(&self, parada: Parada) -> Option<&Distrito> {
        self.indice.distritos.iter().find(|d| d.parada == parada)
    }

    /// Un reto, si su distrito está cargado.
    pub fn reto(&self, id: &RetoId) -> Option<&Reto> {
        self.retos.get(id)
    }

    /// Una idea equivocada, si está en algún distrito cargado.
    pub fn malentendido(&self, id: &str) -> Option<&Malentendido> {
        self.malentendidos.get(id)
    }

    /// Qué significa un código de error, si sale en algún distrito cargado.
    pub fn ficha_de_error(&self, codigo: &str) -> Option<&FichaError> {
        self.escribano.get(codigo)
    }

    /// El plan del Jefe de un distrito (`"05-el-puerto"`), si está cargado y tiene.
    pub fn plan_del_jefe(&self, distrito: &str) -> Option<&PlanDelJefe> {
        self.planes.get(distrito)
    }

    /// Una escena, si su distrito está cargado.
    pub fn escena(&self, id: &str) -> Option<&Escena> {
        self.escena_y_parada(id).map(|(_, escena)| escena)
    }

    /// La misma, con la parada en la que pasa.
    pub(crate) fn escena_y_parada(&self, id: &str) -> Option<(Parada, &Escena)> {
        let mut todas = self.escenas.iter();
        let (parada, escena) = todas.find(|(_, escena)| escena.id == id)?;
        Some((*parada, escena))
    }

    /// Las escenas cargadas de una parada, en el orden en que se cuentan.
    pub fn escenas_de(&self, parada: Parada) -> impl Iterator<Item = &Escena> {
        let suyas = self.escenas.iter().filter(move |(p, _)| *p == parada);
        suyas.map(|(_, escena)| escena)
    }

    /// Lee `coleccion.json`: las insignias, los cosméticos y el glosario.
    pub fn cargar_coleccion(&mut self, json: &str) -> Result<(), ErrorNucleo> {
        let coleccion: Coleccionables = leer(json)?;
        comprobar_version(coleccion.version).map_err(ErrorNucleo::ContenidoInvalido)?;
        self.coleccion = coleccion;
        Ok(())
    }

    /// Vacía hasta que se llama a [`cargar_coleccion`](Catalogo::cargar_coleccion).
    pub fn coleccion(&self) -> &Coleccionables {
        &self.coleccion
    }

    pub fn concepto(&self, id: &ConceptoId) -> Option<&Concepto> {
        self.indice.conceptos.iter().find(|c| c.id == *id)
    }

    /// Las ranuras en las que se practica una llave, en todo el juego y con su caja. Las cajas del
    /// distrito no están: sus pasos no se entienden sueltos.
    pub(crate) fn ranuras_de(&self, llave: &ConceptoId) -> impl Iterator<Item = (&Caja, &Ranura)> {
        self.cajas()
            .iter()
            .filter(|c| !matches!(c.clase, ClaseCaja::Sala | ClaseCaja::Distrito))
            .flat_map(|caja| caja.ranuras.iter().map(move |ranura| (caja, ranura)))
            .filter(move |(_, ranura)| ranura.concepto == *llave)
    }

    /// ¿Hay ruedas sueltas de esa llave? Algunas solo salen como secundarias.
    pub(crate) fn se_practica(&self, llave: &ConceptoId) -> bool {
        self.ranuras_de(llave).next().is_some()
    }

    /// Los retos con los que se repasa una llave: los de la primera parada que la practica. Así, lo
    /// que sale no depende de qué otros distritos estén cargados.
    pub(crate) fn retos_de(&self, llave: &ConceptoId) -> Result<Vec<&Reto>, ErrorNucleo> {
        let primera = self.ranuras_de(llave).next().map(|(caja, _)| caja.parada);
        let mut retos = Vec::new();
        for (caja, ranura) in self
            .ranuras_de(llave)
            .filter(|(caja, _)| Some(caja.parada) == primera)
        {
            if let Some(archivo) = self.por_cargar(caja) {
                return Err(ErrorNucleo::SinCargar {
                    archivo: archivo.to_string(),
                });
            }
            let suyos = ranura.variantes.iter().filter_map(|id| self.reto(id));
            retos.extend(suyos.filter(|reto| reto.cuerpo.se_corrige()));
        }
        Ok(retos)
    }

    /// La parada en la que se aprende una llave.
    pub(crate) fn parada_de(&self, llave: &ConceptoId) -> Option<Parada> {
        match self.concepto(llave) {
            Some(concepto) => Some(concepto.parada),
            None => self.ranuras_de(llave).next().map(|(caja, _)| caja.parada),
        }
    }

    /// Las llaves que se aprenden en una parada, en el orden del contenido.
    pub(crate) fn llaves_de(&self, parada: Parada) -> Vec<&ConceptoId> {
        let mut llaves: Vec<&ConceptoId> = self
            .indice
            .conceptos
            .iter()
            .filter(|c| c.parada == parada)
            .map(|c| &c.id)
            .collect();
        for caja in self.cajas().iter().filter(|c| c.parada == parada) {
            for ranura in &caja.ranuras {
                if !llaves.contains(&&ranura.concepto)
                    && self.parada_de(&ranura.concepto) == Some(parada)
                {
                    llaves.push(&ranura.concepto);
                }
            }
        }
        llaves
    }

    /// El catálogo de ejemplo del *spike* S1: una caja con dos retos «¿Compila?» ya verificados con
    /// `rustc`. Lo usan la página de pruebas `/dev/director` y el motor cuando arranca sin índice.
    pub fn de_ejemplo() -> Catalogo {
        let concepto = || ConceptoId("C06.3".into());
        let mal = |comentario: &str| Some(comentario.to_string());
        let reto =
            |id: &str, titulo: &str, codigo: &str, dictamen, pasos, explicacion: &str| Reto {
                id: RetoId(id.into()),
                titulo: titulo.into(),
                nivel: Nivel::N1,
                conceptos: vec![concepto()],
                plataformas: vec![Plataforma::Web, Plataforma::Escritorio],
                revision: 1,
                personaje: Personaje::Jefe,
                etiquetas: Vec::new(),
                enunciado: "¿Compila este programa?".into(),
                enunciado_facil: None,
                codigo: Some(CodigoMarcado {
                    texto: codigo.into(),
                    marcas: Vec::new(),
                }),
                archivos: Vec::new(),
                ensayo: None,
                dictamen: Some(dictamen),
                avisos: Vec::new(),
                pistas: Vec::new(),
                porque: Vec::new(),
                explicacion: explicacion.into(),
                explicacion_facil: None,
                libro: "4.2".into(),
                guion: None,
                cuerpo: segundo_paso(pasos),
            };
        let retos = vec![
            reto(
                "R06.51",
                "Dos pases de obra sobre el mismo plano",
                "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let pase_a = &mut plano;\n    let pase_b = &mut plano;\n    pase_a.push_str(\", torre norte\");\n    pase_b.push_str(\", torre sur\");\n    println!(\"{plano}\");\n}\n",
                Dictamen::NoCompila {
                    errores: vec![ErrorRustc {
                        codigo: "E0499".into(),
                        linea: 4,
                        texto: String::new(),
                        partes: Vec::new(),
                    }],
                },
                [
                    [
                        (
                            "Hay dos pases de obra (`&mut`) a la vez sobre el mismo plano",
                            None,
                        ),
                        (
                            "`push_str` no se puede usar a través de una referencia",
                            mal("Sí se puede: con `&mut` se cambia el contenido."),
                        ),
                        (
                            "`plano` tendría que dejar de ser `mut`",
                            mal("Al revés: sin `mut` no se podría pedir ningún pase de obra."),
                        ),
                    ],
                    [
                        (
                            "planta baja, torre norte, torre sur\n",
                            mal("Sería así si `pase_a` hubiera terminado antes de crear `pase_b`."),
                        ),
                        (
                            "planta baja, torre sur\n",
                            mal("Un pase de obra no trabaja sobre una copia: cambia el original."),
                        ),
                        (
                            "planta baja\n",
                            mal("Lo que se cambia con un pase de obra se queda cambiado."),
                        ),
                    ],
                ],
                "Un pase de obra (`&mut`) deja cambiar el contenido, y solo puede haber uno vivo a la vez. `pase_b` nace en la línea 4, cuando `pase_a` todavía se usa en la 5. El Escribano lo para con E0499.",
            ),
            reto(
                "R06.1",
                "Muchos pases de visita a la vez",
                "fn main() {\n    let mut plano = String::from(\"planta baja\");\n    let vistazo_a = &plano;\n    let vistazo_b = &plano;\n    println!(\"{vistazo_a} y {vistazo_b}\");\n    plano.push_str(\", zona este\");\n    println!(\"{plano}\");\n}\n",
                Dictamen::Compila {
                    salida: "planta baja y planta baja\nplanta baja, zona este\n".into(),
                },
                [
                    [
                        (
                            "No puede haber dos pases de visita (`&`) a la vez",
                            mal("Puede haber todos los que hagan falta: solo miran."),
                        ),
                        (
                            "`plano` cambia mientras `vistazo_a` y `vistazo_b` siguen vivos",
                            mal("Ya no lo están: se usan por última vez en la línea 5."),
                        ),
                        (
                            "Faltaría escribir `&mut plano` antes de `push_str`",
                            mal("`push_str` lo pide solo, porque `plano` es `mut`."),
                        ),
                    ],
                    [
                        ("planta baja y planta baja\nplanta baja, zona este\n", None),
                        (
                            "planta baja y planta baja\nplanta baja\n",
                            mal("`push_str` cambia el plano de verdad, no una copia."),
                        ),
                        (
                            "planta baja, zona este y planta baja, zona este\nplanta baja, zona este\n",
                            mal(
                                "Los vistazos se imprimen antes de que `push_str` cambie el plano.",
                            ),
                        ),
                    ],
                ],
                "Puede haber muchos pases de visita (`&`) a la vez. Los dos se usan por última vez en la línea 5, así que en la 6 ya no queda ninguno vivo y `push_str` puede pedir uno de obra.",
            ),
        ];
        let ranuras = retos
            .iter()
            .map(|reto| Ranura {
                concepto: concepto(),
                nivel: reto.nivel,
                variantes: vec![reto.id.clone()],
            })
            .collect();
        let parada = Parada::Numero(0);
        let indice = Indice {
            version: VERSION_CONTENIDO,
            distritos: vec![Distrito {
                id: "00-ejemplo".into(),
                parada,
                nombre: "El distrito de ejemplo".into(),
                publicado: true,
                pestillo: None,
                insignia: None,
                tras: Vec::new(),
                archivos: vec![ArchivoIndice {
                    ruta: "ejemplo".into(),
                    sala: None,
                }],
            }],
            cajas: vec![Caja {
                id: CajaId("00-ejemplo/hucha".into()),
                parada,
                sala: None,
                nombre: "La hucha de ejemplo".into(),
                clase: ClaseCaja::Hucha,
                ranuras,
                intercaladas: 0,
                montaje: None,
                reto: None,
            }],
            conceptos: Vec::new(),
            libro: Vec::new(),
            rarezas: Vec::new(),
            coleccion: None,
            renombres: Renombres::default(),
        };
        let mut catalogo = Catalogo::nuevo(indice).expect("el índice de ejemplo es correcto");
        let archivo = ArchivoDistrito::<()> {
            version: VERSION_CONTENIDO,
            distrito: "00-ejemplo".into(),
            sala: None,
            retos,
            malentendidos: Vec::new(),
            escribano: Vec::new(),
            plan: None,
            escenas: Vec::new(),
            laminas: (),
        };
        catalogo
            .cargar(archivo)
            .expect("el distrito de ejemplo es correcto");
        catalogo
    }
}

/// Lo que se ofrece en los dos retos de ejemplo: los motivos y las salidas. La que no lleva
/// comentario es la correcta.
fn segundo_paso([motivos, salidas]: [[(&str, Option<String>); 3]; 2]) -> Cuerpo {
    fn conocida<T>(valor: T, comentario: Option<String>) -> Conocida<T> {
        Conocida {
            valor,
            correcta: comentario.is_none(),
            comentario,
            malentendido: None,
            dictamen: None,
        }
    }
    Cuerpo::Compila {
        pide_linea: false,
        motivos: motivos
            .into_iter()
            .map(|(texto, comentario)| conocida(texto.to_string(), comentario))
            .collect(),
        salidas: salidas
            .into_iter()
            .map(|(texto, comentario)| {
                let salida = Salida {
                    texto: texto.into(),
                    panico: false,
                };
                conocida(salida, comentario)
            })
            .collect(),
    }
}

fn leer<T: Leer>(json: &str) -> Result<T, ErrorNucleo> {
    json::leer(json).map_err(|e| ErrorNucleo::ContenidoInvalido(e.to_string()))
}

fn comprobar_version(version: u32) -> Result<(), String> {
    match version {
        VERSION_CONTENIDO => Ok(()),
        _ => Err(format!(
            "es de la versión {version} y este núcleo lee la {VERSION_CONTENIDO}"
        )),
    }
}

/// Lo que el resto del núcleo da por hecho del índice. Si algo falla, dice qué y dónde.
fn comprobar_indice(indice: &Indice) -> Result<(), String> {
    comprobar_version(indice.version)?;
    let mut paradas = Conjunto::new();
    let mut ids_distritos = Conjunto::new();
    for distrito in &indice.distritos {
        if !paradas.insert(distrito.parada) || !ids_distritos.insert(&distrito.id) {
            return Err(format!("el distrito {} está repetido", distrito.id));
        }
    }
    if let Some(distrito) = indice
        .distritos
        .iter()
        .find(|d| d.tras.iter().any(|p| !paradas.contains(p)))
    {
        return Err(format!(
            "{} va detrás de una parada que no existe",
            distrito.id
        ));
    }

    let mut ids_cajas = Conjunto::new();
    let mut usados = Conjunto::new();
    for caja in &indice.cajas {
        let id = &caja.id.0;
        if !ids_cajas.insert(id) {
            return Err(format!("la caja {id} está repetida"));
        }
        let Some(distrito) = indice.distritos.iter().find(|d| d.parada == caja.parada) else {
            return Err(format!("la caja {id} está en una parada que no existe"));
        };
        let ruedas = caja.ranuras.len();
        if caja.clase == ClaseCaja::Taquilla {
            if ruedas > 0 {
                return Err(format!("la caja {id} es una taquilla y no lleva ranuras"));
            }
            continue;
        }
        if !(1..=Catalogo::MAX_RUEDAS).contains(&ruedas) {
            return Err(format!(
                "la caja {id} tiene {ruedas} ranuras y tiene que tener de 1 a {}",
                Catalogo::MAX_RUEDAS
            ));
        }
        if !distrito.archivos.iter().any(|a| a.sala == caja.sala) {
            return Err(format!("no hay ningún archivo con los retos de {id}"));
        }
        for ranura in &caja.ranuras {
            if ranura.variantes.is_empty() {
                return Err(format!("la caja {id} tiene una ranura sin variantes"));
            }
            // Un reto aparece en una sola ranura de todo el juego (plan 6.6.4).
            if let Some(reto) = ranura.variantes.iter().find(|r| !usados.insert(*r)) {
                return Err(format!("el reto {} está en dos ranuras", reto.0));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::super::{BloqueEscena, CuandoEscena};
    use super::*;

    fn hucha() -> CajaId {
        CajaId("00-ejemplo/hucha".into())
    }

    fn escena(id: &str, cuando: CuandoEscena) -> Escena {
        Escena {
            id: id.into(),
            titulo: "Una escena".into(),
            cuando,
            bloques: vec![BloqueEscena::Acotacion {
                texto: "No pasa nada.".into(),
            }],
        }
    }

    /// El índice y el distrito del catálogo de ejemplo, por separado.
    fn piezas() -> (Indice, ArchivoDistrito<String>) {
        let ejemplo = Catalogo::de_ejemplo();
        let archivo = ArchivoDistrito {
            version: VERSION_CONTENIDO,
            distrito: "00-ejemplo".into(),
            sala: None,
            retos: ejemplo.retos.into_iter().map(|(_, r)| r).collect(),
            malentendidos: Vec::new(),
            escribano: Vec::new(),
            plan: None,
            escenas: vec![
                escena("brindis", CuandoEscena::AlTerminar),
                escena("aviso", CuandoEscena::AntesDe { caja: hucha() }),
            ],
            laminas: "un guion".to_string(),
        };
        (ejemplo.indice, archivo)
    }

    /// Los mete por el JSON, que es por donde llegan de verdad.
    fn por_json(
        indice: &Indice,
        archivo: &ArchivoDistrito<String>,
    ) -> Result<(Catalogo, String), ErrorNucleo> {
        let mut catalogo = Catalogo::desde_json(&serde_json::to_string(indice).unwrap())?;
        let laminas = catalogo.cargar_json(&serde_json::to_string(archivo).unwrap())?;
        Ok((catalogo, laminas))
    }

    #[test]
    fn el_contenido_va_y_vuelve_en_json() {
        let (indice, archivo) = piezas();
        let (catalogo, laminas) = por_json(&indice, &archivo).unwrap();
        assert_eq!(catalogo.indice, indice);
        assert_eq!(
            catalogo
                .retos
                .into_iter()
                .map(|(_, r)| r)
                .collect::<Vec<_>>(),
            archivo.retos
        );
        assert_eq!(laminas, "un guion");
    }

    #[test]
    fn el_catalogo_dice_que_archivo_falta() {
        let (indice, archivo) = piezas();
        let mut catalogo = Catalogo::nuevo(indice).unwrap();
        let caja = catalogo.cajas()[0].clone();
        assert_eq!(catalogo.por_cargar(&caja), Some("ejemplo"));
        assert!(catalogo.reto(&archivo.retos[0].id).is_none());

        catalogo.cargar(archivo.clone()).unwrap();
        assert_eq!(catalogo.por_cargar(&caja), None);
        assert!(catalogo.reto(&archivo.retos[0].id).is_some());
        // Otra vez el mismo: no pasa nada.
        catalogo.cargar(archivo).unwrap();
        assert_eq!(catalogo.retos.len(), 2);
    }

    /// El plan del Archivo Municipal va con la primera sala y pregunta también lo de la segunda.
    #[test]
    fn un_reto_va_en_las_dos_salas_si_es_el_mismo() {
        let (mut indice, segunda) = piezas();
        let sala = |s: &str| ArchivoIndice {
            ruta: s.into(),
            sala: Some(s.into()),
        };
        indice.distritos[0].archivos = vec![sala("p06a"), sala("p06b")];
        indice.cajas[0].sala = Some("p06b".into());
        let segunda = ArchivoDistrito {
            sala: Some("p06b".into()),
            ..segunda
        };
        let primera = ArchivoDistrito {
            sala: Some("p06a".into()),
            retos: vec![segunda.retos[0].clone()],
            escenas: Vec::new(),
            plan: None,
            ..segunda.clone()
        };
        let mut catalogo = Catalogo::nuevo(indice.clone()).unwrap();
        catalogo.cargar(primera.clone()).unwrap();
        catalogo.cargar(segunda.clone()).unwrap();
        assert_eq!(catalogo.retos.len(), 2);

        // Con otro texto sería otro reto con el mismo nombre.
        let mut distinta = primera;
        distinta.retos[0].titulo.push('.');
        let mut catalogo = Catalogo::nuevo(indice).unwrap();
        catalogo.cargar(segunda).unwrap();
        let queja = catalogo.cargar(distinta).unwrap_err().to_string();
        assert!(queja.contains("está repetido"), "{queja}");
    }

    #[test]
    fn las_escenas_se_buscan_por_su_id_y_por_su_parada() {
        let (indice, archivo) = piezas();
        let parada = indice.distritos[0].parada;
        let vacio = Catalogo::nuevo(indice.clone()).unwrap();
        assert!(vacio.escena("aviso").is_none());

        let (mut catalogo, _) = por_json(&indice, &archivo).unwrap();
        assert_eq!(catalogo.escena("aviso"), Some(&archivo.escenas[1]));
        let ids = |parada| -> Vec<&str> {
            let suyas = catalogo.escenas_de(parada);
            suyas.map(|e| e.id.as_str()).collect()
        };
        assert_eq!(ids(parada), ["aviso", "brindis"], "como se cuentan");
        assert!(ids(Parada::Banco).is_empty());
        // Cargarlo otra vez no las repite.
        catalogo.cargar(archivo).unwrap();
        assert_eq!(catalogo.escenas_de(parada).count(), 2);
    }

    #[test]
    fn un_distrito_mal_hecho_no_cambia_el_catalogo() {
        let (indice, mut archivo) = piezas();
        archivo.retos.pop();
        let mut catalogo = Catalogo::nuevo(indice).unwrap();
        catalogo.cargar(archivo).unwrap_err();
        assert!(catalogo.retos.is_empty() && catalogo.cargados.is_empty());
    }

    /// Las piezas de ejemplo con un cambio que las estropea: devuelve la queja.
    fn queja(estropear: impl Fn(&mut Indice, &mut ArchivoDistrito<String>)) -> String {
        let (mut indice, mut archivo) = piezas();
        estropear(&mut indice, &mut archivo);
        por_json(&indice, &archivo).unwrap_err().to_string()
    }

    #[test]
    fn un_contenido_mal_hecho_no_entra() {
        let otra_parada = Parada::Numero(9);
        let casos = [
            (queja(|i, _| i.version = 9), "versión 9"),
            (queja(|_, a| a.version = 9), "versión 9"),
            (
                queja(|i, _| i.distritos.push(i.distritos[0].clone())),
                "está repetido",
            ),
            (
                queja(|i, _| i.distritos[0].tras.push(otra_parada)),
                "detrás de una parada que no existe",
            ),
            (
                queja(|i, _| i.cajas[0].parada = otra_parada),
                "en una parada que no existe",
            ),
            (
                queja(|i, _| i.cajas.push(i.cajas[0].clone())),
                "está repetida",
            ),
            (queja(|i, _| i.cajas[0].ranuras.clear()), "tiene 0 ranuras"),
            (
                queja(|i, _| i.cajas[0].ranuras[0].variantes.clear()),
                "sin variantes",
            ),
            (
                queja(|i, _| i.cajas[0].ranuras[1] = i.cajas[0].ranuras[0].clone()),
                "en dos ranuras",
            ),
            (
                queja(|i, _| i.cajas[0].clase = ClaseCaja::Taquilla),
                "no lleva ranuras",
            ),
            (
                queja(|i, _| i.distritos[0].archivos.clear()),
                "no hay ningún archivo",
            ),
            (
                queja(|_, a| a.distrito = "07-otro".into()),
                "no está en el índice",
            ),
            (
                queja(|_, a| a.sala = Some("p06a".into())),
                "no espera ese archivo",
            ),
            (queja(|_, a| drop(a.retos.pop())), "que no existe"),
            (
                queja(|_, a| a.retos.push(a.retos[0].clone())),
                "está repetido",
            ),
            (
                queja(|_, a| a.escenas.push(a.escenas[0].clone())),
                "la escena brindis está repetida",
            ),
            (
                queja(|_, a| {
                    a.escenas[0].cuando = CuandoEscena::Tras {
                        caja: CajaId("J09".into()),
                    }
                }),
                "espera a la caja J09, que no está en 00-ejemplo",
            ),
            (
                queja(|_, a| {
                    let reto = RetoId("R09.1".into());
                    a.escenas[0].bloques.push(BloqueEscena::Pregunta { reto });
                }),
                "la escena brindis pregunta el reto R09.1, que no existe",
            ),
            (
                queja(|_, a| {
                    a.retos[0]
                        .codigo
                        .as_mut()
                        .unwrap()
                        .marcas
                        .push(super::super::Marca {
                            id: "hueco".into(),
                            desde: 9_999,
                            hasta: 9_999,
                        })
                }),
                "una marca fuera del código",
            ),
        ];
        for (mensaje, parte) in casos {
            assert!(mensaje.contains(parte), "«{mensaje}» no dice «{parte}»");
        }
    }
}

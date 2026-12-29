//! # Las partidas en el disco (plan maestro 6.5.7)
//!
//! Cada partida tiene su carpeta en `%APPDATA%\online.joseardiles.revientacajas\partidas\<id>\`:
//!
//! | Archivo | Qué es |
//! |---|---|
//! | `partida.json` | La partida |
//! | `copia-1.json` a `copia-3.json` | Las copias automáticas, de la más nueva a la más vieja |
//! | `partida.v1.respaldo.json` | Cómo estaba antes de pasarla a un formato nuevo |
//!
//! Borrar una partida es llevarse su carpeta a `partidas-borradas\`. Allí espera 30 días.
//!
//! Tres reglas:
//!
//! 1. **Nada se escribe a medias.** Se escribe en un archivo aparte y, cuando está entero, se le cambia
//!    el nombre ([`escribir_entero`]). Si se va la luz, queda la partida de antes.
//! 2. **No se guarda nada que el núcleo no sepa leer**, ni encima de una partida de una versión más nueva.
//! 3. **La interfaz no elige rutas.** Da un identificador, que solo puede tener la forma `p-3f9a1c2e`.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nucleo::{ErrorNucleo, Partida, ResumenPartida, VERSION_PARTIDA};
use serde::Serialize;

/// Las que caben en un equipo (canon K70).
const MAXIMO: usize = 6;
const COPIAS: u8 = 3;
/// Entre una copia y la siguiente. Se guarda tras cada rueda: sin este hueco, las tres copias serían de
/// las tres últimas ruedas y no servirían para volver atrás.
const ENTRE_COPIAS: Duration = Duration::from_secs(30 * 60);
/// Lo que espera una partida borrada antes de irse para siempre.
const ESPERA: Duration = Duration::from_secs(30 * 24 * 60 * 60);

const PARTIDA: &str = "partida.json";
/// Dentro de la carpeta de una partida borrada: cuándo se borró, en segundos desde 1970.
const CUANDO: &str = "borrada.txt";

/// Una partida, para la lista de «¿Quién juega?».
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EnLista {
    pub id: String,
    /// `None` si no se puede leer.
    pub resumen: Option<ResumenPartida>,
    /// Por qué no se puede leer.
    pub problema: Option<String>,
    /// Cuándo se guardó, en milisegundos desde 1970: lo que espera `new Date()`.
    pub guardada: u64,
}

/// Una de las copias automáticas.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Copia {
    /// 1 es la más nueva.
    pub numero: u8,
    pub guardada: u64,
    pub resumen: Option<ResumenPartida>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Borrada {
    pub id: String,
    pub resumen: Option<ResumenPartida>,
    /// Los días que le quedan para poder recuperarla.
    pub dias: u32,
}

/// La carpeta de datos del juego. Un cerrojo hace que solo se toque una cosa a la vez.
pub struct Almacen {
    raiz: PathBuf,
    cerrojo: Mutex<()>,
}

fn no_se_puede(que: &str, error: std::io::Error) -> String {
    format!("No se ha podido {que}: {error}")
}

/// La forma `p-` y ocho cifras hexadecimales en minúscula. El identificador es el nombre de una carpeta:
/// con otra cosa se podría salir de la suya.
fn comprobar_id(id: &str) -> Result<(), String> {
    let cifras = id.strip_prefix("p-").unwrap_or_default();
    let bien = cifras.len() == 8
        && cifras
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    match bien {
        true => Ok(()),
        false => Err(format!("«{id}» no es el identificador de una partida.")),
    }
}

/// Escribe un archivo entero o no lo toca.
pub fn escribir_entero(ruta: &Path, texto: &str) -> std::io::Result<()> {
    let nuevo = ruta.with_extension("nuevo");
    let escrito = (|| {
        let mut archivo = fs::File::create(&nuevo)?;
        archivo.write_all(texto.as_bytes())?;
        // Que esté en el disco de verdad antes de quitar el anterior.
        archivo.sync_all()?;
        drop(archivo);
        fs::rename(&nuevo, ruta)
    })();
    if escrito.is_err() {
        let _ = fs::remove_file(&nuevo);
    }
    escrito
}

/// El texto de un archivo, o `None` si no existe.
pub fn leer_si_esta(ruta: &Path) -> std::io::Result<Option<String>> {
    match fs::read_to_string(ruta) {
        Ok(texto) => Ok(Some(texto)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn milisegundos(ruta: &Path) -> u64 {
    let cuando = fs::metadata(ruta).and_then(|m| m.modified());
    let desde_1970 = cuando.ok().and_then(|c| c.duration_since(UNIX_EPOCH).ok());
    desde_1970.map_or(0, |d| d.as_millis() as u64)
}

impl Almacen {
    pub fn en(raiz: PathBuf) -> Almacen {
        Almacen {
            raiz,
            cerrojo: Mutex::new(()),
        }
    }

    fn entrar(&self) -> MutexGuard<'_, ()> {
        // Un hilo que entró en pánico no estropea nada: aquí no hay datos, solo turnos.
        self.cerrojo.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn guardadas(&self) -> PathBuf {
        self.raiz.join("partidas")
    }

    fn papelera(&self) -> PathBuf {
        self.raiz.join("partidas-borradas")
    }

    /// La carpeta de una partida, si el identificador es de los buenos.
    fn carpeta(&self, id: &str) -> Result<PathBuf, String> {
        comprobar_id(id)?;
        Ok(self.guardadas().join(id))
    }

    /// Los identificadores que hay en una carpeta. Lo que no sea una partida se deja en paz.
    fn ids_en(&self, carpeta: &Path) -> Result<Vec<String>, String> {
        let entradas = match fs::read_dir(carpeta) {
            Ok(entradas) => entradas,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(no_se_puede("leer las partidas", e)),
        };
        let nombres = entradas.filter_map(|e| e.ok()?.file_name().into_string().ok());
        let mut ids: Vec<String> = nombres.filter(|n| comprobar_id(n).is_ok()).collect();
        ids.sort();
        Ok(ids)
    }

    /// Las partidas del equipo. Las que no se pueden leer también salen, con el motivo.
    pub fn lista(&self) -> Result<Vec<EnLista>, String> {
        let _turno = self.entrar();
        let mut lista = Vec::new();
        for id in self.ids_en(&self.guardadas())? {
            let ruta = self.guardadas().join(&id).join(PARTIDA);
            let leida = fs::read_to_string(&ruta)
                .map_err(|e| no_se_puede("leer la partida", e))
                .and_then(|texto| Partida::examinar(&texto).map_err(|e| e.to_string()));
            let (resumen, problema) = match leida {
                Ok(resumen) => (Some(resumen), None),
                Err(problema) => (None, Some(problema)),
            };
            lista.push(EnLista {
                id,
                resumen,
                problema,
                guardada: milisegundos(&ruta),
            });
        }
        // La última que se jugó, la primera.
        lista.sort_by_key(|p| std::cmp::Reverse(p.guardada));
        Ok(lista)
    }

    /// El texto de una partida, tal como se guardó. `None` si no hay ninguna con ese identificador.
    pub fn cargar(&self, id: &str) -> Result<Option<String>, String> {
        let ruta = self.carpeta(id)?.join(PARTIDA);
        let _turno = self.entrar();
        leer_si_esta(&ruta).map_err(|e| no_se_puede("leer la partida", e))
    }

    /// Guarda una partida, y de vez en cuando deja una copia de cómo estaba.
    pub fn guardar(&self, id: &str, texto: &str) -> Result<(), String> {
        let carpeta = self.carpeta(id)?;
        let resumen = Partida::examinar(texto).map_err(|e| e.to_string())?;
        if resumen.id != id {
            return Err(format!("Esa partida es «{}», no «{id}».", resumen.id));
        }
        let _turno = self.entrar();
        let ruta = carpeta.join(PARTIDA);
        let anterior = leer_si_esta(&ruta).map_err(|e| no_se_puede("leer la partida", e))?;
        match &anterior {
            Some(anterior) => self.apartar(&carpeta, anterior)?,
            None if self.ids_en(&self.guardadas())?.len() >= MAXIMO => {
                return Err(format!(
                    "Ya hay {MAXIMO} partidas: borra una para crear otra."
                ));
            }
            None => {
                fs::create_dir_all(&carpeta).map_err(|e| no_se_puede("crear la carpeta", e))?;
            }
        }
        escribir_entero(&ruta, texto).map_err(|e| no_se_puede("guardar la partida", e))
    }

    /// Antes de escribir encima de `anterior`: la copia de un formato antiguo y la automática.
    fn apartar(&self, carpeta: &Path, anterior: &str) -> Result<(), String> {
        match Partida::examinar(anterior) {
            Err(e @ ErrorNucleo::PartidaDeOtraVersion { .. }) => return Err(e.to_string()),
            // Estaba estropeada: no merece una copia, y desplazaría a las buenas.
            Err(_) => return Ok(()),
            Ok(resumen) if resumen.version < VERSION_PARTIDA => {
                let respaldo = carpeta.join(format!("partida.v{}.respaldo.json", resumen.version));
                if !respaldo.exists() {
                    escribir_entero(&respaldo, anterior)
                        .map_err(|e| no_se_puede("copiar la partida antigua", e))?;
                }
            }
            Ok(_) => {}
        }
        let ultima = fs::metadata(carpeta.join(nombre_de_copia(1))).and_then(|m| m.modified());
        // Con el reloj atrasado, `elapsed` falla: entonces también se copia.
        let hace_poco = ultima.is_ok_and(|u| u.elapsed().is_ok_and(|hace| hace < ENTRE_COPIAS));
        match hace_poco {
            true => Ok(()),
            false => self.copiar(carpeta, anterior),
        }
    }

    /// Deja `texto` como la copia 1 y corre las demás un puesto. La última se pierde.
    fn copiar(&self, carpeta: &Path, texto: &str) -> Result<(), String> {
        for n in (1..COPIAS).rev() {
            let (de, a) = (nombre_de_copia(n), nombre_de_copia(n + 1));
            match fs::rename(carpeta.join(de), carpeta.join(a)) {
                Err(e) if e.kind() != ErrorKind::NotFound => {
                    return Err(no_se_puede("mover las copias", e));
                }
                _ => {}
            }
        }
        escribir_entero(&carpeta.join(nombre_de_copia(1)), texto)
            .map_err(|e| no_se_puede("copiar la partida", e))
    }

    /// Las copias automáticas de una partida, de la más nueva a la más vieja.
    pub fn copias(&self, id: &str) -> Result<Vec<Copia>, String> {
        let carpeta = self.carpeta(id)?;
        let _turno = self.entrar();
        let mut copias = Vec::new();
        for numero in 1..=COPIAS {
            let ruta = carpeta.join(nombre_de_copia(numero));
            let texto = leer_si_esta(&ruta).map_err(|e| no_se_puede("leer las copias", e))?;
            if let Some(texto) = texto {
                copias.push(Copia {
                    numero,
                    guardada: milisegundos(&ruta),
                    resumen: Partida::examinar(&texto).ok(),
                });
            }
        }
        Ok(copias)
    }

    /// «Restaurar esta copia». La partida de ahora, si se puede leer, pasa a ser la copia 1: así también
    /// se puede volver de aquí. Devuelve la partida restaurada.
    pub fn restaurar(&self, id: &str, numero: u8) -> Result<String, String> {
        let carpeta = self.carpeta(id)?;
        let _turno = self.entrar();
        if !(1..=COPIAS).contains(&numero) {
            return Err(format!("No hay ninguna copia {numero}."));
        }
        let texto = fs::read_to_string(carpeta.join(nombre_de_copia(numero)))
            .map_err(|e| no_se_puede("leer la copia", e))?;
        Partida::examinar(&texto).map_err(|e| e.to_string())?;
        let ruta = carpeta.join(PARTIDA);
        let ahora = leer_si_esta(&ruta).map_err(|e| no_se_puede("leer la partida", e))?;
        if let Some(ahora) = ahora {
            match Partida::examinar(&ahora) {
                Ok(_) => self.copiar(&carpeta, &ahora)?,
                Err(e @ ErrorNucleo::PartidaDeOtraVersion { .. }) => return Err(e.to_string()),
                Err(_) => {}
            }
        }
        escribir_entero(&ruta, &texto).map_err(|e| no_se_puede("restaurar la copia", e))?;
        Ok(texto)
    }

    /// Lleva una partida a las borradas, con sus copias.
    pub fn borrar(&self, id: &str) -> Result<(), String> {
        let carpeta = self.carpeta(id)?;
        let _turno = self.entrar();
        let destino = self.papelera().join(id);
        fs::create_dir_all(self.papelera()).map_err(|e| no_se_puede("borrar la partida", e))?;
        // La misma partida pudo borrarse antes, si se volvió a importar: vale la de ahora.
        quitar_carpeta(&destino).map_err(|e| no_se_puede("borrar la partida", e))?;
        let ahora = SystemTime::now().duration_since(UNIX_EPOCH);
        let segundos = ahora.map_or(0, |d| d.as_secs()).to_string();
        // La fecha va antes de moverla: una borrada sin fecha no sabría cuándo irse.
        fs::write(carpeta.join(CUANDO), segundos)
            .and_then(|()| fs::rename(&carpeta, &destino))
            .map_err(|e| no_se_puede("borrar la partida", e))
    }

    /// Las que se pueden recuperar. Las que llevan más de 30 días se van aquí para siempre.
    pub fn borradas(&self) -> Result<Vec<Borrada>, String> {
        let _turno = self.entrar();
        let mut borradas = Vec::new();
        for id in self.ids_en(&self.papelera())? {
            let carpeta = self.papelera().join(&id);
            let cuando = fs::read_to_string(carpeta.join(CUANDO)).ok();
            let cuando = cuando.and_then(|t| t.trim().parse::<u64>().ok());
            // Sin fecha, o con una del futuro, cuenta como recién borrada: es lo que menos rompe.
            let hace = cuando
                .and_then(|c| UNIX_EPOCH.checked_add(Duration::from_secs(c)))
                .and_then(|c| c.elapsed().ok())
                .unwrap_or_default();
            if hace >= ESPERA {
                quitar_carpeta(&carpeta).map_err(|e| no_se_puede("vaciar las borradas", e))?;
                continue;
            }
            let texto = fs::read_to_string(carpeta.join(PARTIDA)).unwrap_or_default();
            borradas.push(Borrada {
                id,
                resumen: Partida::examinar(&texto).ok(),
                dias: (ESPERA - hace).as_secs().div_ceil(24 * 60 * 60) as u32,
            });
        }
        Ok(borradas)
    }

    pub fn recuperar(&self, id: &str) -> Result<(), String> {
        let carpeta = self.carpeta(id)?;
        let _turno = self.entrar();
        if carpeta.exists() {
            return Err("Esa partida ya está entre las tuyas.".into());
        }
        if self.ids_en(&self.guardadas())?.len() >= MAXIMO {
            return Err(format!(
                "Ya hay {MAXIMO} partidas: borra una para recuperar otra."
            ));
        }
        let origen = self.papelera().join(id);
        fs::create_dir_all(self.guardadas())
            .and_then(|()| fs::rename(&origen, &carpeta))
            .map_err(|e| no_se_puede("recuperar la partida", e))?;
        let _ = fs::remove_file(carpeta.join(CUANDO));
        Ok(())
    }

    /// «Vaciar para siempre». Dice cuántas se han ido.
    pub fn vaciar_borradas(&self) -> Result<usize, String> {
        let _turno = self.entrar();
        let ids = self.ids_en(&self.papelera())?;
        for id in &ids {
            quitar_carpeta(&self.papelera().join(id))
                .map_err(|e| no_se_puede("vaciar las borradas", e))?;
        }
        Ok(ids.len())
    }
}

fn nombre_de_copia(numero: u8) -> String {
    format!("copia-{numero}.json")
}

/// Quita la carpeta de una partida, si está. Solo sus archivos: si dentro hubiera otra cosa, que no es
/// del juego, falla y se queda.
fn quitar_carpeta(carpeta: &Path) -> std::io::Result<()> {
    let entradas = match fs::read_dir(carpeta) {
        Ok(entradas) => entradas,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    for entrada in entradas {
        fs::remove_file(entrada?.path())?;
    }
    fs::remove_dir(carpeta)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use tempfile::TempDir;

    fn nuevo() -> (TempDir, Almacen) {
        let carpeta = tempfile::tempdir().unwrap();
        let almacen = Almacen::en(carpeta.path().join("datos"));
        (carpeta, almacen)
    }

    /// Una partida nueva: su identificador y su texto.
    fn partida(semilla: u64) -> (String, String) {
        let texto = Partida::nueva(semilla).exportar();
        (Partida::examinar(&texto).unwrap().id, texto)
    }

    /// La misma partida con otro alias.
    fn con_alias(texto: &str, alias: &str) -> String {
        let nuevo = texto.replacen("\"Gato\"", &format!("\"{alias}\""), 1);
        assert_ne!(nuevo, texto);
        nuevo
    }

    fn alias(resumen: &Option<ResumenPartida>) -> &str {
        &resumen.as_ref().unwrap().perfil.alias
    }

    /// Como si la última copia fuera de hace una hora.
    fn envejecer(almacen: &Almacen, id: &str) {
        let copia = almacen.guardadas().join(id).join("copia-1.json");
        let hace_una_hora = SystemTime::now() - Duration::from_secs(3600);
        let archivo = fs::File::options().write(true).open(copia).unwrap();
        archivo.set_modified(hace_una_hora).unwrap();
    }

    #[test]
    fn guardar_cargar_y_la_lista() {
        let (_c, almacen) = nuevo();
        assert_eq!(almacen.lista().unwrap(), []);
        let (id, texto) = partida(1);
        assert_eq!(almacen.cargar(&id).unwrap(), None);
        almacen.guardar(&id, &texto).unwrap();
        assert_eq!(almacen.cargar(&id).unwrap().unwrap(), texto);
        let lista = almacen.lista().unwrap();
        assert_eq!(
            (lista[0].id.as_str(), alias(&lista[0].resumen)),
            (&*id, "Gato")
        );
        assert!(lista[0].guardada > 1_700_000_000_000);
        // No quedan archivos a medio escribir.
        let dentro = fs::read_dir(almacen.guardadas().join(&id)).unwrap();
        assert_eq!(dentro.count(), 1);
    }

    #[test]
    fn no_se_guarda_lo_que_no_es_una_partida_ni_fuera_de_su_carpeta() {
        let (_c, almacen) = nuevo();
        let (id, texto) = partida(1);
        let (otra, _) = partida(2);
        assert!(almacen.guardar(&id, "{}").is_err());
        assert!(almacen.guardar(&otra, &texto).unwrap_err().contains(&id));
        for ruta in [
            "../fuera",
            "p-1234567",
            "p-1234567G",
            "p-12345678/..",
            "",
            "CON",
        ] {
            let error = almacen.guardar(ruta, &texto).unwrap_err();
            assert!(error.contains("no es el identificador"), "{ruta}: {error}");
            assert!(almacen.cargar(ruta).is_err() && almacen.borrar(ruta).is_err());
        }
        assert_eq!(almacen.lista().unwrap(), []);
    }

    #[test]
    fn nunca_se_pisa_una_partida_mas_nueva_que_el_juego() {
        let (_c, almacen) = nuevo();
        let (id, texto) = partida(1);
        almacen.guardar(&id, &texto).unwrap();
        let ruta = almacen.guardadas().join(&id).join(PARTIDA);
        let del_futuro = texto.replacen("\"version\":1", "\"version\":99", 1);
        fs::write(&ruta, &del_futuro).unwrap();
        let error = almacen.guardar(&id, &texto).unwrap_err();
        assert!(error.contains("versión más nueva"), "{error}");
        assert_eq!(fs::read_to_string(&ruta).unwrap(), del_futuro);
        let lista = almacen.lista().unwrap();
        assert!(lista[0].problema.as_ref().unwrap().contains("más nueva"));
    }

    #[test]
    fn las_copias_van_espaciadas_y_se_puede_volver_a_ellas() {
        let (_c, almacen) = nuevo();
        let (id, texto) = partida(1);
        let nombres = ["Ana", "Blas", "Cira", "Dora", "Elio"];
        almacen.guardar(&id, &texto).unwrap();
        for nombre in nombres {
            almacen.guardar(&id, &con_alias(&texto, nombre)).unwrap();
            // Otra vez al momento: no hace otra copia.
            almacen.guardar(&id, &con_alias(&texto, nombre)).unwrap();
            envejecer(&almacen, &id);
        }
        let copias = almacen.copias(&id).unwrap();
        let en_orden: Vec<&str> = copias.iter().map(|c| alias(&c.resumen)).collect();
        assert_eq!(en_orden, ["Dora", "Cira", "Blas"]);

        // Al restaurar, la de ahora pasa a ser una copia.
        let restaurada = almacen.restaurar(&id, 3).unwrap();
        assert_eq!(restaurada, con_alias(&texto, "Blas"));
        assert_eq!(almacen.cargar(&id).unwrap().unwrap(), restaurada);
        let copias = almacen.copias(&id).unwrap();
        assert_eq!(alias(&copias[0].resumen), "Elio");
        assert!(almacen.restaurar(&id, 4).is_err());
    }

    #[test]
    fn una_partida_estropeada_no_echa_a_las_copias_buenas() {
        let (_c, almacen) = nuevo();
        let (id, texto) = partida(1);
        almacen.guardar(&id, &texto).unwrap();
        almacen.guardar(&id, &con_alias(&texto, "Ana")).unwrap();
        envejecer(&almacen, &id);
        let ruta = almacen.guardadas().join(&id).join(PARTIDA);
        fs::write(&ruta, "{ a medias").unwrap();
        assert!(almacen.lista().unwrap()[0].problema.is_some());
        almacen.restaurar(&id, 1).unwrap();
        assert_eq!(almacen.cargar(&id).unwrap().unwrap(), texto);
        assert_eq!(almacen.copias(&id).unwrap().len(), 1);
    }

    #[test]
    fn seis_partidas_como_mucho() {
        let (_c, almacen) = nuevo();
        for semilla in 1..=6 {
            let (id, texto) = partida(semilla);
            almacen.guardar(&id, &texto).unwrap();
        }
        let (septima, texto) = partida(7);
        assert!(
            almacen
                .guardar(&septima, &texto)
                .unwrap_err()
                .contains("Ya hay 6")
        );
        // Las que ya están se siguen guardando.
        let (id, texto) = partida(3);
        almacen.guardar(&id, &texto).unwrap();
        // Borrar una deja sitio, y entonces la borrada no cabe.
        almacen.borrar(&id).unwrap();
        let (septima, texto) = partida(7);
        almacen.guardar(&septima, &texto).unwrap();
        assert!(almacen.recuperar(&id).unwrap_err().contains("Ya hay 6"));
    }

    #[test]
    fn las_borradas_esperan_treinta_dias() {
        let (_c, almacen) = nuevo();
        let (id, texto) = partida(1);
        almacen.guardar(&id, &texto).unwrap();
        almacen.borrar(&id).unwrap();
        assert_eq!(almacen.lista().unwrap(), []);
        let borradas = almacen.borradas().unwrap();
        assert_eq!((borradas[0].id.as_str(), borradas[0].dias), (&*id, 30));

        almacen.recuperar(&id).unwrap();
        assert_eq!(almacen.cargar(&id).unwrap().unwrap(), texto);
        assert_eq!(almacen.borradas().unwrap(), []);

        almacen.borrar(&id).unwrap();
        let fecha = almacen.papelera().join(&id).join(CUANDO);
        let ahora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let hace = |dias: u64| (ahora.as_secs() - dias * 24 * 60 * 60 - 60).to_string();
        fs::write(&fecha, hace(29)).unwrap();
        assert_eq!(almacen.borradas().unwrap()[0].dias, 1);
        fs::write(&fecha, hace(30)).unwrap();
        assert_eq!(almacen.borradas().unwrap(), []);
        assert!(!almacen.papelera().join(&id).exists());
        assert!(almacen.recuperar(&id).is_err());
    }

    #[test]
    fn vaciar_las_borradas_no_toca_lo_que_no_es_del_juego() {
        let (_c, almacen) = nuevo();
        let (id, texto) = partida(1);
        almacen.guardar(&id, &texto).unwrap();
        almacen.borrar(&id).unwrap();
        let ajeno = almacen.papelera().join("mis-cosas");
        fs::create_dir_all(&ajeno).unwrap();
        fs::write(ajeno.join("nota.txt"), "no tocar").unwrap();
        assert_eq!(almacen.vaciar_borradas().unwrap(), 1);
        assert!(ajeno.join("nota.txt").exists());
    }
}

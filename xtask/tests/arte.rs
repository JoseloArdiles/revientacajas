//! Pruebas de `cargo xtask arte`: lo que hay en el repositorio está entero, lo que está mal se dice y solo se
//! repite lo que ha cambiado. Ninguna lanza Blender ni Python.

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use xtask::arte::comprobar::{self, carpeta};
use xtask::arte::pendiente::{conversion, render};
use xtask::arte::receta::{Receta, elegir};
use xtask::huella;

fn repo() -> &'static Path {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask.parent().expect("xtask está dentro del repositorio")
}

// ---- El repositorio ---------------------------------------------------------------------------

#[test]
fn el_arte_del_repositorio_esta_bien() {
    let revision = comprobar::todo(repo()).unwrap();
    assert!(revision.errores.is_empty(), "{:#?}", revision.errores);
    assert!(revision.imagenes >= 200, "{}", revision.imagenes);
}

#[test]
fn la_receta_de_la_caja_dice_que_maestros_deja() {
    let recetas = elegir(repo(), Some("arte/recetas/caja-fuerte.toml")).unwrap();
    let [caja] = &recetas[..] else {
        panic!("{recetas:?}")
    };
    let maestros = caja.maestros();
    // Dos fijos; en cada modo, los 24 fotogramas de la apertura completa y los 12 de la corta; el fondo de la imagen
    // para redes y los anclajes.
    assert_eq!(maestros.len(), 2 + 2 * 24 + 2 * 12 + 1 + 1);
    for nombre in [
        "comun_caja-fuerte-frontal_noche_2x.png",
        "comun_caja-fuerte-apertura_dia_2x_24.png",
        "anclajes.json",
    ] {
        assert!(maestros.iter().any(|m| m == nombre), "{nombre}");
    }
    let error = elegir(repo(), Some("caja-floja")).unwrap_err();
    for receta in ["caja-distrito", "caja-fuerte", "hucha"] {
        assert!(error.contains(receta), "{receta} en {error}");
    }
}

#[test]
fn las_demas_cajas_tienen_su_capa_y_una_apertura() {
    for (caja, fotogramas) in [("hucha", 16), ("caja-distrito", 24)] {
        let recetas = elegir(repo(), Some(caja)).unwrap();
        // La capa cerrada y la apertura, de noche y de día, y los anclajes.
        assert_eq!(
            recetas[0].maestros().len(),
            2 + 2 * fotogramas + 1,
            "{caja}"
        );
    }
}

// ---- Un repositorio de mentira -----------------------------------------------------------------

struct DeMentira(TempDir);

const RECETA: &str = r#"
blend = "blender/cajas/hucha.blend"
blender = "5.2.3"
maestros = ".maestros/hucha"

[[salida]]
nombre = "comun_hucha"
modos = ["noche"]
anclajes = ["dial"]
"#;

impl DeMentira {
    fn nuevo() -> DeMentira {
        let repo = DeMentira(tempfile::tempdir().unwrap());
        repo.escribir("arte/recetas/hucha.toml", RECETA);
        for archivo in [
            "arte/blender/cajas/hucha.blend",
            "arte/blender/biblioteca/herrumbre.blend",
            "arte/scripts/render_lote.py",
            "arte/scripts/convertir.py",
            "arte/scripts/medir_color.py",
            "arte/scripts/herrumbre/luces.py",
        ] {
            repo.escribir(archivo, archivo);
        }
        repo
    }

    fn escribir(&self, archivo: &str, datos: impl AsRef<[u8]>) {
        let ruta = self.raiz().join(archivo);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, datos).unwrap();
    }

    fn raiz(&self) -> &Path {
        self.0.path()
    }

    fn receta(&self) -> Receta {
        Receta::leer(self.raiz(), "hucha").unwrap()
    }

    /// Lo que deja Blender.
    fn con_maestros(self) -> DeMentira {
        self.escribir("arte/.maestros/hucha/comun_hucha_noche_2x.png", "png");
        self.escribir("arte/.maestros/hucha/anclajes.json", "{}");
        self
    }

    /// Una imagen con su nombre de verdad, que devuelve.
    fn imagen(&self, tallo: &str, extension: &str) -> String {
        let datos = format!("{tallo} en {extension}");
        let huella = &huella::de_datos(datos.as_bytes())[..8];
        let nombre = format!("{tallo}.{huella}.{extension}");
        self.escribir(&format!("app/static/arte/hucha/{nombre}"), datos);
        nombre
    }

    /// Lo que deja `convertir.py`.
    fn con_web(self) -> DeMentira {
        let formatos = |escala: &str| {
            let de = |formato: &str| {
                let nombre = self.imagen(&format!("comun_hucha_noche_{escala}"), formato);
                let bytes = "comun_hucha_noche_2x en avif".len();
                format!(r#""{formato}": {{ "archivos": ["{nombre}"], "bytes": {bytes} }}"#)
            };
            format!(r#""{escala}": {{ {}, {} }}"#, de("avif"), de("webp"))
        };
        let manifiesto = format!(
            r#"{{ "receta": "arte/recetas/hucha.toml", "recursos": {{ "comun_hucha": {{
                "tam_2x": [960, 1200], "tam_1x": [480, 600],
                "modos": {{ "noche": {{ {}, {} }} }} }} }} }}"#,
            formatos("2x"),
            formatos("1x")
        );
        self.escribir(MANIFIESTO, manifiesto);
        self
    }

    /// Cambia algo en el manifiesto.
    fn en_el_manifiesto(&self, de: &str, a: &str) {
        let texto = fs::read_to_string(self.raiz().join(MANIFIESTO)).unwrap();
        assert!(texto.contains(de), "{texto}");
        self.escribir(MANIFIESTO, texto.replacen(de, a, 1));
    }

    fn errores(&self) -> Vec<String> {
        comprobar::todo(self.raiz()).unwrap().errores
    }

    /// Por qué habría que renderizar con esta versión de Blender.
    fn motivos(&self, version: Option<&str>) -> Vec<String> {
        let pendiente = render(self.raiz(), &self.receta(), version).unwrap();
        pendiente.motivos
    }
}

const MANIFIESTO: &str = "app/static/arte/hucha/manifiesto.json";

// ---- Comprobar ----------------------------------------------------------------------------------

/// Que hay un error, y que dice eso.
fn solo_uno(errores: &[String], dice: &str) {
    assert!(
        errores.len() == 1 && errores[0].contains(dice),
        "«{dice}» en {errores:#?}"
    );
}

#[test]
fn lo_que_esta_bien_no_da_errores() {
    let repo = DeMentira::nuevo().con_web();
    // Los SVG no llevan ni huella ni pareja.
    repo.escribir("app/static/arte/hucha/dial.svg", "<svg/>");
    let revision = comprobar::todo(repo.raiz()).unwrap();
    assert_eq!(revision.errores, [""; 0]);
    assert_eq!(revision.imagenes, 4);
}

#[test]
fn se_dice_lo_que_esta_mal() {
    let con_web = || DeMentira::nuevo().con_web();

    let repo = con_web();
    repo.escribir("app/static/arte/hucha/hucha.png", "png");
    solo_uno(&repo.errores(), "hucha.png no es una imagen AVIF o WebP");

    let repo = con_web();
    repo.escribir("app/static/arte/hucha.avif", "avif");
    solo_uno(&repo.errores(), "está suelto");

    // Alguien ha retocado la imagen y ha dejado el nombre. Pesa lo mismo: solo lo nota la huella.
    let repo = con_web();
    let nombre = repo.imagen("comun_hucha_noche_2x", "avif");
    let ruta = format!("app/static/arte/hucha/{nombre}");
    repo.escribir(&ruta, "COMUN_hucha_noche_2x en avif");
    solo_uno(&repo.errores(), "ha cambiado sin cambiar de nombre");

    // Una imagen de una conversión anterior.
    let repo = con_web();
    repo.imagen("comun_hucha_dia_2x", "avif");
    repo.imagen("comun_hucha_dia_2x", "webp");
    let errores = repo.errores();
    assert_eq!(errores.len(), 2, "{errores:#?}");
    assert!(errores[0].contains("no está en el manifiesto"));

    // Sin su pareja: falta el archivo y el manifiesto lo nombra.
    let repo = con_web();
    let nombre = repo.imagen("comun_hucha_noche_1x", "webp");
    fs::remove_file(repo.raiz().join("app/static/arte/hucha").join(&nombre)).unwrap();
    let errores = repo.errores();
    assert_eq!(errores.len(), 2, "{errores:#?}");
    assert!(errores[0].contains("a comun_hucha_noche_1x le falta su WebP"));
    assert!(errores[1].contains(&format!("nombra {nombre}, que no está")));
}

#[test]
fn el_manifiesto_tiene_que_cuadrar() {
    for (de, a, dice) in [
        ("[480, 600]", "[480, 601]", "las medidas de comun_hucha"),
        ("\"bytes\": 28", "\"bytes\": 27", "no pesa los 27 bytes"),
        (
            "recetas/hucha",
            "recetas/otra",
            "sale de arte/recetas/otra.toml",
        ),
        ("\"receta\"", "\"recetas\"", "no se entiende"),
        (
            "\"modos\"",
            "\"fotogramas\": 1, \"modos\"",
            "donde va comun_hucha_noche_1x_01.",
        ),
    ] {
        let repo = DeMentira::nuevo().con_web();
        repo.en_el_manifiesto(de, a);
        let errores = repo.errores();
        assert!(errores[0].contains(dice), "«{dice}» en {errores:#?}");
    }
    let repo = DeMentira::nuevo().con_web();
    fs::remove_file(repo.raiz().join(MANIFIESTO)).unwrap();
    solo_uno(&repo.errores(), "falta manifiesto.json");
    let repo = DeMentira::nuevo().con_web();
    fs::remove_file(repo.raiz().join("arte/recetas/hucha.toml")).unwrap();
    solo_uno(&repo.errores(), "que no existe");
}

// ---- Repetir solo lo que ha cambiado ------------------------------------------------------------

/// Un repositorio con el render y la conversión ya hechos.
fn al_dia() -> DeMentira {
    let repo = DeMentira::nuevo().con_maestros().con_web();
    let receta = repo.receta();
    render(repo.raiz(), &receta, Some("5.2.3"))
        .unwrap()
        .recordar()
        .unwrap();
    conversion(repo.raiz(), &receta)
        .unwrap()
        .recordar()
        .unwrap();
    repo
}

#[test]
fn si_nada_cambia_no_se_renderiza() {
    let repo = al_dia();
    assert_eq!(repo.motivos(Some("5.2.3")), [""; 0]);
    // Sin Blender en el equipo se compara lo demás.
    assert_eq!(repo.motivos(None), [""; 0]);
    // Git puede cambiar los finales de línea.
    repo.escribir("arte/recetas/hucha.toml", RECETA.replace('\n', "\r\n"));
    assert_eq!(repo.motivos(Some("5.2.3")), [""; 0]);
    // Lo de convertir no toca los maestros.
    repo.escribir("arte/scripts/convertir.py", "otro");
    assert_eq!(repo.motivos(Some("5.2.3")), [""; 0]);
}

#[test]
fn se_renderiza_lo_que_ha_cambiado_y_se_dice_por_que() {
    for archivo in [
        "arte/blender/cajas/hucha.blend",
        "arte/blender/biblioteca/herrumbre.blend",
        "arte/scripts/render_lote.py",
        "arte/scripts/herrumbre/luces.py",
    ] {
        let repo = al_dia();
        repo.escribir(archivo, "otro");
        assert_eq!(
            repo.motivos(Some("5.2.3")),
            [format!("ha cambiado {archivo}")]
        );
    }
    let repo = al_dia();
    repo.escribir("arte/recetas/hucha.toml", format!("{RECETA}muestras = 64"));
    assert_eq!(
        repo.motivos(Some("5.2.3")),
        ["ha cambiado arte/recetas/hucha.toml"]
    );
    assert_eq!(
        al_dia().motivos(Some("5.2.4")),
        ["ha cambiado la versión de Blender"]
    );
    // Un guion de más y otro de menos.
    let repo = al_dia();
    let guiones = repo.raiz().join("arte/scripts/herrumbre");
    fs::rename(guiones.join("luces.py"), guiones.join("focos.py")).unwrap();
    assert_eq!(
        repo.motivos(Some("5.2.3")),
        [
            "es nuevo arte/scripts/herrumbre/focos.py",
            "ya no está arte/scripts/herrumbre/luces.py"
        ]
    );
    // Y si falta un maestro, aunque nada haya cambiado.
    let repo = al_dia();
    let maestro = "arte/.maestros/hucha/comun_hucha_noche_2x.png";
    fs::remove_file(repo.raiz().join(maestro)).unwrap();
    solo_uno(&repo.motivos(Some("5.2.3")), "faltan 1 de los 2 maestros");
}

#[test]
fn un_render_a_medias_no_cuenta() {
    let repo = al_dia();
    let pendiente = render(repo.raiz(), &repo.receta(), Some("5.2.3")).unwrap();
    pendiente.olvidar().unwrap();
    // Olvidar dos veces no es un error.
    pendiente.olvidar().unwrap();
    solo_uno(&repo.motivos(Some("5.2.3")), "no consta que se haya hecho");
}

#[test]
fn se_convierte_si_cambian_los_maestros_o_falta_algo_en_la_web() {
    let motivos = |repo: &DeMentira| conversion(repo.raiz(), &repo.receta()).unwrap().motivos;
    let repo = al_dia();
    assert_eq!(motivos(&repo), [""; 0]);
    let maestro = "arte/.maestros/hucha/comun_hucha_noche_2x.png";
    repo.escribir(maestro, "otro");
    assert_eq!(motivos(&repo), [format!("ha cambiado {maestro}")]);

    let repo = al_dia();
    repo.escribir("arte/scripts/medir_color.py", "otro");
    assert_eq!(motivos(&repo), ["ha cambiado arte/scripts/medir_color.py"]);

    let repo = al_dia();
    fs::remove_file(repo.raiz().join(MANIFIESTO)).unwrap();
    solo_uno(&motivos(&repo), "falta manifiesto.json");
    fs::remove_dir_all(repo.raiz().join("app/static/arte/hucha")).unwrap();
    solo_uno(&motivos(&repo), "no está app/static/arte/hucha");
}

/// `convertir.py` borra primero lo que hay en la web: sin maestros no se puede ni lanzar.
#[test]
fn sin_maestros_no_se_convierte() {
    let repo = DeMentira::nuevo().con_web();
    let error = conversion(repo.raiz(), &repo.receta()).unwrap_err();
    assert!(error.contains("cargo xtask arte render hucha"), "{error}");
    assert_eq!(carpeta(repo.raiz(), "hucha").unwrap().imagenes, 4);
}

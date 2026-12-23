use std::path::PathBuf;
use std::{env, fs};

/// Todos los comandos que hay en `src/`. Al declararlos, Tauri pide un permiso para cada uno, y la
/// ventana solo puede llamar a los de `capabilities/predeterminada.json`. Sin esta lista, los permitiría
/// todos.
const COMANDOS: &[&str] = &[
    "nucleo_listo",
    // El taller
    "estado_taller",
    "preparar_taller",
    "parar_taller",
    "reto_del_taller",
    "comprobar_codigo",
    "probar_codigo",
    "probar_reto",
    "medir_proyecto",
    "probar_programa",
    "probar_pruebas_propias",
    "probar_respuesta",
    "etapas_del_taller",
    "copia_de_etapa",
    "ejecutar_etapa",
    "probar_etapa",
    "comprobar_encargo",
    "leer_trabajo",
    "guardar_trabajo",
    "olvidar_trabajo",
    "abrir_en_editor",
    "cuantas_propuestas",
    "exportar_propuestas",
    // Las partidas
    "lista_de_partidas",
    "cargar_partida",
    "guardar_partida",
    "copias_de_partida",
    "restaurar_copia",
    "borrar_partida",
    "partidas_borradas",
    "recuperar_partida",
    "vaciar_borradas",
    "exportar_partida",
    "importar_partida",
    "guardar_archivo",
    // Solo con su *feature*: sin ella no existen, aunque tengan permiso.
    "datos_uso_enviar",
    "datos_uso_borrar",
    "probar_recordatorio",
    "buscar_actualizacion",
    "instalar_al_cerrar",
];

fn main() {
    contenido_del_taller();
    let manifiesto = tauri_build::AppManifest::new().commands(COMANDOS);
    let atributos = tauri_build::Attributes::new().app_manifest(manifiesto);
    tauri_build::try_build(atributos).expect("no se ha podido preparar la app de Tauri");
}

/// Deja en `OUT_DIR` las pruebas ocultas y las soluciones que prepara `cargo xtask contenido`, para que
/// vayan dentro del programa. Si no están, el taller sale sin retos: sirve para compilar y probar.
fn contenido_del_taller() {
    const PREPARADO: &str = "generado/taller.json";
    println!("cargo::rerun-if-changed={PREPARADO}");
    let texto = fs::read_to_string(PREPARADO).unwrap_or_else(|_| {
        println!("cargo::warning=El taller sale sin retos: falta ejecutar `cargo xtask contenido`");
        "{}".into()
    });
    let destino = PathBuf::from(env::var_os("OUT_DIR").expect("lo pone Cargo")).join("taller.json");
    fs::write(destino, texto).expect("no se ha podido escribir en OUT_DIR");
}

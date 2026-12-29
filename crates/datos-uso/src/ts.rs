//! Los tipos de TypeScript del lote y de los hechos: con ellos, la interfaz no puede construir un hecho
//! con un campo que no existe (plan 6.11.6, «Tipos compartidos»). Los escribe `cargo xtask wasm`.

use crate::hechos::*;
use crate::ids::*;
use crate::valores::*;
use crate::{
    CONSENTIMIENTO, ESQUEMA, Lote, MAX_BYTES, MAX_HECHOS, MAX_LOTES, MAX_N, MAX_SESIONES_BORRAR,
    PeticionBorrar,
};
use tsify::Tsify;

/// Lo que se declara a mano porque `tsify` no sabe leer las macros de este *crate*.
pub(crate) trait Declarado {
    const DECL: &'static str;
}

/// Los que son un número o una lista de números o de textos.
const SUELTOS: &str = "\
/** Un número redondeado a un paso y con tope: los dos están en `crates/datos-uso`. */
export type Redondeado = number;
/** Un entero con mínimo y máximo. */
export type Acotado = number;
export type SegundosSesion = Redondeado;
/** Puestos de las opciones elegidas en el archivo del reto: hasta 16, de 0 a 63. */
export type Eleccion = number[];
/** Hasta 10. */
export type Errores = CodigoError[];
/** Un hecho con su orden (`n`, de 1 a 10 000) y su momento (`t`, desde el inicio de la sesión). */
export type HechoEnSesion = Hecho & { n: number; t: SegundosSesion };
";

/// Los números que la interfaz tiene que repetir. Son tipos: si allí se escribe otro, `svelte-check` falla.
fn limites() -> String {
    format!(
        "\
export type VersionEsquema = {ESQUEMA};
export type VersionConsentimiento = {CONSENTIMIENTO};
export interface Limites {{ hechos: {MAX_HECHOS}; bytes: {MAX_BYTES}; lotes: {MAX_LOTES}; n: {MAX_N}; \
         sesiones_por_borrado: {MAX_SESIONES_BORRAR} }}
"
    )
}

macro_rules! declaraciones {
    ($rasgo:ident: $($tipo:ty),+ $(,)?) => { [$(<$tipo as $rasgo>::DECL),+] };
}

/// Todas las declaraciones, cada una con su `export`.
pub fn declaraciones() -> String {
    let cerrados = declaraciones![
        Declarado: NumeroSesion, IdReto, IdRetoTaller, IdCaja, IdGuion, IdPantalla,
        IdErrorSistema, IdMalentendido, IdLogro, IdCosmetico, CodigoError, VersionJuego,
        VersionContenido, Plataforma, Pantalla, Dificultad, OfrecerPista, Porques, TramoDistritos,
        Antiguedad, Ausencia, Noches, Aspecto, Contexto, TipoReto, Nivel, VistoHace, ResultadoRueda,
        ResultadoPorque, Seguridad, ModoRespuesta, Intervalo, Ficha, TramoBotin, Parada,
        OrigenLamina, ClaseAyuda, MinutosPartida, TramoMonedas, FaseRepaso, ResultadoTaller,
    ];
    let compuestos = declaraciones![
        Tsify: Inicio, PlanVisto, CajaEmpieza, Rueda, Explicacion, LaminaVista, Alarma, Ayuda,
        CajaTermina, DistritoTermina, Compra, InsigniaConseguida, AjusteDeJuego, Repaso, Taller,
        ErrorSistema, Arranque, Hecho, Lote, PeticionBorrar,
    ];
    let mut texto = String::from(SUELTOS);
    texto.push_str(&limites());
    for declaracion in cerrados.into_iter().chain(compuestos) {
        texto.push_str(declaracion.trim());
        texto.push('\n');
    }
    texto
}

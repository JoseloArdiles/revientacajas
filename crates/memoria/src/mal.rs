//! El error de un guion mal escrito: lo que se le dice a su autor.
//!
//! Lo lee quien escribe guiones, en `cargo xtask contenido`. A la web solo llegan los que ya han pasado por ahí, con este
//! mismo motor. Por eso en el WASM [`Mal`] es un `enum` sin variantes: no se puede construir ninguno, el compilador lo sabe
//! y quita todos los caminos que solo sirven para devolverlo. Con esto y con `confiada`, que hace lo mismo al leer el JSON, pesa 8 KB menos (plan 6.12.1). Si aun así un guion no
//! se pudiera seguir, el motor se para y la lámina dice que no ha podido abrirse.
//!
//! **Rust que se ve aquí:** un `match` tiene que cubrir todas las variantes. Con ninguna, ya están
//! todas: por eso compila `match *self {}`, sin un solo brazo (parada 8).

/// Lo que le pasa al guion, en una frase.
#[cfg(not(target_arch = "wasm32"))]
pub type Mal = String;

/// Imposible en la web: ver arriba.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mal {}

#[cfg(target_arch = "wasm32")]
impl std::fmt::Display for Mal {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {}
    }
}

/// Aquí acaba la web si el contenido no es el que se validó.
#[cfg(target_arch = "wasm32")]
#[cold]
#[inline(never)]
pub fn no_validado() -> Mal {
    panic!("este guion no está validado")
}

/// El texto de un error del guion, con `format!`.
macro_rules! mal {
    ($($texto:tt)*) => {{
        #[cfg(not(target_arch = "wasm32"))]
        {
            format!($($texto)*)
        }
        #[cfg(target_arch = "wasm32")]
        {
            // No se ejecuta: está para que se compruebe igual que en las pruebas.
            let _ = || format!($($texto)*);
            $crate::mal::no_validado()
        }
    }};
}
pub(crate) use mal;

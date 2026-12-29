//! Cuánto se parecen dos colores, también para quien tiene daltonismo (plan 5.3.5 y 6.5.8).
//!
//! Con la fórmula CIEDE2000 (Sharma, Wu y Dalal, 2005), que da lo que se nota la diferencia: 0 es el
//! mismo color y 100, blanco y negro. Antes de medir se puede simular cómo se ven los dos con cada
//! daltonismo, con las matrices de Machado, Oliveira y Fernandes (2009), con severidad completa.
//!
//! **Rust que se ve aquí:** un color son tres números en un array, `[f64; 3]` (parada 2). Para
//! mezclarlos, `zip` empareja cada número con su peso y `sum` los junta (parada 15).

use serde::Deserialize;

use super::Rgb;

/// Con qué ojos se mira un color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Vision {
    Normal,
    /// Sin los conos del rojo.
    Protanopia,
    /// Sin los conos del verde: la más corriente.
    Deuteranopia,
    /// Sin los conos del azul: se confunden el azul y el verde, y el amarillo y el rosa.
    Tritanopia,
}

impl Vision {
    pub fn nombre(self) -> &'static str {
        match self {
            Vision::Normal => "visión normal",
            Vision::Protanopia => "protanopia",
            Vision::Deuteranopia => "deuteranopia",
            Vision::Tritanopia => "tritanopia",
        }
    }

    /// La luz de un color tal como llega con estos ojos: cada canal es una mezcla de los tres.
    fn ver(self, luz: [f64; 3]) -> [f64; 3] {
        let matriz = match self {
            Vision::Normal => return luz,
            Vision::Protanopia => [
                [0.152286, 1.052583, -0.204868],
                [0.114503, 0.786281, 0.099216],
                [-0.003882, -0.048116, 1.051998],
            ],
            Vision::Deuteranopia => [
                [0.367322, 0.860646, -0.227968],
                [0.280085, 0.672501, 0.047413],
                [-0.011820, 0.042940, 0.968881],
            ],
            Vision::Tritanopia => [
                [1.255528, -0.076749, -0.178779],
                [-0.078411, 0.930809, 0.147602],
                [0.004733, 0.691367, 0.303900],
            ],
        };
        matriz.map(|fila| {
            let mezcla: f64 = fila
                .iter()
                .zip(luz)
                .map(|(cuanto, canal)| cuanto * canal)
                .sum();
            mezcla.clamp(0.0, 1.0)
        })
    }
}

/// Un color en CIELAB: lo claro que es (`l`) y dos ejes de tono, del verde al rojo y del azul al
/// amarillo.
#[derive(Debug, Clone, Copy)]
pub struct Lab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

impl Lab {
    /// De la luz de cada canal sRGB, con el blanco D65.
    fn desde_luz([r, g, b]: [f64; 3]) -> Lab {
        let x = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b;
        let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
        let z = 0.0193339 * r + 0.1191920 * g + 0.9503041 * b;
        let f = |t: f64| {
            if t > 216.0 / 24389.0 {
                t.cbrt()
            } else {
                (24389.0 / 27.0 * t + 16.0) / 116.0
            }
        };
        let (fx, fy, fz) = (f(x / 0.95047), f(y), f(z / 1.08883));
        Lab {
            l: 116.0 * fy - 16.0,
            a: 500.0 * (fx - fy),
            b: 200.0 * (fy - fz),
        }
    }
}

/// Lo que se distinguen dos colores vistos con unos ojos.
pub fn distancia(uno: Rgb, otro: Rgb, vision: Vision) -> f64 {
    let [uno, otro] = [uno, otro].map(|c| Lab::desde_luz(vision.ver(c.lineal())));
    ciede2000(uno, otro)
}

/// La fórmula, con los nombres del artículo: `c` es lo vivo que es un color y `h`, su tono en grados.
pub fn ciede2000(uno: Lab, otro: Lab) -> f64 {
    let medio = |x: f64, y: f64| f64::midpoint(x, y);
    // Los grises se separan un poco más de los colores apagados.
    let c7 = medio(uno.a.hypot(uno.b), otro.a.hypot(otro.b)).powi(7);
    let g = 0.5 * (1.0 - (c7 / (c7 + 25f64.powi(7))).sqrt());
    let vivo_y_tono = |k: Lab| {
        let a = k.a * (1.0 + g);
        // Un gris no tiene tono: `atan2(0, 0)` es 0, que es lo que pide el artículo.
        (a.hypot(k.b), k.b.atan2(a).to_degrees().rem_euclid(360.0))
    };
    let ((c1, h1), (c2, h2)) = (vivo_y_tono(uno), vivo_y_tono(otro));
    let hay_tono = c1 * c2 != 0.0;

    let giro = match h2 - h1 {
        _ if !hay_tono => 0.0,
        d if d > 180.0 => d - 360.0,
        d if d < -180.0 => d + 360.0,
        d => d,
    };
    let h = match h1 + h2 {
        suma if !hay_tono => suma,
        suma if (h1 - h2).abs() <= 180.0 => suma / 2.0,
        suma if suma < 360.0 => (suma + 360.0) / 2.0,
        suma => (suma - 360.0) / 2.0,
    };
    let (l, c) = (medio(uno.l, otro.l), medio(c1, c2));

    let coseno = |grados: f64| grados.to_radians().cos();
    let t = 1.0 - 0.17 * coseno(h - 30.0) + 0.24 * coseno(2.0 * h) + 0.32 * coseno(3.0 * h + 6.0)
        - 0.20 * coseno(4.0 * h - 63.0);
    let lejos_del_gris_medio = (l - 50.0).powi(2);
    let sl = 1.0 + 0.015 * lejos_del_gris_medio / (20.0 + lejos_del_gris_medio).sqrt();
    let sc = 1.0 + 0.045 * c;
    let sh = 1.0 + 0.015 * c * t;
    // Lo que se corrige en los azules.
    let zona_azul = 30.0 * (-((h - 275.0) / 25.0).powi(2)).exp();
    let c7 = c.powi(7);
    let rt = -(2.0 * zona_azul).to_radians().sin() * 2.0 * (c7 / (c7 + 25f64.powi(7))).sqrt();

    let dl = (otro.l - uno.l) / sl;
    let dc = (c2 - c1) / sc;
    let dh = 2.0 * (c1 * c2).sqrt() * (giro / 2.0).to_radians().sin() / sh;
    (dl * dl + dc * dc + dh * dh + rt * dc * dh).sqrt()
}

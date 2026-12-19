# Retos mal etiquetados a propósito

Tres retos que pasan la validación rápida (los campos están bien escritos) pero **mienten** sobre
lo que dirá `rustc`. Son el criterio de éxito del *spike* S5: `cargo xtask contenido --verificar`
tiene que cazar los tres con un mensaje claro. La prueba `xtask/tests/mal_etiquetados.rs` lo
comprueba en cada `cargo test`.

| Reto | La mentira |
|---|---|
| `R05.91` | Código de error equivocado: declara E0505 y `rustc` da E0382 |
| `R05.92` | Salida equivocada: declara «ron añejo» dos veces y la segunda línea es «ron» |
| `R05.93` | «Compila» falso: declara que compila y no compila (E0382) |

No forman parte del contenido del juego. Para verlo a mano:

```powershell
cargo xtask contenido --verificar --raiz xtask/tests/mal-etiquetados --sin-instantaneas
```

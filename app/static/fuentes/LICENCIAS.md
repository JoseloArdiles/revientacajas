# Licencias de las fuentes

Las tres fuentes de esta carpeta tienen la licencia **SIL Open Font License 1.1**: libre, también
para uso comercial. El texto completo de cada una está al lado, en `OFL-archivo.txt`,
`OFL-besley.txt` y `OFL-recursive.txt`, tal como viene en el repositorio de origen.

Ninguna de las tres declara un *Reserved Font Name* (la primera línea de su `OFL.txt` solo trae el
copyright), así que la versión recortada puede conservar el nombre de la familia (plan 5.4.2).

| Archivo | Familia | Autores | Origen |
|---|---|---|---|
| `archivo.woff2` | Archivo | The Archivo Project Authors (Omnibus-Type) | `ofl/archivo/Archivo[wdth,wght].ttf` |
| `besley.woff2` | Besley | The Besley Project Authors (Owen Earl, indestructible type) | `ofl/besley/Besley[wght].ttf` |
| `recursive-codigo.woff2` | Recursive | The Recursive Project Authors (Arrow Type, Stephen Nixon) | `ofl/recursive/Recursive[CASL,CRSV,MONO,slnt,wght].ttf` |

Los TTF salen del repositorio oficial [google/fonts](https://github.com/google/fonts), en el commit
`ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9`, y se comprueban con su SHA-256.

## Cambios respecto al original

La OFL permite modificar las fuentes. Estas lo están, todas con `fontTools`, por el guion
`herramientas/fuentes/generar.py`, que las vuelve a generar idénticas byte a byte:

- **Ejes variables recortados o fijados** a lo que usa el juego: Archivo, peso de 400 a 700 y anchura
  de 75 a 100; Besley, peso de 400 a 800; Recursive, `MONO 1`, `CRSV 0`, `slnt 0`, peso de 420 a
  600 y `CASL` de 0 a 1.
- **Subconjunto de caracteres** (latín para el español) y de características OpenType, sin
  *hinting*.
- **Recursive:** el carácter `0` apunta al glifo del cero con barra (`zero.slash`, el de la
  característica `zero`), para que el cero nunca se confunda con la O.

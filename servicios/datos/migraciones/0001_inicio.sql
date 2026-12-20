-- servicios/datos/migraciones/0001_inicio.sql
-- La base de los datos de uso (plan maestro 6.11.6, «Esquema de la base»). Sin columnas para IP,
-- país, navegador ni hora del reloj: no hay dónde guardarlos. Sin índices extra: cada índice cuesta
-- una escritura más por fila.

CREATE TABLE sesion (
  id             TEXT    PRIMARY KEY,  -- número de sesión (32 cifras hexadecimales)
  dia            TEXT    NOT NULL,     -- día UTC en que llegó su primer lote (AAAA-MM-DD)
  esquema        INTEGER NOT NULL,
  consentimiento INTEGER NOT NULL,     -- versión del texto aceptado
  plataforma     TEXT    NOT NULL,     -- web | escritorio
  juego          TEXT    NOT NULL,
  contenido      TEXT    NOT NULL,
  inicio         TEXT,                 -- JSON del hecho «inicio» (H01)
  lotes          INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;                       -- sin rowid: una escritura por fila, no dos (medido en S12)

CREATE TABLE hecho (
  dia    TEXT    NOT NULL,             -- el de su sesión: el borrado por fecha recorre solo lo viejo
  sesion TEXT    NOT NULL,
  n      INTEGER NOT NULL,
  t      INTEGER NOT NULL,
  tipo   TEXT    NOT NULL,
  reto   TEXT,                         -- solo en «rueda»: acelera las consultas por reto
  datos  TEXT    NOT NULL,             -- el resto del hecho, en JSON ya validado
  PRIMARY KEY (dia, sesion, n)
) WITHOUT ROWID;

-- Tope diario de la cuenta (regla 9 del Worker): filas escritas y sesiones nuevas de cada día UTC.
-- El Cron borra los días de hace más de 7.
CREATE TABLE cupo (
  dia      TEXT    PRIMARY KEY,
  filas    INTEGER NOT NULL DEFAULT 0,
  sesiones INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;

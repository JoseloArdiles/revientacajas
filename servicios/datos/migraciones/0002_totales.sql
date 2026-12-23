-- servicios/datos/migraciones/0002_totales.sql
-- Los totales de cada mes, para no perder lo aprendido cuando los hechos caducan a los 180 días (plan
-- maestro 6.11.6, WE07). Sin número de sesión: ya no se puede saber de quién era cada cuenta.
--
-- Una fila por cuenta, y no una columna por cuenta: así un valor nuevo no obliga a migrar la base.

CREATE TABLE total_mensual (
  mes      TEXT    NOT NULL,           -- AAAA-MM
  reto     TEXT    NOT NULL,
  revision INTEGER NOT NULL,
  tipo     TEXT    NOT NULL,           -- T01 a T14, montaje
  nivel    TEXT    NOT NULL,           -- N1, N2, N3, J
  clase    TEXT    NOT NULL,           -- resultado | primera | pista | eleccion | malentendido | tiempo
  valor    TEXT    NOT NULL,           -- «acierto», «[2]», un malentendido, o segundos de 15 en 15
  cuenta   INTEGER NOT NULL,
  PRIMARY KEY (mes, reto, revision, clase, valor)
) WITHOUT ROWID;

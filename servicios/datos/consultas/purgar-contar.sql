-- Antes de purgar: cuánto se va a borrar. Con la versión «%», las de todas las versiones.
SELECT
  (SELECT count(*) FROM sesion WHERE dia = '{dia}' AND juego LIKE '{juego}') AS sesiones,
  (SELECT count(*) FROM hecho WHERE dia = '{dia}' AND sesion IN
    (SELECT id FROM sesion WHERE dia = '{dia}' AND juego LIKE '{juego}')) AS hechos;

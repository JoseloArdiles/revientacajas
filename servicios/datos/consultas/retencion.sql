-- Lo que ya se tendría que haber borrado: de antes del día límite. Las cuentas deben dar 0.
SELECT
  (SELECT count(*) FROM hecho WHERE dia < '{dia}') AS hechos,
  (SELECT count(*) FROM sesion WHERE dia < '{dia}') AS sesiones,
  (SELECT min(dia) FROM hecho) AS primer_dia;

-- Los hechos de las sesiones de un día, cada uno con el puesto de su sesión (el de sesiones-del-dia.sql).
SELECT s.orden AS orden, h.n AS n, h.t AS t, h.tipo AS tipo, h.datos AS datos
FROM (SELECT id, row_number() OVER (ORDER BY id) AS orden FROM sesion WHERE dia = '{dia}') AS s
JOIN hecho AS h ON h.dia = '{dia}' AND h.sesion = s.id
ORDER BY s.orden, h.n;

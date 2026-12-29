-- Lo que se acierta cada reto a la primera, sumando los meses desde el de un día.
SELECT reto, revision, min(mes) AS desde, max(mes) AS hasta,
  coalesce(sum(cuenta) FILTER (WHERE valor = 'acierto'), 0) AS aciertos, sum(cuenta) AS casos
FROM total_mensual
WHERE clase = 'primera' AND mes >= substr('{dia}', 1, 7)
GROUP BY reto, revision
ORDER BY reto, revision;

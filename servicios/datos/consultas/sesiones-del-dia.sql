-- Las sesiones de un día. El número de sesión no sale de la base: solo su puesto entre las de ese día.
SELECT row_number() OVER (ORDER BY id) AS orden, plataforma, juego, inicio
FROM sesion
WHERE dia = '{dia}'
ORDER BY orden;

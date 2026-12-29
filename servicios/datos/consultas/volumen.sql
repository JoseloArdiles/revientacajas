-- Las filas y las sesiones nuevas de los últimos días, para vigilar las cuotas.
SELECT dia, filas, sesiones FROM cupo WHERE dia >= '{dia}' ORDER BY dia;

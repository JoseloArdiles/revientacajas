-- La única que borra: quita lo que llegó un día, si fue basura o abuso (R58).
DELETE FROM hecho WHERE dia = '{dia}' AND sesion IN
  (SELECT id FROM sesion WHERE dia = '{dia}' AND juego LIKE '{juego}');
DELETE FROM sesion WHERE dia = '{dia}' AND juego LIKE '{juego}';

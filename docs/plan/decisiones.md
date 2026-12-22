# Mis decisiones

Respuestas a las decisiones del usuario (U01 a U19) del apartado 7.12 de
[`PLAN_MAESTRO.md`](../PLAN_MAESTRO.md#712-decisiones-que-debes-tomar) y de la tabla f.1 de
[`canon.md`](canon.md#f-decisiones-que-debe-tomar-el-usuario). Lo que no aparece aquí sigue
pendiente.

## Grupo 1: antes del 8 de enero de 2027

| Id | Mi decisión | Fecha | Por qué (opcional) |
|---|---|---|---|
| U01 | (a) Código «MIT o Apache-2.0» y contenido didáctico CC BY-SA 4.0, con los fragmentos de código de los retos bajo la licencia del código | 16-12-2026 | |
| U06 | *Squash* | 16-12-2026 | |
| U02 | 20 h por semana | 16-12-2026 | |
| U03 | (a) Paradas 0 a 2: prólogo, Casilleros y Mercado | 16-12-2026 | |
| U04 | (b) Datos anónimos opcionales, con un Worker y una base de datos | 16-12-2026 | |
| U05 | (c) El dominio principal (`revientacajas.joseardiles.online`) ya en H1 | 16-12-2026 | |
| Canon f.2 | Sin cambios: acepto las diez decisiones que el canon ya tomó (7.12.4) | 16-12-2026 | |

## Notas

- U01, U02, U03 y U06 coinciden con la recomendación del plan: el calendario de referencia
  (20 h por semana) y el alcance del MVP no cambian.
- U04 y U05 eligen una opción distinta de la recomendada. La versión 1.2 del plan ya las incorpora:
  los datos de uso, en el apartado 6.11.6 (pantallas en 4.11.8); el cambio de dominio, en el 6.11.5.

## Tareas de la Fase P que salen de U04 y U05

| Tarea | Pregunta | Mi respuesta | Fecha |
|---|---|---|---|
| FP15 | Dirección de contacto para la privacidad | Mi correo personal. La dirección exacta se escribe en la política de privacidad (P37) al redactarla en DO07, y entonces queda pública | 18-12-2026 |
| FP15 | Quién revisa la política de privacidad antes del 30-04-2027 (autoridad peruana o especialista) | La autoridad peruana (consulta enviada como tarde el 15-03-2027). La parte de la UE queda abierta (riesgo R59) | 18-12-2026 |
| FP15 | Edad mínima para compartir datos de uso | 16 años, con la casilla «Tengo 16 años o más» sin marcar | 18-12-2026 |
| FP14 | ¿Usas Cloudflare Access para las versiones internas? (pide registrar un método de pago en Zero Trust, sin cobro) | No. Las versiones internas se prueban solo en local, en mi equipo; la ronda R1 también. `workers.dev` solo para pruebas técnicas sin personas | 18-12-2026 |

## Conflictos y reglas que cierran la Fase P (FP12 y FP13)

Opciones y motivos en [`propuestas-fase-p.md`](propuestas-fase-p.md). En las seis elegí la opción A,
la recomendada.

| Id | Mi decisión | Fecha |
|---|---|---|
| K97 | El MVP sube a 73 retos (17 + 28 + 28), para que cada ranura tenga dos variantes. El banco pasa a 557 retos y 580 piezas evaluables | 18-12-2026 |
| K103 | La taquilla de la estación cuenta como caja 1 del prólogo: el prólogo tiene 4 cajas, como las demás paradas | 18-12-2026 |
| FP13, regla 1 | Apruebo la lista de llaves `C00.1` a `C00.9` tal cual, con las precisiones a, b y c (R00.2 en la segunda hucha, reto de C00.8 por elegir, C00.2 como llave secundaria de C00.3 y un acierto que sube también las secundarias) | 18-12-2026 |
| FP13, regla 2 | La placa del prólogo usa el formato de siempre: «Caja 1 de 4: La taquilla de la estación» | 18-12-2026 |
| FP13, regla 3 | El silenciador se gasta al probar la combinación, acierte o falle; con «No lo sé todavía» no se gasta | 18-12-2026 |
| FP13, regla 4 | Una parada convalidada se ve con el disco sin rellenar, sus cajas reales y un sello propio | 18-12-2026 |

## Revisión 1.4 (18-12-2026)

Opciones y motivos en el apartado C de [`propuestas-fase-p.md`](propuestas-fase-p.md). En las cinco
elegí la opción A, la recomendada.

| Id | Mi decisión | Fecha |
|---|---|---|
| K129 | Las seis insignias que piden acertar sin pistas en un momento concreto se quedan; ninguna exige jugar sin pistas en toda la partida | 18-12-2026 |
| K130 | Un fallo (o «No lo sé todavía») no baja las llaves secundarias del reto, pero adelanta su repaso a mañana | 18-12-2026 |
| K131 | «No lo sé todavía» cuenta como uno de los dos fallos seguidos que traen el refuerzo de Reme | 18-12-2026 |
| K132 | El *crate* se explica como «el Ayuntamiento entero», el edificio, como en la lámina L13 | 18-12-2026 |
| K133 | R02.6 pasa a llamarse «El casillero que no existe»; «taquilla» queda para la estación y la consigna | 18-12-2026 |

## Tareas de la Fase P que decido no hacer (18-12-2026)

| Tarea | Mi decisión | Fecha |
|---|---|---|
| FP6, autenticación en dos pasos | No la activo. El resto de FP6 (fusión con *squash*, `main` protegida, entornos y Dependabot) está hecho | 18-12-2026 |
| FP9, probadores | No recluto probadores. No hay rondas con principiantes ajenos: las pruebas con quien empieza de cero las hago yo, que estoy aprendiendo Rust desde cero | 18-12-2026 |
| FP10, registro de horas | No llevo registro de horas. El avance se mide por hitos terminados, no por horas | 18-12-2026 |
| Revisión del plan | Hecha: apruebo el canon y las secciones ajustadas (FP3, FP11) | 18-12-2026 |
| FP8, Windows Sandbox | Activado el 18-12-2026 (falta reiniciar el equipo) | 18-12-2026 |

## Tras los *spikes* de H0 (revisión 1.7, 21-12-2026)

Preguntas y propuestas de [`spikes/ajustes-aplicados.md`](spikes/ajustes-aplicados.md). En el plan se
citan como [usuario rev. 1.7]. En todas elegí la opción recomendada, menos en la apertura corta.

| Tema | Mi decisión | Fecha |
|---|---|---|
| U12, encargos del taller con `examples/` | (A) A WebAssembly sin red, con el módulo `azar` en lugar de `rand` (tras S10) | 20-12-2026 |
| Movimiento reducido del sistema (S3) | El juego empieza en Reducidas | 21-12-2026 |
| Apertura corta (S6) | Una secuencia propia, en lugar de los fotogramas 1 a 9 | 21-12-2026 |
| Luz de día de la caja (S6) | La decido al verla en pantalla | Pendiente |
| Tono del dial (S6) | Se ajusta el marfil en Blender | 21-12-2026 |
| Notas a lápiz (S11) | Un archivo de fuente aparte, con la primera lámina que las use | 21-12-2026 |
| Cursivas de Archivo y Besley (S11) | Basta la inclinada del navegador | 21-12-2026 |
| Etapas 09 a 14 en los encargos (S10) | El límite de tamaño cuenta solo el código | 21-12-2026 |
| Atraco de la fase 6 (S10) | Todos los turnos de una vez | 21-12-2026 |
| U17, recordatorio de repaso (S9) | Lo decido al empezar H2 | Pendiente |
| Columnas de los retos (S5) | Como el validador: 60 sin aviso y 72 como máximo | 21-12-2026 |
| Correcciones del canon (S8 y S12) | Las dos: los tokens `granate-texto` y `sobre-granate`, y el `id` de distrito con `[0-9]` | 21-12-2026 |

## Grupo 2 y 3: más adelante

Pendientes, cada una con su fecha en el apartado 7.12.3 del plan (U07 a U19, sin U12, que está arriba,
ni U13, sin objeto).

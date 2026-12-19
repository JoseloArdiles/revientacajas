<#
Crea las etiquetas de issues y los hitos (milestones) del proyecto en GitHub.
Es la tarea FP7 de la Fase P (docs/PLAN_MAESTRO.md, apartado 7.3).

Qué necesita:
  - GitHub CLI (`gh`) con la sesión iniciada: `gh auth status` debe decir «Logged in».

Cómo se usa, desde la carpeta del repositorio:
  powershell -ExecutionPolicy Bypass -File herramientas\configurar-github.ps1 -Prueba
      Solo enseña lo que haría, sin cambiar nada.
  powershell -ExecutionPolicy Bypass -File herramientas\configurar-github.ps1
      Lo hace de verdad.

Se puede ejecutar más de una vez: las etiquetas que ya existen se actualizan (color y
descripción) y los hitos que ya existen se saltan. No borra nada, tampoco las etiquetas que
GitHub crea por defecto (bug, documentation...).
#>
param(
    [switch]$Prueba,
    [string]$Repo = "JoseloArdiles/revientacajas"
)

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

# Etiquetas: nombre, color (hexadecimal sin #) y descripción (como mucho 100 caracteres).
$etiquetas = @(
    # Áreas de trabajo (plan maestro 7.5.1)
    @("area/nucleo",         "1d76db", "Núcleo de Rust (NR): crates/nucleo y nucleo-web"),
    @("area/motor",          "1d76db", "Motor didáctico (ME): crates/memoria, el modelo de las láminas"),
    @("area/taller",         "1d76db", "Taller (TA): compilar y probar en escritorio"),
    @("area/herramientas",   "1d76db", "Herramientas (XT): xtask"),
    @("area/interfaz",       "1d76db", "Interfaz (AP): app/ en Svelte y TypeScript"),
    @("area/visual",         "1d76db", "Visualizaciones (VI): láminas y minijuegos"),
    @("area/contenido",      "1d76db", "Contenido (CO): retos, guiones y fichas en contenido/"),
    @("area/arte",           "1d76db", "Arte 2D y 3D (A2, A3)"),
    @("area/audio",          "1d76db", "Audio (AU)"),
    @("area/accesibilidad",  "1d76db", "Accesibilidad (AC)"),
    @("area/escritorio",     "1d76db", "Versión de escritorio (ES)"),
    @("area/web",            "1d76db", "Versión web y despliegue (WE)"),
    @("area/ci",             "1d76db", "Integración continua (CI)"),
    @("area/pruebas",        "1d76db", "Pruebas (QA)"),
    @("area/documentacion",  "1d76db", "Documentación y plan (DO)"),
    @("area/datos-uso",      "1d76db", "Datos de uso opcionales (decisión U04)"),
    @("area/clasico",        "1d76db", "Juego de terminal original y etapas 01 a 14"),

    # Escalera de contribución (plan maestro, apartado de la escalera)
    @("peldaño-1",           "0e8a16", "Escribir un reto en TOML (lo aprendido en el prólogo)"),
    @("peldaño-2",           "0e8a16", "Escribir un plan del Jefe o una explicación"),
    @("peldaño-3",           "0e8a16", "Añadir un tipo de insignia (enum y match)"),
    @("peldaño-4",           "0e8a16", "Añadir un tipo de reto"),
    @("peldaño-5",           "0e8a16", "Añadir una operación del motor didáctico"),
    @("peldaño-6",           "0e8a16", "Trabajar en el taller"),
    @("peldaño-7",           "0e8a16", "Trabajar en la interfaz (otra disciplina: Svelte y TypeScript)"),
    @("puente",              "0e8a16", "Tarea puente (A a D): Rust pequeño que encaja con lo aprendido en las paradas"),
    @("buena-primera-tarea", "7057ff", "Preparada con contexto, pasos y cómo comprobarla"),

    # Gravedad de los defectos (plan maestro 7.6)
    @("G1",                  "b60205", "Enseña algo falso, pierde la partida, bloquea el avance o fallo de seguridad"),
    @("G2",                  "d93f0b", "Funciona mal pero hay alternativa; texto confuso; presupuesto superado"),
    @("G3",                  "fbca04", "Defecto menor"),
    @("G4",                  "c5def5", "Idea o mejora"),
    @("bloqueante",          "b60205", "Impide cerrar el hito en el que está"),
    @("enseña-algo-falso",   "b60205", "El contenido enseña algo incorrecto sobre Rust (siempre G1)"),

    # Rondas con principiantes (plan maestro 7.6.8)
    @("piloto-R0",           "5319e7", "Hallazgo de tu ronda 0"),
    @("piloto-R1",           "5319e7", "Hallazgo de la ronda 1 con principiantes (MVP)"),
    @("piloto-R2",           "5319e7", "Hallazgo de la ronda 2 con principiantes"),
    @("piloto-R3",           "5319e7", "Hallazgo de la ronda 3 con principiantes"),
    @("piloto-R4",           "5319e7", "Hallazgo de la ronda 4 con principiantes")
)

# Hitos: título, fecha prevista (AAAA-MM-DD, escenario de 20 h por semana) y descripción.
$hitos = @(
    @("H0 Spikes",                          "2027-02-05", "Doce prototipos (S1 a S12) que miden si la técnica aguanta. Plan maestro 7.4.2"),
    @("H1a La consigna",                    "2027-03-26", "El prólogo jugable, versión interna. Plan maestro 7.4.3"),
    @("H1 MVP La primera noche (v0.1.0)",   "2027-05-28", "Paradas 0 a 2 publicadas en el dominio principal. Plan maestro 7.4.4"),
    @("H2 Alfa El Puerto (v0.2.0)",         "2027-10-29", "Paradas 0 a 6. Plan maestro 7.4.5"),
    @("H3 Beta por entregas (v0.3 a v0.6)", "2028-09-29", "Todas las paradas y el Banco Central. Plan maestro 7.4.6"),
    @("H4 Candidata (v0.9.0)",              "2028-11-24", "Pulido y congelación. Plan maestro 7.4.7"),
    @("H5 Versión 1.0 (v1.0.0)",            "2028-12-15", "Publicación de la 1.0. Plan maestro 7.4.8")
)

function Ejecutar([string[]]$argumentos) {
    if ($Prueba) {
        Write-Host "  (prueba) gh $($argumentos -join ' ')"
        return
    }
    & gh @argumentos | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "gh falló: gh $($argumentos -join ' ')" }
}

& gh auth status 2>$null | Out-Null
if ($LASTEXITCODE -ne 0) { throw "GitHub CLI no tiene la sesión iniciada. Ejecuta primero: gh auth login" }

Write-Host "Etiquetas en $Repo ($($etiquetas.Count)):"
foreach ($e in $etiquetas) {
    Write-Host "  $($e[0])"
    Ejecutar @("label", "create", $e[0], "--repo", $Repo, "--color", $e[1], "--description", $e[2], "--force")
}

Write-Host "Hitos en $Repo ($($hitos.Count)):"
$existentes = & gh api "repos/$Repo/milestones?state=all&per_page=100" --jq ".[].title"
if ($LASTEXITCODE -ne 0) { throw "No se pudo leer la lista de hitos" }
foreach ($h in $hitos) {
    if ($existentes -contains $h[0]) {
        Write-Host "  $($h[0]): ya existe, se salta"
        continue
    }
    Write-Host "  $($h[0]) (fecha prevista $($h[1]))"
    Ejecutar @("api", "repos/$Repo/milestones", "--method", "POST",
        "-f", "title=$($h[0])", "-f", "due_on=$($h[1])T23:59:59Z", "-f", "description=$($h[2])")
}

if ($Prueba) { Write-Host "Prueba terminada: no se ha cambiado nada." }
else { Write-Host "Hecho. Revisa en https://github.com/$Repo/labels y https://github.com/$Repo/milestones" }

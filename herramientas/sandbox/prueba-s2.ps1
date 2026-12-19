# Prueba del spike S2 dentro de Windows Sandbox (un Windows limpio, sin Rust ni Build Tools).
$ErrorActionPreference = 'Continue'
$entrada = 'C:\Users\WDAGUtilityAccount\Desktop\entrada'
$res = 'C:\Users\WDAGUtilityAccount\Desktop\resultados'
Start-Transcript -Path "$res\registro.txt" -Force
"Inicio: $(Get-Date -Format o)"
"Windows: $((Get-CimInstance Win32_OperatingSystem).Caption) $((Get-CimInstance Win32_OperatingSystem).Version)"
"link.exe en el PATH (Build Tools): $([bool](Get-Command link.exe -ErrorAction SilentlyContinue))"
"cl.exe en el PATH: $([bool](Get-Command cl.exe -ErrorAction SilentlyContinue))"
"Visual Studio instalado: $(Test-Path 'C:\Program Files\Microsoft Visual Studio')"
"rustc en el PATH antes: $([bool](Get-Command rustc -ErrorAction SilentlyContinue))"

# 1. Instalar el juego en silencio y medir lo instalado.
$instalador = Get-ChildItem "$entrada\*setup.exe" | Select-Object -First 1
"Instalador: $($instalador.Name) $([math]::Round($instalador.Length/1MB,1)) MB"
$t = Measure-Command { Start-Process $instalador.FullName -ArgumentList '/S' -Wait }
"Instalación silenciosa: $([math]::Round($t.TotalSeconds,1)) s"
$exe = Get-ChildItem "$env:LOCALAPPDATA\Revientacajas","$env:ProgramFiles\Revientacajas" -Filter *.exe -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Name -notlike 'uninstall*' } | Select-Object -First 1
"Programa instalado: $($exe.FullName) $([math]::Round($exe.Length/1MB,1)) MB"

# 2. Arrancar el juego instalado y comprobar que abre su ventana.
$app = Start-Process $exe.FullName -PassThru
Start-Sleep -Seconds 12
$p = Get-Process -Id $app.Id -ErrorAction SilentlyContinue
"La app sigue abierta: $([bool]$p) · ventana: '$($p.MainWindowTitle)' · memoria: $([int]($p.WorkingSet64/1MB)) MB"
Stop-Process -Id $app.Id -ErrorAction SilentlyContinue

# 3. Arrancar la prueba del taller ANTES de instalar Rust (como el juego abierto).
$prueba = Start-Process "$entrada\prueba_sandbox.exe" -ArgumentList "--esperar `"$res\rustup-listo.txt`" --salida `"$res\informe-taller.txt`"" -PassThru -WindowStyle Minimized
Start-Sleep -Seconds 3

# 4. Instalar Rust como lo haría un principiante, sin Visual Studio.
$rustupInit = "$env:TEMP\rustup-init.exe"
Invoke-WebRequest 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' -OutFile $rustupInit -UseBasicParsing
$t = Measure-Command { & $rustupInit -y --profile minimal --default-toolchain stable 2>&1 | Out-File "$res\rustup-init.txt" }
"rustup-init: $([math]::Round($t.TotalSeconds,1)) s"
New-Item "$res\rustup-listo.txt" -ItemType File -Force | Out-Null

# 5. Esperar a que la prueba del taller termine.
$prueba | Wait-Process -Timeout 1800 -ErrorAction SilentlyContinue
"Fin: $(Get-Date -Format o)"
Stop-Transcript
New-Item "$res\fin.txt" -ItemType File -Force | Out-Null

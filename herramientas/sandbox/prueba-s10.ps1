# Prueba del spike S10 («Taller ampliado») dentro de Windows Sandbox: un Windows limpio, sin Rust ni
# Build Tools. Instala Rust como lo haría un principiante (sin Visual Studio), prepara el taller y
# pasa los casos de S10 con prueba_sandbox_s10.exe. Los resultados quedan en la carpeta compartida
# y, al final, se crea fin.txt para que quien lanzó el Sandbox sepa que ha terminado.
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
# Que el archivo exista: si el programa no lo abre, es por el aislamiento y no porque falte.
"C:\Windows\win.ini existe: $(Test-Path 'C:\Windows\win.ini')"

# 1. Instalar Rust como un principiante, sin Visual Studio.
$rustupInit = "$env:TEMP\rustup-init.exe"
Invoke-WebRequest 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' -OutFile $rustupInit -UseBasicParsing
$t = Measure-Command { & $rustupInit -y --profile minimal --default-toolchain stable 2>&1 | Out-File "$res\rustup-init.txt" }
"rustup-init: $([math]::Round($t.TotalSeconds,1)) s"

# 2. «Preparar el taller»: el objetivo wasm32-wasip1.
$rustup = "$env:USERPROFILE\.cargo\bin\rustup.exe"
$t = Measure-Command { & $rustup target add wasm32-wasip1 2>&1 | Out-File "$res\rustup-target.txt" }
"rustup target add wasm32-wasip1: $([math]::Round($t.TotalSeconds,1)) s"
"rustc: $(& "$env:USERPROFILE\.cargo\bin\rustc.exe" --version)"

# 3. Los casos de S10.
$antes = Get-Date
$p = Start-Process "$entrada\prueba_sandbox_s10.exe" -ArgumentList "--salida `"$res\informe-s10.txt`"" -PassThru -Wait -NoNewWindow -RedirectStandardError "$res\prueba-errores.txt"
"prueba_sandbox_s10: código de salida $($p.ExitCode) en $([math]::Round(((Get-Date) - $antes).TotalSeconds,1)) s"

"Fin: $(Get-Date -Format o)"
Stop-Transcript
New-Item "$res\fin.txt" -ItemType File -Force | Out-Null

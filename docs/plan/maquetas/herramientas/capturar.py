"""Hace las capturas de las maquetas con Microsoft Edge sin interfaz (headless).

Uso:
    python capturar.py              # todas
    python capturar.py portada      # solo las que contienen «portada» en el nombre

Las capturas van a ../capturas/. Cada captura usa un perfil temporal propio para que los
ajustes guardados en localStorage no se mezclen con los del navegador de verdad, y al terminar
se cierra Edge (sin interfaz puede quedarse vivo y bloquear la captura siguiente).
"""
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
RAIZ = Path(__file__).resolve().parent.parent
SALIDA = RAIZ / "capturas"

ESCRITORIO = (1440, 900)
MOVIL = (390, 844)

# (nombre de la captura, archivo, parámetros, tamaño)
CAPTURAS = []
for tema in ("noche", "dia"):
    CAPTURAS += [
        (f"portada-{tema}", "portada.html", f"tema={tema}", ESCRITORIO),
        (f"plano-{tema}", "plano.html", f"tema={tema}", ESCRITORIO),
        (f"plano-hotel-{tema}", "plano.html", f"tema={tema}&partida=hotel", ESCRITORIO),
        (f"reto-pregunta-{tema}", "reto-compila.html", f"tema={tema}&elige=0", ESCRITORIO),
        (f"reto-fallo-{tema}", "reto-compila.html", f"tema={tema}&estado=fallo", ESCRITORIO),
        (f"reto-fallo-completo-{tema}", "reto-compila.html", f"tema={tema}&estado=fallo", (1440, 1500)),
        (f"lamina-{tema}", "lamina-ownership.html", f"tema={tema}&paso=2", ESCRITORIO),
        (f"logros-{tema}", "logros.html", f"tema={tema}" + ("&sel=lector" if tema == "dia" else ""), ESCRITORIO),
        (f"logros-completo-{tema}", "logros.html", f"tema={tema}", (1440, 1400)),
        (f"ajustes-{tema}", "ajustes.html", f"tema={tema}", ESCRITORIO),
        (f"ajustes-completo-{tema}", "ajustes.html", f"tema={tema}", (1440, 2200)),
    ]
# Móvil (390 px de ancho): una de cada pantalla, alternando modos
CAPTURAS += [
    ("movil-portada-noche", "portada.html", "tema=noche", (390, 1400)),
    ("movil-plano-dia", "plano.html", "tema=dia", (390, 1900)),
    ("movil-reto-fallo-noche", "reto-compila.html", "tema=noche&estado=fallo", (390, 2600)),
    ("movil-reto-pregunta-dia", "reto-compila.html", "tema=dia&elige=2", (390, 1500)),
    ("reto-acierto-dia", "reto-compila.html", "tema=dia&estado=acierto", (1440, 900)),
    ("movil-lamina-dia", "lamina-ownership.html", "tema=dia&paso=3", (390, 1700)),
    ("movil-logros-noche", "logros.html", "tema=noche", (390, 1900)),
    ("movil-ajustes-dia", "ajustes.html", "tema=dia", (390, 2400)),
]
# Extras: movimiento reducido, contraste alto y otros pasos
CAPTURAS += [
    ("lamina-paso4-noche", "lamina-ownership.html", "tema=noche&paso=4", ESCRITORIO),
    ("lamina-reducido-dia", "lamina-ownership.html", "tema=dia&paso=5&mov=reducido", ESCRITORIO),
    ("portada-apunta-insignias-noche", "portada.html", "tema=noche&apunta=insignias", ESCRITORIO),
    ("indice-noche", "index.html", "tema=noche", (1440, 1500)),
    ("reto-fallo-contraste-alto-noche", "reto-compila.html", "tema=noche&estado=fallo&contraste=alto", ESCRITORIO),
    ("plano-daltonismo-dia", "plano.html", "tema=dia&daltonismo=si&contraste=alto", ESCRITORIO),
    ("lamina-texto-150-dia", "lamina-ownership.html", "tema=dia&paso=3&escala=1.5", (1440, 1300)),
    ("portada-auto-sin-parametros", "portada.html", "", ESCRITORIO),
]
# Añadidas en la tarea FP3 (ajuste al canon 1.2)
CAPTURAS += [
    ("movil-portada-dia", "portada.html", "tema=dia", (390, 1400)),
    ("portada-escritorio-dia", "portada.html", "tema=dia&plataforma=escritorio", ESCRITORIO),
    ("reto-casi-dia", "reto-compila.html", "tema=dia&estado=casi", ESCRITORIO),
]


def cerrar_edge(perfil: str) -> None:
    """Cierra los procesos de Edge que usan este perfil.

    Edge sin interfaz puede quedarse vivo después de hacer la captura; si no se cierra, el
    siguiente arranque se le entrega y no escribe nada.
    """
    nombre = Path(perfil).name
    subprocess.run(
        ["powershell", "-NoProfile", "-Command",
         "Get-CimInstance Win32_Process -Filter \"name='msedge.exe'\" | "
         f"Where-Object {{ $_.CommandLine -like '*{nombre}*' }} | "
         "ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }"],
        capture_output=True,
    )


def capturar(nombre: str, archivo: str, parametros: str, tamano: tuple) -> bool:
    ancho, alto = tamano
    destino = SALIDA / f"{nombre}.png"
    if destino.exists():
        destino.unlink()
    movil = ancho < 500
    if movil:
        # Edge sin interfaz no baja de ~490 px de ventana: se usa un marco de 390 px y se recorta.
        url = (Path(__file__).resolve().parent / "movil.html").as_uri() + f"?src={archivo}&h={alto}" + ("&" + parametros if parametros else "")
        ventana = (520, alto)
    else:
        url = (RAIZ / archivo).as_uri() + ("?" + parametros if parametros else "")
        ventana = (ancho, alto)
    # Un perfil temporal por captura: los ajustes guardados en localStorage no se mezclan
    # entre capturas ni con los del navegador de verdad.
    perfil = tempfile.mkdtemp(prefix="edge-capturas-")
    orden = [
        EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
        f"--user-data-dir={perfil}", f"--window-size={ventana[0]},{ventana[1]}",
        "--virtual-time-budget=8000", f"--screenshot={destino}", url,
    ]
    proceso = subprocess.Popen(orden, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    # Se espera a que el archivo exista y deje de crecer (como mucho 90 s).
    inicio, anterior = time.time(), -1
    while time.time() - inicio < 90:
        time.sleep(1)
        if destino.exists():
            tam = destino.stat().st_size
            if tam > 0 and tam == anterior:
                break
            anterior = tam
    cerrar_edge(perfil)
    proceso.kill()
    time.sleep(1)
    shutil.rmtree(perfil, ignore_errors=True)
    if not destino.exists():
        print(f"FALLO  {nombre}")
        return False
    if movil:
        from PIL import Image
        with Image.open(destino) as im:
            im.load()
            im.crop((0, 0, ancho, alto)).save(destino)
    print(f"ok  {destino.name}", flush=True)
    return True


def main() -> None:
    filtro = sys.argv[1] if len(sys.argv) > 1 else ""
    SALIDA.mkdir(exist_ok=True)
    fallos = [nombre for nombre, archivo, parametros, tamano in CAPTURAS
              if filtro in nombre and not capturar(nombre, archivo, parametros, tamano)]
    if fallos:
        sys.exit(f"Fallaron {len(fallos)} capturas: {', '.join(fallos)}")


if __name__ == "__main__":
    main()

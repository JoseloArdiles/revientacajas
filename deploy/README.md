# Publicar Revientacajas en la web

El juego se juega en **https://revientacajas.joseardiles.online**.

## Cómo funciona

```
Navegador del jugador
   │  HTTPS
   ▼
Cloudflare (DNS de joseardiles.online, certificado HTTPS, protección)
   │  Cloudflare Tunnel (conexión SALIENTE desde el servidor: no hay puertos abiertos)
   ▼
Servidor Oracle Cloud "revientacajas" (Ubuntu 24.04, VM.Standard.E2.1.Micro, Always Free)
   │  cloudflared  →  http://localhost:7681
   ▼
ttyd (terminal web, solo escucha en la propia máquina)
   │  una partida nueva por cada visitante
   ▼
/usr/local/bin/revientacajas  (usuario "juego", sin privilegios)
```

## Actualizar el juego después de cambiar el código

1. Sube tus cambios a GitHub (`git push`).
2. Conéctate al servidor y ejecuta el script de actualización:

```powershell
ssh -i $HOME\.ssh\oracle_revientacajas ubuntu@129.80.175.242 "sudo bash /opt/revientacajas/deploy/actualizar.sh"
```

## Instalar desde cero en otro servidor Ubuntu

1. `sudo bash deploy/instalar.sh` compila el juego y activa el servicio `revientacajas-web`.
2. Instala `cloudflared` desde el repositorio oficial (https://pkg.cloudflare.com).
3. `sudo cloudflared tunnel login` abre un enlace: autoriza la zona en el panel de Cloudflare.
4. `sudo cloudflared tunnel create revientacajas`
5. Crea `/etc/cloudflared/config.yml` (copia antes el `.json` de credenciales a `/etc/cloudflared/`):

```yaml
tunnel: <ID-DEL-TUNEL>
credentials-file: /etc/cloudflared/<ID-DEL-TUNEL>.json
ingress:
  - hostname: revientacajas.joseardiles.online
    service: http://localhost:7681
  - service: http_status:404
```

6. `sudo cloudflared tunnel route dns revientacajas revientacajas.joseardiles.online`
7. `sudo cloudflared service install`

## Comandos útiles en el servidor

| Qué | Comando |
|-----|---------|
| Estado del juego | `systemctl status revientacajas-web` |
| Estado del túnel | `systemctl status cloudflared` |
| Registros del juego | `journalctl -u revientacajas-web -f` |
| Reiniciar el juego | `sudo systemctl restart revientacajas-web` |

## Seguridad

- El servidor no expone el juego por ningún puerto: solo `cloudflared` sale hacia Cloudflare.
- ttyd escucha únicamente en `lo` (la propia máquina).
- El servicio `ttyd` que trae Ubuntu (que ofrece un inicio de sesión del sistema) está desactivado y bloqueado (`systemctl mask ttyd`).
- El juego corre con el usuario `juego`, sin shell, con el sistema de archivos en solo lectura y límites de memoria y procesos.
- Las credenciales del túnel (`/etc/cloudflared/*.json` y `/root/.cloudflared/cert.pem`) están solo en el servidor. Nunca las subas a GitHub.

## El aviso del modo clásico

El servicio no abre el juego directamente: ejecuta `deploy/aviso-terminal.sh`, que enseña
`deploy/aviso.txt`, espera a que se pulse Intro y abre la partida. **Si ese archivo no existe, no hay
aviso** y la partida empieza como siempre. Los dos textos de la mudanza ya están escritos:

| Cuándo | Qué se hace, en una PR |
|---|---|
| Al estrenar `revientacajas-terminal` | Copiar `deploy/avisos/antes.txt` a `deploy/aviso.txt` |
| El día que la web nueva ocupa el dominio principal | Copiar `deploy/avisos/despues.txt` a `deploy/aviso.txt` |
| Uno o dos meses después | Borrar `deploy/aviso.txt` |

Con la PR fusionada, `actualizar.sh` lo pone en marcha. El guion y el aviso se leen del repositorio
(`/opt/revientacajas`), no de una copia. Antes de la primera vez, comprueba en el servidor que el usuario
del juego puede leerlos: `sudo -u juego test -r /opt/revientacajas/deploy/aviso-terminal.sh && echo bien`.

## Comprobar los dominios

```bash
bash deploy/comprobar-dominios.sh antes      # el principal sigue con el juego de terminal
bash deploy/comprobar-dominios.sh despues    # el principal ya tiene la web nueva
```

Solo mira, no cambia nada. Se puede ejecutar en el servidor o en Git Bash. Los pasos de la mudanza están
en el plan maestro (6.11.5).

## Registro de cambios de dominio

Se rellena con el ensayo general y con cada cambio de verdad.

| Fecha y hora | Qué se hizo | Segundos de corte | Incidencias |
|---|---|---|---|

## Foto de partida del dominio (18-12-2026)

Estado antes de mudar el modo de terminal a `revientacajas-terminal` y publicar la web en
`revientacajas.joseardiles.online` (tarea FP14 del plan; plan maestro 6.11.5, fase 0). Se tomó solo
leyendo, sin cambiar nada. La copia completa, con los registros DNS y el `config.yml`, está fuera del
repositorio, en tu carpeta privada `Documentos\revientacajas-privado\`.

- **Servidor:** Ubuntu 24.04.5, `cloudflared` 2026.12.0, ttyd 1.7.4. El túnel tiene una sola regla:
  `revientacajas.joseardiles.online` → `http://localhost:7681`, y el resto → 404.
- **DNS:** `revientacajas` es el registro del túnel, con proxy. Hay 6 registros en total.
- **Zona (plan Free):**
  - SSL Full, TLS 1.3 activado y TLS mínimo 1.0.
  - **Always Use HTTPS apagado** y **HSTS apagado**.
  - Bot Fight Mode, Rocket Loader y Always Online apagados.
  - **Email Address Obfuscation encendido**.
  - **La inyección automática de Web Analytics está encendida**.
- **`workers.dev`:** la cuenta todavía no tiene subdominio. Se crea solo la primera vez que se abre
  «Workers & Pages».
- **Menos tráfico:** de 11 a 23 UTC (6:00 a 18:00 en Lima), según solo 3 días de datos y casi todos
  de pruebas propias. Hay que repetir la medida antes del cambio de dominio.

Antes de publicar la web hay que apagar Email Address Obfuscation y la inyección de Web Analytics
para ese nombre (plan 6.11.5 y 6.11.6).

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

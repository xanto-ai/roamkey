---
title: Ejecutar RoamKey desde la línea de comandos o como servicio en segundo plano
description: Los comandos de roamkey para la ventana, la interfaz de línea de comandos y el modo demonio, los puertos del firewall, el servicio de systemd y dónde están los registros.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre la línea de comandos, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Al ejecutar `roamkey` se abre la ventana. `roamkey cli` da acceso a los comandos de la interfaz de línea de comandos, y `roamkey daemon` mantiene RoamKey en ejecución en segundo plano sin ventana, por ejemplo como servicio de systemd. RoamKey siempre escribe su registro en un archivo, así que queda constancia incluso cuando se inició sin terminal.

## Abrir la ventana

De forma predeterminada se abre la interfaz GTK al ejecutar `roamkey`. Los pasos a partir de ahí están en [Cómo configurar RoamKey](/docs/getting-started/): abre RoamKey en cada equipo, pulsa **Usar como equipo principal** en el que tiene el teclado y el ratón, y arrastra cada equipo que reconozcas de la sección **Equipos pendientes de añadir** a la disposición.

Si la detección no encuentra un equipo, añádelo por su dirección IP en **Configuración**; consulta [Añadir un equipo](/docs/adding-a-computer/#add-a-computer-by-ip-address). Las huellas digitales autorizadas se pueden guardar en el archivo de configuración; consulta [El archivo de configuración](/docs/configuration/).

Para iniciar sin la ventana principal, ejecuta `roamkey --hidden`; consulta [Abrir al iniciar sesión](/docs/installation/#launch-at-login).

## Interfaz de línea de comandos

Pasa `cli` como argumento para acceder a la interfaz de línea de comandos. Para ver los comandos disponibles:

```sh
roamkey cli help
```

![Tres comandos escritos en una terminal: roamkey cli help, roamkey firewall y roamkey daemon](/media/terminal-commands.webp)

Para ver cómo se usa un comando concreto:

```sh
roamkey cli <cmd> help
```

No hay ningún equivalente en la línea de comandos para añadir o descartar un equipo nuevo; eso se hace en la ventana del equipo principal.

Un límite conocido: en Windows, un comando enviado con `roamkey cli` puede perderse.

## Modo demonio

RoamKey puede iniciarse en modo demonio para que siga en ejecución en segundo plano, por ejemplo en un servicio de systemd. Usa el subcomando `daemon`:

```sh
roamkey daemon
```

## En Windows

`roamkey.exe` es una aplicación gráfica, así que solo escribe en el terminal cuando le das algo que hacer: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Un `roamkey.exe` a secas escrito en un símbolo del sistema queda en silencio y desacoplado, de modo que cerrar ese terminal no cierra la aplicación. Define `ROAMKEY_LOG_LEVEL` (por ejemplo, con el valor `debug`) para que un inicio gráfico escriba su registro en el terminal de todos modos.

Como en cualquier programa gráfico de Windows, el símbolo del sistema vuelve de inmediato y no espera a que termine el comando.

Con solo `roamkey daemon` en ejecución, no se muestran los avisos de Windows, porque son globos de la bandeja de la aplicación RoamKey.

## Firewall y puertos

Si un equipo sigue sin aparecer, comprueba que el puerto UDP `4252` (o el que hayas elegido) esté abierto en tu firewall. Copiar archivos y texto largo entre equipos también necesita abierto el mismo número de puerto para TCP. La detección automática necesita además que el multicast (mDNS) circule por la red local.

En Windows, RoamKey añade la regla del firewall por sí mismo; consulta [Instalar RoamKey](/docs/installation/#windows). En Linux, ejecuta `sudo roamkey firewall`. Con ufw o firewalld añade la regla por sí mismo; con nftables o iptables solo muestra el comando, y lo ejecutas tú. Abre solo UDP. Para el texto largo, permite también tú mismo el mismo número de puerto por TCP.

## Servicio de systemd

Para iniciar RoamKey automáticamente con una sesión gráfica, usa el [archivo de servicio de systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) del código fuente. Copia el archivo en `~/.config/systemd/user/` y activa el servicio:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Comprueba que `ExecStart=/usr/bin/roamkey daemon` en el archivo apunte al binario `roamkey` real. Cámbialo si el binario no está en `/usr/bin`, por ejemplo cuando lo instalaste a mano.

Elegir **Salir de RoamKey** en la bandeja de Linux detiene el servicio de usuario en ejecución sin desactivarlo. Por eso un servicio activado vuelve a iniciarse automáticamente con la siguiente sesión gráfica.

## Registros

RoamKey siempre escribe su registro en un archivo además de en stderr. Así hay un registro que consultar incluso cuando la aplicación se inició desde el Dock, el Finder, un elemento de inicio de sesión o el menú Inicio, donde stderr se descarta.

| Sistema | Directorio |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (por defecto `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

El servicio en segundo plano escribe `roamkey.log` y la ventana escribe `roamkey-gui.log`. Cada archivo rota a los 20 MiB y conserva tres generaciones anteriores (`roamkey.log.1` es la más reciente), de modo que los registros nunca ocupan más de unos 160 MiB en total. Los fallos graves van a `panic.log` en el mismo directorio; en Windows es `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Dos variables de entorno cambian esto:

- `ROAMKEY_LOG_LEVEL` define el filtro, con la sintaxis de `env_logger`. El valor predeterminado es `info`, más `debug` para el código que gestiona el cruce de un borde y el traspaso (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` desactiva el archivo y escribe el registro solo en stderr.

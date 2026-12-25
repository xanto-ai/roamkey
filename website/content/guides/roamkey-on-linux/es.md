---
title: "Usar RoamKey en Linux: Wayland, X11 y compilación desde el código fuente"
description: Qué hace RoamKey en Linux con Wayland y con X11, qué todavía no funciona allí y cómo compilarlo desde el código fuente, ya que no hay paquete.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey funciona en Linux, pero todavía no hay paquete, así que se compila desde el código fuente. Con Wayland, un equipo con Linux puede controlar otros equipos y ser controlado. Con X11 solo puede ser controlado. El texto del portapapeles funciona. La copia de archivos todavía no se admite en Linux, y organizar varios equipos no se ha probado allí.

## Qué funciona en Linux

| Función | En Linux |
| --- | --- |
| Controlar otros equipos | Con Wayland; no con X11 |
| Ser controlado | Con Wayland y con X11 |
| Texto del portapapeles | Sí |
| Copiar y arrastrar archivos | Todavía no |
| Organizar varios equipos | Todavía no se ha probado |
| Instalador o paquete | Ninguno; compilar desde el código fuente |

La misma tabla para los tres sistemas está en [Compatibilidad con sistemas operativos](/docs/os-support/).

![Un solo teclado y un solo ratón, conectados al equipo con Windows del centro, controlan también un portátil Mac y un equipo con Linux; una disposición de varios equipos con Linux aún no se ha probado](/media/three-systems.webp)

## Con Wayland

Se admiten estos escritorios:

- GNOME 45 o posterior
- KDE Plasma 6.1 o posterior
- La mayoría de los compositores basados en wlroots, entre ellos Sway 1.8 o posterior, Hyprland y Wayfire

RoamKey elige por sí solo cómo leer y reproducir la entrada, según el escritorio. En GNOME y KDE Plasma usa libei y, para reproducir la entrada, también puede usar el portal `RemoteDesktop` del escritorio. En los compositores wlroots usa el protocolo layer-shell para leer la entrada y los protocolos de puntero y teclado virtuales de wlroots para reproducirla.

Tres problemas conocidos:

- **Teclas modificadoras en compositores wlroots.** Un compositor wlroots sin compatibilidad con libei, cuando es el equipo controlado, solo gestiona las teclas modificadoras Ctrl, Mayús, Alt y Super si el equipo que envía la entrada usa el método layer-shell. Con otro emisor, estas teclas no funcionan.
- **Wayfire.** Usa una versión reciente y añade `shortcuts-inhibit` a la lista de complementos en la configuración de Wayfire. Sin él, RoamKey no puede leer la entrada.
- **Organizar varios equipos.** El lienzo, el cruce de varios equipos seguidos y las fichas con fondo de pantalla no se han probado en Linux. Puede que no funcionen allí como se describe.

## Con X11

Con X11, RoamKey puede reproducir la entrada pero no leerla. En la práctica, un equipo con X11 puede ser controlado por un equipo principal que ejecute macOS, Windows o Linux con Wayland, y su propio teclado y ratón no pueden pasar a otros equipos. Leer la entrada con X11 está en la hoja de ruta y no está hecho.

## Compilarlo desde el código fuente

RoamKey todavía no está en los repositorios de paquetes de Arch, Fedora ni nixpkgs. Necesitas Rust y los paquetes de desarrollo de GTK 4 y libadwaita. Después, un solo comando lo compila y lo instala:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

El programa queda en `~/.cargo/bin`. Los nombres de los paquetes para Debian y Ubuntu, Arch, Fedora y Nix están en [Compilar desde el código fuente](/docs/building-from-source/).

## Después de compilar

- **Iniciarlo.** Ejecuta `roamkey`. Se abre la ventana y los pasos son los mismos que en los demás sistemas: consulta [Primeros pasos](/docs/getting-started/).
- **Firewall.** RoamKey usa el puerto UDP 4252, salvo que hayas elegido otro, y el mismo número de puerto por TCP para el texto largo. Ejecuta `sudo roamkey firewall`. Con ufw o firewalld añade la regla por sí mismo; con nftables o iptables solo muestra el comando, y lo ejecutas tú. Abre solo UDP. Para el texto largo, permite también tú mismo el mismo número de puerto por TCP.
- **Inicio al iniciar sesión.** RoamKey se registra para iniciarse al iniciar sesión, con un archivo en `~/.config/autostart/`. Una copia que se ejecuta desde el directorio `target` de una copia del código fuente nunca se registra.
- **Sin ventana.** `roamkey daemon` ejecuta RoamKey en segundo plano, por ejemplo como servicio de usuario de systemd. Consulta [Línea de comandos](/docs/command-line/).
- **Configuración y registros.** El archivo de configuración es `~/.config/roamkey/config.toml` y el registro está en `~/.local/state/roamkey/`. Consulta [Configuración](/docs/configuration/).

## Qué todavía no funciona

- **Archivos.** Un equipo con Linux no participa en la copia ni en el arrastre de archivos. El teclado, el ratón y el texto del portapapeles funcionan como de costumbre. En la configuración de los otros equipos, **Enviar archivos** y **Recibir archivos** no se pueden usar con un equipo con Linux: aparecen atenuados.
- **Texto largo, todavía sin probar.** Copiar texto de más de unos pocos kilobytes es nuevo y todavía no se ha probado en Linux. También tiene algunos límites que solo se aplican a Linux. Están enumerados en [Sincronización del portapapeles](/docs/clipboard-sync/#long-text).
- **Ser el equipo principal con X11.** Consulta más arriba.
- **Un paquete.** Todavía no hay paquete para Linux y RoamKey no se actualiza solo. Para actualizar, cierra RoamKey, compila la nueva versión e instálala sobre la anterior. Usa la misma versión en todos los equipos.
- **Algunos textos en tu idioma.** La entrada de escritorio existe solo en inglés, alemán y chino simplificado.

Varias partes de RoamKey todavía no se han probado en Linux. Si algo no funciona en tu escritorio, [abre una incidencia en GitHub](https://github.com/xanto-ai/roamkey/issues) e indica tu distribución, tu escritorio y si la sesión es Wayland o X11. Ahora mismo, los informes desde escritorios Linux son los que más ayudan.

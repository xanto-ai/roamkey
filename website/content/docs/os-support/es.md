---
title: "RoamKey en macOS, Windows y Linux: qué funciona en cada sistema"
description: Qué sistemas y escritorios de Linux admite RoamKey, qué puede hacer cada uno, los problemas conocidos y el backend que RoamKey usa en cada escritorio.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre los sistemas compatibles, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey funciona en macOS, Windows y Linux. macOS y Windows tienen instalador; en Linux se compila desde el código fuente. En Linux, un equipo puede ser el equipo principal en los escritorios Wayland compatibles, pero en X11 solo puede ser controlado. Copiar archivos funciona en macOS y Windows y todavía no se admite en Linux. No hay versión para teléfonos ni tabletas.

## Qué funciona en cada sistema

| Función | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Controlar otros equipos | Sí | Sí | Wayland; X11 no |
| Ser controlado | Sí | Sí | Wayland y X11 |
| Texto del portapapeles | Sí | Sí | Sí |
| Copiar y arrastrar archivos | Sí | Nuevo, necesita pruebas | Todavía no |
| Organizar varios equipos | Sí | Sí | Todavía no probado |

La sincronización del portapapeles abarca texto sin formato de hasta 100 MiB por copia, y archivos. Las imágenes y el texto enriquecido no se sincronizan.

![Un solo teclado y un solo ratón, conectados al equipo con Windows del centro, controlan también un portátil Mac y un equipo con Linux; una disposición de varios equipos con Linux aún no se ha probado](/media/three-systems.webp)

## Sistemas y escritorios compatibles

- **macOS**: el instalador necesita Apple silicon y macOS 15 o posterior. En un Mac con Intel, compila RoamKey desde el código fuente.
- **Windows**: el instalador necesita Windows 10 de 64 bits o posterior.
- **Linux**: GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores basados en wlroots, incluidos Sway 1.8 o posterior, Hyprland y Wayfire. Todavía no hay paquete para Linux; consulta [Compilar RoamKey desde el código fuente](/docs/building-from-source/).

La instalación se describe en [Instalar RoamKey](/docs/installation/).

## Problemas conocidos

- **X11** solo tiene emulación de entrada por ahora. Un equipo con X11 solo puede usarse como receptor: puede ser controlado, pero no puede controlar otros equipos.
- **Sway y otros compositores basados en wlroots.** Los compositores sin libei en el lado receptor no gestionan por ahora los eventos de teclas modificadoras en el cliente. Las teclas Ctrl, Shift, Alt y Super no funcionan entonces cuando el equipo emisor no usa el backend `layer-shell`.
- **Wayfire.** Usa una versión reciente de [Wayfire](https://github.com/WayfireWM/wayfire) (debe ser posterior al 23 de octubre) y añade `shortcuts-inhibit` a la lista de plugins de tu configuración de Wayfire. Si no, la captura de entrada no funciona.
- **Windows.** El cursor del ratón es invisible al enviar entrada a un sistema Windows si no hay un ratón real conectado a ese equipo.
- **Organizar equipos.** El lienzo, el cruce por varios equipos y las fichas con fondo de pantalla todavía no se han probado en Linux y pueden no funcionar allí como se describe. Los demás límites de la disposición están en [Organiza tus equipos](/docs/arranging-computers/#limits).
- **Texto largo.** Copiar texto de más de unos pocos kilobytes es nuevo. Hasta ahora solo se ha probado en macOS, todavía no en Windows ni en Linux, y en Linux tiene algunos límites propios; consulta [Texto largo](/docs/clipboard-sync/#long-text).
- **Archivos.** Los límites de copiar y arrastrar archivos están en [Copiar y arrastrar archivos](/docs/copying-files/).

## Teléfonos y tabletas

RoamKey es software de escritorio para macOS, Windows y Linux. No hay versión para teléfonos ni tabletas.

## Backends de captura y emulación

Para enviar eventos, un equipo necesita un backend de captura de entrada. Para recibirlos, necesita un backend de emulación de entrada y uno de captura de entrada. RoamKey elige automáticamente un backend adecuado, según el entorno de escritorio o el compositor activo.

### Emulación de entrada

| Escritorio | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Sí | | | | | |
| Wayland (KDE) | | Sí | Sí | | | |
| Wayland (GNOME) | | Sí | Sí | | | |
| Windows | | | | Sí | | |
| macOS | | | | | Sí | |
| X11 | | | | | | Sí |

- `wlroots` usa los protocolos [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) y [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). La mayoría de los compositores basados en wlroots los tienen.
- `libei` usa [libei](https://gitlab.freedesktop.org/libinput/libei). Está disponible en GNOME 45 o posterior y KDE Plasma 6.1 o posterior.
- `xdp` usa el [portal de escritorio remoto de freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Está disponible en GNOME y Plasma.
- `x11`, `windows` y `macos` son los backends para sesiones X11, Windows y macOS.

### Captura de entrada

| Escritorio | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Sí | | | | |
| Wayland (KDE) | Sí | Sí | | | |
| Wayland (GNOME) | | Sí | | | |
| Windows | | | Sí | | |
| macOS | | | | Sí | |
| X11 | | | | | Todavía no |

- `layer-shell` crea una ventana de un píxel de ancho en los bordes de las pantallas para capturar el cursor, mediante el [protocolo layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` usa [libei](https://gitlab.freedesktop.org/libinput/libei). Está disponible en GNOME 45 o posterior y KDE Plasma 6.1 o posterior.
- `windows` y `macos` son los backends de captura de entrada en Windows y macOS.
- La captura con `x11` todavía no está disponible; se está trabajando en ello.
- En Hyprland, RoamKey prefiere automáticamente la captura con `layer-shell`, porque allí la conexión o desconexión de monitores en caliente puede perturbar la captura a través del portal. Una selección explícita de backend sigue teniendo prioridad.
- Los equipos con la versión actual intercambian su disposición completa de monitores. Entrar en una pantalla, volver de ella y colocar el cursor siguen entonces los bordes exteriores reales, también cuando los monitores están escalonados o en coordenadas negativas. Los equipos más antiguos siguen usando un rectángulo alrededor de todas las pantallas.
- En `layer-shell`, cuando RoamKey devuelve el puntero a este equipo como alternativa local, coloca el cursor en el borde actual de la pantalla después de liberar el bloqueo del puntero, si el compositor admite entrada de puntero virtual. Otros compositores usan la sugerencia de posición del bloqueo del puntero.

---
title: ¿Qué KVM de software funcionan en Wayland?
description: Comparación actual de RoamKey, Deskflow, Lan Mouse, Input Leap y Barrier en Wayland, con requisitos de compositores y limitaciones conocidas.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey muestra ordenadores Linux, macOS y Windows alrededor de un host
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland es una familia de sesiones de compositor, así que «compatible con Wayland» no garantiza el mismo resultado en todos los escritorios. La guía pública de RoamKey 0.19.2 menciona GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores wlroots, incluidos Sway 1.8 o posterior, Hyprland y Wayfire. También registra límites para X11, Sway y Wayfire[^rk].

![RoamKey muestra Linux Desk sobre el host Studio Mac, con ordenadores Windows a izquierda y derecha y un Mac mini debajo](/media/window-cross.en.webp)

## Comparación actual

La tabla recoge lo que dicen las páginas oficiales de cada proyecto el 2027-01-01. «No verificado» significa que la página consultada no hace una afirmación clara sobre esa columna. No significa que la función no pueda funcionar.

| Programa | Entrada de Wayland | Condiciones o límites | Portapapeles en Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Sí | GNOME 45+, KDE Plasma 6.1+ y la mayoría de compositores wlroots, incluidos Sway 1.8+, Hyprland y Wayfire. X11 solo recibe entradas. Sway y algunas sesiones wlroots pueden perder modificadores; Wayfire necesita una versión reciente y `shortcuts-inhibit`. | No verificado |
| Deskflow[^deskflow] | Sí | Su README dice que `libei` y `libportal` habilitan Wayland. Los paquetes Linux requieren `libei` 1.3+ y `libportal` 0.8+; algunas funciones pueden faltar o fallar. | No verificado |
| Lan Mouse[^lan] | Sí | Su matriz incluye backends wlroots, KDE y GNOME. X11 solo recibe entradas. Wayfire necesita una versión reciente y `shortcuts-inhibit`; las sesiones wlroots sin el backend necesario pueden perder modificadores. | No verificado |
| Input Leap[^input] | Añadido en v3.0.0 | La nota de versión anuncia soporte de Wayland y advierte que XWayland no funcionará correctamente. El repositorio está archivado[^inputarchive]. | No verificado |
| Barrier[^barrier] | No verificado | Su README describe Wayland como un objetivo futuro y dice que a finales de 2021 no había fecha prevista de finalización. | No verificado |

## Qué significa el soporte de Wayland de RoamKey

RoamKey puede recibir entradas en X11, pero la guía pública no describe X11 como una sesión emisora. Para un escritorio Wayland, la guía enumera GNOME 45+, KDE Plasma 6.1+ y la mayoría de compositores wlroots como compatibles. Una sesión Sway u otra wlroots sin el soporte `libei` necesario en el receptor puede perder eventos de Control, Shift, Alt o Super cuando el dispositivo emisor no usa el backend `layer-shell`. Wayfire necesita una versión reciente y el complemento `shortcuts-inhibit` en su configuración[^rk].

La misma guía dice que el lienzo, el paso por varios ordenadores y las tarjetas de fondo de pantalla aún no se han probado en Linux. Comprueba esas partes en tu propio escritorio, aunque el teclado y el ratón se reenvíen correctamente. El comportamiento del portapapeles específicamente en Wayland también aparece como **No verificado** en esta comparación.

![Un portátil Mac, una pantalla Windows y un terminal Linux se controlan con un solo teclado y ratón](/media/three-systems.webp)

## En qué se diferencian las otras opciones

- **Deskflow** documenta Wayland mediante `libei` y `libportal` y especifica las versiones de bibliotecas Linux. Su README también advierte que algunas funciones de Wayland pueden faltar o fallar[^deskflow].
- **Lan Mouse** publica una matriz de backends. Incluye captura de entrada wlroots, `libei` para GNOME y KDE y un portal de escritorio remoto para emulación de entrada. Su backend X11 figura como solo receptor y sus instrucciones para Wayfire incluyen `shortcuts-inhibit`[^lan].
- **Input Leap** anunció el soporte de Wayland en v3.0.0 y avisó sobre XWayland. El repositorio está archivado, así que comprueba la versión que piensas instalar y no des por hecho que habrá correcciones posteriores[^input][^inputarchive].
- **Barrier** sigue describiendo Wayland como trabajo futuro en su README. La página no ofrece una lista actual de compositores compatibles, por lo que esta comparación marca su entrada de Wayland como **No verificado**[^barrier].

## ¿Cuál deberías probar primero?

- Si tu escritorio es GNOME 45+, KDE Plasma 6.1+ o un compositor wlroots de la lista, compara las limitaciones de RoamKey con la matriz de Lan Mouse. Ambos proyectos documentan caminos de Wayland y condiciones específicas del compositor[^rk][^lan].
- Si quieres una configuración basada en `libei` y `libportal`, Deskflow documenta esas dependencias y sus problemas conocidos de Wayland[^deskflow].
- Si ya tienes una compilación Input Leap v3.0.0, sus notas cubren Wayland y advierten sobre XWayland. El repositorio archivado aconseja comprobar la compilación exacta en vez de suponer mantenimiento continuo[^input][^inputarchive].
- Si Wayland es obligatorio, el README de Barrier no ofrece hoy un camino compatible en el que puedas confiar[^barrier].

Ningún programa de esta tabla transmite la pantalla del otro ordenador. Comparten entradas por red, así que el compositor y los permisos de captura de cada equipo siguen decidiendo el resultado. Para RoamKey, instala la misma versión pública en todos los ordenadores y empieza con la [guía de Linux](/guides/roamkey-on-linux/). La [comparación de Mac y Windows](/compare/free-software-kvm-for-mac-and-windows/) trata otra pareja de sistemas.

[^rk]: RoamKey public guide for version 0.19.2, OS support and caveats, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow README, Wayland FAQ and Linux requirements, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan Mouse README, OS support and detailed backend matrix, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Input Leap v3.0.0 release notes, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Input Leap repository archive notice, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier README, Wayland FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.

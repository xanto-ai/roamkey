---
title: Comparativa entre RoamKey y Deskflow
description: RoamKey y Deskflow son gratuitos y de código abierto. Esta página compara sistemas, portapapeles, cifrado, puesta en marcha y mantenimiento, con fuentes sobre Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey y Deskflow son programas gratuitos y de código abierto que comparten un teclado y un ratón, y Deskflow, como RoamKey, cifra la conexión de forma predeterminada[^dreadme]. La diferencia principal es alcance frente a puesta en marcha. Deskflow enumera más sistemas, incluidos FreeBSD y los Mac con Intel, e indica compatibilidad de red con Input Leap, Barrier y Synergy 1[^dreadme]. RoamKey encuentra solo los demás equipos y tiene instaladores firmados para macOS y Windows. Deskflow es para quien necesita esos sistemas o esa compatibilidad. RoamKey es para quien tiene Mac, PC con Windows y escritorios Linux con Wayland y no quiere escribir direcciones.

![RoamKey: El puntero pasa de un Mac a un equipo con Windows, allí se escribe texto con el mismo teclado y el puntero vuelve](/media/mac-windows.webp)

## Lado a lado

| | RoamKey | Deskflow |
| --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. Sin nivel de pago. | Gratuito y de código abierto, bajo GPL-2.0 con una excepción de OpenSSL[^dreadme]. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente: GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores basados en wlroots. Con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | Windows 10 v1809 o superior. macOS 13 o superior para las compilaciones del proyecto para Apple silicon; macOS 12 o superior para Mac con Intel o compilaciones locales. Linux necesita libei 1.3+ y libportal 0.8+ para el servidor y el cliente, y Qt 6.7+ para la interfaz; para los sistemas que no cumplen esto, el README sugiere Flatpak. FreeBSD tiene compatibilidad oficial. Wayland es compatible, con la nota "Some features may be unavailable or broken on Wayland"[^dreadme]. |
| Cuenta o hardware especial | Sin cuenta. El equipo principal es el que tiene el teclado y el ratón conectados. | No verificado. Las páginas que leímos no mencionan ni una cuenta ni hardware especial. |
| Portapapeles y archivos | Texto sin formato, hasta 100 MiB por copia. Archivos y carpetas en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | Se admite compartir el portapapeles[^dreadme]. Un ajuste limita el tamaño del portapapeles, en megabytes, y otro desactiva compartirlo[^dconfig]. Las notas de la v1.27.0 enumeran compatibilidad con el portapapeles en Wayland[^d127]. Qué formatos, como texto e imágenes: No verificado. Copiar o arrastrar archivos: No verificado. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. Cada equipo tiene su propio certificado. | El cifrado TLS está activado de forma predeterminada[^dreadme]. El ajuste `tlsEnabled` tiene el valor predeterminado `true`[^dconfig]. |
| Puesta en marcha | Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Los demás se encuentran solos; arrastra cada uno a la disposición. Los instaladores están firmados, y la aplicación de macOS está notarizada por Apple. | Una interfaz y un archivo de configuración de texto sin formato; al cliente se le da la dirección IP o el nombre de host del servidor[^dconfig]. Sin detección automática, y el proyecto no tiene intención de desarrollarla, según una página de la wiki marcada como exacta a octubre de 2024[^forks]. Puede ejecutarse desde la línea de comandos sin la interfaz[^dwiki]. El README dice que macOS marca las aplicaciones sin firmar como dañadas, porque el proyecto no usa un certificado de Apple para la notarización, y que Windows necesita que el Microsoft Visual C++ Redistributable esté instalado por separado[^dreadme]. Organizar los equipos arrastrando: No verificado. |
| Mantenimiento | Versión 0.19.2, publicada el 2026-12-25. La primera versión pública fue la 0.19.0, del 2026-12-22. RoamKey no se actualiza solo. | Última versión v1.27.0, publicada el 2026-10-01[^dlatest]. Una compilación preliminar continua, "Continuous v1.27.0.38", tiene fecha 2026-12-23[^dreleases]. El repositorio no está archivado, y su último envío es del 2026-12-23[^drepo]. |

## Cuándo es mejor Deskflow

- **Necesitas un sistema que RoamKey no cubre.** Deskflow nombra Windows, macOS, Linux y sistemas derivados de BSD, admite oficialmente FreeBSD y admite Mac con Intel desde macOS 12[^dreadme]. RoamKey tiene instaladores solo para Mac con Apple silicon y Windows de 64 bits.
- **Algunos de tus equipos ya ejecutan un programa relacionado.** Deskflow desde la v1.17.0.96 es compatible en red con Input Leap, Barrier y Synergy 1; Synergy 3 todavía no es compatible[^dreadme]. Con RoamKey, todos los equipos tienen que ejecutar RoamKey.
- **No quieres compilar desde el código fuente en Linux.** Para los sistemas Linux que no cumplen sus requisitos de bibliotecas, el README de Deskflow sugiere el Flatpak[^dreadme]. RoamKey todavía no tiene paquete para Linux.
- **Quieres fijar tú el límite del portapapeles.** Deskflow tiene un ajuste para el límite de tamaño del portapapeles, contado en megabytes[^dconfig]. En RoamKey el límite del texto es fijo, de 100 MiB por copia, y el texto más largo no se envía.
- **Valoras una larga trayectoria.** Deskflow se creó por primera vez como Synergy en 2001 por Chris Schoeneman[^dreadme]. Es el proyecto original oficial de Synergy, que lo patrocina aportando código y apoyo económico[^drel].

## Cuándo es mejor RoamKey

- **No quieres escribir direcciones.** En RoamKey el equipo principal encuentra solo los demás equipos de la red local, y un equipo nuevo no recibe nada hasta que lo arrastras a la disposición. Según su wiki, Deskflow no tiene detección automática[^forks].
- **Quieres instaladores que se abren sin pasos adicionales.** La aplicación de RoamKey para macOS está firmada con un Developer ID y notarizada por Apple, y el instalador de Windows está firmado y no necesita permisos de administrador. Para Deskflow, consulta las notas sobre la notarización y sobre el Visual C++ Redistributable en su README[^dreadme].
- **Tus escritorios Linux usan Wayland.** RoamKey puede controlar y ser controlado con Wayland en GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores basados en wlroots, y el texto del portapapeles funciona allí. El README de Deskflow dice que Wayland es compatible y que algunas funciones pueden no estar disponibles o fallar en Wayland[^dreadme]. RoamKey tiene sus propios límites en Linux: todavía no copia archivos, y allí no se ha probado ni el texto largo ni organizar varios equipos.

![RoamKey: La ventana del equipo principal con un equipo conectado en el lienzo y, debajo, las tarjetas de dos equipos nuevos pendientes de añadir](/media/window-allow.en.webp)

## Cómo cambiar

Deskflow se configura con un servidor y clientes, y a cada cliente se le da la dirección del servidor[^dconfig]. RoamKey no tiene direcciones que introducir: eliges el equipo principal, que es el que tiene el teclado y el ratón, y él encuentra los demás.

1. Instala RoamKey en cada equipo, desde la [página de descarga](/download/) o, en Linux, [compilando desde el código fuente](/docs/building-from-source/).
2. Sigue [Primeros pasos](/docs/getting-started/): **Usar como equipo principal** y después arrastra los demás a la disposición.

Si no se encuentra un equipo, RoamKey también puede añadirlo por dirección IP; consulta [Añadir un equipo](/docs/adding-a-computer/). Los demás programas están en la [vista general](/compare/software-kvm-overview/).

[^dreadme]: Repositorio de Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositorio de Deskflow, documentación de configuración, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, notas de la versión v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki de Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki de Deskflow, página de inicio, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki de Deskflow, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: Interfaz de GitHub, última versión de Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: Interfaz de GitHub, versiones de Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: Interfaz de GitHub, repositorio de Deskflow, <https://api.github.com/repos/deskflow/deskflow>.

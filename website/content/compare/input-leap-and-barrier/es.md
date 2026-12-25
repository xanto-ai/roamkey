---
title: Comparativa entre RoamKey, Input Leap y Barrier
description: Input Leap está archivado y Barrier ya no se mantiene. Qué cubren ambos programas, con una fuente para cada afirmación, y qué hace RoamKey de otra manera.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier e Input Leap son programas gratuitos y de código abierto de la misma familia: Barrier se bifurcó del código de Synergy 1.9[^breadme], e Input Leap es una bifurcación de Barrier hecha por las personas que mantenían Barrier[^ilreadme]. La diferencia principal con RoamKey hoy es el mantenimiento. El repositorio de Input Leap se archivó el 26 de julio de 2026 y es de solo lectura[^ilreadme], y las notas de Barrier v2.4.0 dicen que Barrier ya no se mantiene[^b240]. Ambos siguen siendo una opción para quien ya los usa o tiene sistemas que los programas más nuevos no cubren. RoamKey es para quien monta algo nuevo con Mac, PC con Windows y escritorios Linux con Wayland actuales.

![RoamKey: Tres equipos con tres teclados y tres ratones; dos de los juegos dejan el escritorio, y uno basta para los tres equipos](/media/one-desk.webp)

## Lado a lado

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. | Gratuito y de código abierto. El archivo de licencia es la GNU GPL versión 2 con una exención que permite OpenSSL[^illicense]. | Gratuito y de código abierto. El archivo de licencia es la GNU GPL versión 2 con una excepción de OpenSSL[^blicense]. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente, para escritorios Wayland; con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | Windows 10 y 11; macOS 10.12 y posteriores; Linux; FreeBSD; OpenBSD. Sin Windows de 32 bits[^ilreadme]. La compatibilidad con Wayland llegó con la v3.0.0, con la nota de que XWayland no funcionará correctamente[^il300]. | Windows 7, 8, 8.1, 10 y 11; macOS, donde la interfaz necesita 10.12 Sierra o posterior; Linux; FreeBSD; OpenBSD. Sin Windows de 32 bits. Wayland no es compatible: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| Cuenta o hardware especial | Sin cuenta. El equipo principal es el que tiene el teclado y el ratón conectados. | No verificado. Las páginas que leímos no mencionan ninguno de los dos. | No verificado. Las páginas que leímos no mencionan ninguno de los dos. |
| Portapapeles y archivos | Texto sin formato, hasta 100 MiB por copia. Archivos y carpetas en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | Se admite compartir el portapapeles, pero actualmente no en Linux con Wayland. Arrastrar y soltar no funciona en Linux[^ilreadme]. La v3.0.0 añadió un límite de tamaño del portapapeles y, con X11, la conversión al copiar y pegar imágenes png, tiff, jpg y webp[^il300]. | Se admite compartir el portapapeles. Arrastrar y soltar no funciona en Linux[^breadme]. La v2.4.0 añadió `--drop-target`, que "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. | No verificado. El README y las notas de la versión que leímos no dicen si el cifrado está activado de forma predeterminada. | Desde la v2.4.0 el cifrado es el valor predeterminado en la línea de comandos: `--enable-crypto` pasó a ser el predeterminado y `--disable-crypto` lo desactiva. Las conexiones SSL se confirman con huellas digitales SHA256. La verificación de la identidad de los clientes está desactivada de forma predeterminada[^b240]. |
| Puesta en marcha | Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Los demás se encuentran solos; arrastra cada uno a la disposición, al lugar que ocupa en tu mesa. | En el servidor, arrastra una pantalla nueva a la cuadrícula; los nombres de las pantallas deben coincidir exactamente, incluidas mayúsculas y minúsculas. En el cliente, introduce la dirección IP del servidor, o usa Bonjour o la configuración automática cuando se te pida. `--config` carga un archivo de configuración[^ilreadme]. | Los mismos pasos: pantallas arrastradas a una cuadrícula en el servidor, la dirección IP del servidor o la configuración automática de Bonjour en el cliente, y `--config` para un archivo de configuración[^breadme]. |
| Mantenimiento | Versión 0.19.2, publicada el 2026-12-25. La primera versión pública fue la 0.19.0, del 2026-12-22. | La página del repositorio dice: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Última versión v3.0.3, publicada el 2025-06-13[^illatest]. Última confirmación en la rama predeterminada: 2025-11-27[^ilcommits]. | Las notas de la v2.4.0 dicen: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Última versión v2.4.0, publicada el 2021-11-01[^blatest]. Última confirmación en la rama predeterminada: 2022-02-04[^bcommits]. El repositorio en sí no está archivado[^brepo]. |

## Cuándo es mejor Input Leap o Barrier

- **Ya te funcionan.** Si tu configuración funciona hoy, nada te obliga a cambiar. Antes de depender de cualquiera de los dos durante años, lee el aviso de archivo de Input Leap[^ilreadme] y la nota de mantenimiento de Barrier[^b240] citados en la tabla.
- **Tienes un sistema antiguo.** Barrier enumera Windows 7, 8 y 8.1[^breadme], e Input Leap enumera macOS 10.12 y posteriores[^ilreadme]. Los instaladores de RoamKey necesitan Windows 10 de 64 bits o posterior, o macOS 15 o posterior con Apple silicon.
- **Usas FreeBSD u OpenBSD.** Ambos programas los enumeran[^ilreadme][^breadme]. RoamKey cubre macOS, Windows y Linux.
- **Quieres un paquete de tu distribución.** El README de Barrier remite a una lista de paquetes en muchas distribuciones[^breadme]. RoamKey todavía no tiene paquete para Linux y se compila desde el código fuente.
- **Copias imágenes con X11.** Input Leap v3.0.0 añadió la conversión de imágenes png, tiff, jpg y webp en el portapapeles con X11[^il300]. RoamKey sincroniza texto sin formato y archivos, no imágenes.

## Cuándo es mejor RoamKey

- **Quieres un programa con una versión actual.** RoamKey 0.19.2 se publicó el 2026-12-25. Para el estado de Input Leap y Barrier, consulta la fila de mantenimiento de arriba[^ilreadme][^b240].
- **Tu escritorio Linux usa Wayland.** RoamKey puede controlar y ser controlado con Wayland en GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores basados en wlroots, y el texto del portapapeles funciona en Linux. Barrier no admite Wayland[^breadme], e Input Leap actualmente no comparte el portapapeles en Linux con Wayland[^ilreadme].
- **No quieres escribir nombres de pantalla ni direcciones.** En RoamKey el equipo principal encuentra solo los demás equipos de la red local. Un equipo nuevo no recibe nada hasta que lo arrastras a la disposición.
- **Copias archivos entre un Mac y un PC con Windows.** RoamKey copia archivos y carpetas entre macOS y Windows; en Windows esto es nuevo y necesita más pruebas. Consulta [Copiar archivos](/docs/copying-files/).
- **Quieres cifrado sin interruptor.** RoamKey siempre cifra la entrada del teclado y del ratón con DTLS y los archivos con TLS. [Cifrado](/docs/encryption/) describe contra qué protege.

## Cómo cambiar

Si quieres mantenerte cerca de lo que tienes, mira primero Deskflow: su README afirma que Deskflow desde la v1.17.0.96 es compatible en red con Input Leap y Barrier[^dreadme]. Consulta [Comparativa entre RoamKey y Deskflow](/compare/deskflow/).

Con RoamKey, todos los equipos tienen que ejecutar RoamKey, así que todos cambian a la vez:

1. Instala RoamKey en cada equipo desde la [página de descarga](/download/).
2. Haz clic en **Usar como equipo principal** en el equipo que tiene el teclado y el ratón, y después arrastra cada uno de los demás a la disposición. [Primeros pasos](/docs/getting-started/) tiene los detalles.

No hacen falta nombres de pantalla: cada equipo aparece con su propio nombre. Todos los programas están en la [vista general](/compare/software-kvm-overview/).

![RoamKey: Tres equipos uno junto a otro en el lienzo, cada uno bajo su propio nombre, con el equipo principal en el centro](/media/window-three.en.webp)

[^ilreadme]: Repositorio de Input Leap, README y aviso de archivo, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositorio de Input Leap, archivo de licencia, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, notas de la versión v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: Interfaz de GitHub, última versión de Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: Interfaz de GitHub, confirmaciones de Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Repositorio de Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositorio de Barrier, archivo de licencia, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notas de la versión v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interfaz de GitHub, última versión de Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: Interfaz de GitHub, confirmaciones de Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: Interfaz de GitHub, repositorio de Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Repositorio de Deskflow, README, <https://github.com/deskflow/deskflow>.

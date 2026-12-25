---
title: "Mouse Without Borders y un Mac: cómo se compara RoamKey"
description: Mouse Without Borders forma parte de PowerToys, cuyos requisitos indican solo Windows. Cómo se compara con RoamKey en macOS, Windows y Linux, con fuentes.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders es una herramienta de Microsoft PowerToys, un conjunto de utilidades gratuitas y de código abierto de Microsoft[^pt]. Controla hasta cuatro equipos con un solo teclado y ratón[^mwb], y los requisitos del sistema de PowerToys indican solo Windows[^ptinstall]. RoamKey funciona en macOS, Windows y Linux. Si todos los equipos de la mesa usan Windows y son cuatro o menos, Mouse Without Borders es una buena opción[^mwb]. RoamKey es para mesas que también tienen un Mac o un equipo Linux, o más de cuatro equipos.

![RoamKey: El puntero pasa de un Mac a un equipo con Windows, allí se escribe texto con el mismo teclado y el puntero vuelve](/media/mac-windows.webp)

## Comparación directa

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. | Gratis y de código abierto, como parte de Microsoft PowerToys[^pt]. PowerToys tiene la licencia MIT[^ptlicense]. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente, para escritorios Wayland; con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | Windows 11, o Windows 10 versión 2004 (20H1, compilación 19041) o posterior, con procesador x64 o ARM64. Los requisitos indican solo Windows; la página no menciona macOS ni Linux[^ptinstall]. |
| Cuenta o hardware especial | Sin cuenta. El equipo principal es el que tiene el teclado y el ratón conectados. Sin límite en el número de equipos. | Si hace falta una cuenta: No verificado; la página no menciona ninguna. Dos equipos se vinculan con una clave de seguridad: se genera en un equipo y se introduce en el otro, junto con el nombre del primero. Hasta cuatro equipos[^mwb]. |
| Portapapeles y archivos | Texto sin formato, hasta 100 MiB por copia. Archivos y carpetas de cualquier tamaño en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | El portapapeles se comparte y los archivos se transfieren entre las máquinas. Los archivos se copian a través del portapapeles, con un límite de 100 MB. Copiar y pegar funciona con un solo archivo, y también arrastrar y soltar, que no funciona con archivos de red. Las carpetas y varios archivos hay que meterlos antes en un archivo zip[^mwb]. Imágenes por el portapapeles: No verificado. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. | No verificado. La documentación describe una clave de seguridad y no dice si la conexión está cifrada[^mwb]. |
| Puesta en marcha | Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Los demás se encuentran solos; arrastra cada uno a la disposición, al lugar que ocupa en tu mesa. | En la configuración de PowerToys. Introduces a mano el nombre del otro equipo y la clave de seguridad, y luego arrastras los iconos de los dispositivos para ordenarlos; la disposición es una fila o una cuadrícula de 2 por 2. Se puede instalar como servicio para que controle también la pantalla de bloqueo y los programas que se ejecutan con privilegios elevados; Microsoft advierte de que esto supone un riesgo de seguridad adicional[^mwb]. Detección automática: No verificado. |
| Mantenimiento | Versión 0.19.2, publicada el 2026-12-25. La primera versión pública fue la 0.19.0, del 2026-12-22. RoamKey no se actualiza solo. | La última versión de PowerToys es «Release v0.103.3551», publicada el 2026-12-22[^ptlatest]. El repositorio no está archivado, y su último envío es del 2026-12-24[^ptrepo]. La página de documentación se actualizó por última vez el 2026-06-13[^mwb]. |

## Cuándo es mejor Mouse Without Borders

- **Todos los equipos usan Windows.** Mouse Without Borders es de Microsoft, no cuesta nada y forma parte de PowerToys[^pt].
- **Quieres escribir en todos los equipos a la vez.** Un atajo envía la misma entrada a todos los equipos, y otro atajo los bloquea todos[^mwb].
- **Necesitas la pantalla de bloqueo o programas con privilegios elevados.** Instalado como servicio, Mouse Without Borders controla la pantalla de bloqueo y los programas que se ejecutan con privilegios elevados[^mwb].
- **Tienes un PC con Windows y procesador ARM64.** PowerToys indica x64 y ARM64[^ptinstall]. El instalador de RoamKey para Windows es una compilación x64.
- **Te quedas en cuatro equipos y un archivo cada vez.** Dentro de esos límites, el portapapeles y los archivos sueltos de hasta 100 MB están cubiertos[^mwb].

## Cuándo es mejor RoamKey

- **Hay un Mac o un equipo Linux en la mesa.** RoamKey tiene instaladores para macOS y Windows y se compila desde el código fuente en Linux. Así, un solo teclado y ratón funcionan en los tres sistemas. El tutorial [Compartir teclado y ratón entre Mac y Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) muestra la puesta en marcha.
- **Tienes más de cuatro equipos.** RoamKey no limita el número de equipos. Los colocas en un lienzo, en cualquier lado, y el puntero puede cruzar varios seguidos.
- **Copias carpetas o muchos archivos.** Entre macOS y Windows, RoamKey copia un archivo o muchos, y carpetas enteras, de cualquier tamaño; se envían cuando pegas. En Windows esto es nuevo y necesita más pruebas. Consulta [Copiar archivos](/docs/copying-files/).
- **Quieres saber que la conexión está cifrada.** RoamKey cifra siempre la entrada del teclado y del ratón con DTLS y los archivos con TLS, y cada equipo tiene su propio certificado.
- **No quieres escribir nombres y claves.** El equipo principal encuentra solo los demás equipos de la red local, y un equipo nuevo no recibe nada hasta que lo arrastras a la disposición.

RoamKey tiene sus propios límites: no se sincronizan imágenes ni texto con formato, y copiar archivos desde y hacia Windows es nuevo.

## Cómo cambiar

Si todos los equipos usan Windows y la configuración actual hace lo que necesitas, no hace falta cambiar. Cuando un Mac se une a la mesa, RoamKey va en todos los equipos, también en los PC con Windows.

1. Descarga los instaladores desde la [página de descarga](/download/). El instalador de Windows no necesita permisos de administrador. En el primer arranque, si el Firewall de Windows todavía no tiene una regla para RoamKey, RoamKey pide una vez la confirmación de administrador y añade una.
2. Haz clic en **Usar como equipo principal** en el equipo con el teclado y el ratón, y luego arrastra cada uno de los demás a la disposición. En un Mac, macOS te pide primero que permitas Accesibilidad y Monitorización de los dispositivos de entrada.

![RoamKey: La ventana del equipo principal con un equipo conectado en el lienzo y, debajo, las tarjetas de dos equipos nuevos pendientes de añadir](/media/window-allow.en.webp)

[Primeros pasos](/docs/getting-started/) tiene todos los pasos, y la [vista general](/compare/software-kvm-overview/) enumera los demás programas.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, instalación de PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositorio de PowerToys, archivo de licencia, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interfaz de GitHub, última versión de PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Interfaz de GitHub, repositorio de PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.

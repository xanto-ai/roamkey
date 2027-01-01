---
title: "Programas de KVM por software comparados: RoamKey y otros nueve"
description: Una tabla con RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control y ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: El título de esta vista general junto al logotipo de RoamKey
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Esta página cubre diez maneras de hacer que un solo teclado y ratón funcionen en varios equipos. Se diferencian en los sistemas en que funcionan, en lo que cuestan y en cómo se configuran. La tabla los pone uno al lado del otro, y la sección siguiente dice cuál encaja con cada mesa. Cada afirmación sobre un programa distinto de RoamKey tiene una fuente en las notas al pie, leída el 2026-12-24. Cuando la página de un fabricante no respondía a una pregunta, la tabla dice «No verificado».

![RoamKey: Tres equipos con tres teclados y tres ratones; dos de los juegos dejan el escritorio, y uno basta para los tres equipos](/media/one-desk.webp)

## Todos los programas en una tabla

Cada nombre lleva a una página con la comparación completa.

| Programa | Precio y licencia | Sistemas operativos | Cuenta o hardware especial | Portapapeles y archivos | Cifrado | Puesta en marcha | Mantenimiento |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Gratis; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; con X11, solo controlado) | Sin cuenta | Texto de hasta 100 MiB por copia; archivos en macOS y Windows; sin imágenes | Siempre activado | Se encuentran solos y luego se arrastran a su sitio | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | De pago, según producto y nivel; Synergy 3 de $49 a $69, pago único, en dólares estadounidenses tal como se mostraba el 2026-12-24; el 2026-12-25 a algunos visitantes también se les ofrecía una suscripción de $5 al mes[^spurchase] | Windows, macOS, Linux[^sfeatures] | Licencia personal que se activa la primera vez que arranca el programa[^spurchase]; sin activación en Synergy 4 Dragon durante el acceso anticipado[^sfeatures] | Texto e imágenes; transferencia de archivos solo en Synergy 4 Dragon Plus y Max[^sfeatures] | TLS depende del nivel; no está en Synergy 1 Basic ni en Synergy 3 Lite[^sfeatures] | Detección automática en Synergy 3 y Synergy 4 Dragon; una dirección IP en Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Gratis; GPL-2.0 con una excepción de OpenSSL[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | No verificado | Portapapeles compartido[^dreadme]; archivos: No verificado | TLS, activado de forma predeterminada[^dreadme] | Dirección del servidor introducida en el cliente[^dconfig]; sin detección automática[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Gratis; GNU GPL versión 2 con una exención de OpenSSL[^illicense] | Windows 10 y 11, macOS 10.12 y posteriores, Linux, FreeBSD, OpenBSD[^ilreadme] | No verificado | Portapapeles compartido, no en Linux con Wayland[^ilreadme] | No verificado | Pantallas arrastradas a una cuadrícula; dirección del servidor en el cliente[^ilreadme] | Repositorio archivado el 26/07/2026[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Gratis; GNU GPL versión 2 con una excepción de OpenSSL[^blicense] | Windows 7, 8, 8.1, 10 y 11, macOS, Linux, FreeBSD, OpenBSD; sin Wayland[^breadme] | No verificado | Portapapeles compartido[^breadme] | Es lo predeterminado en la línea de comandos desde la v2.4.0[^b240] | Pantallas arrastradas a una cuadrícula; dirección del servidor en el cliente[^breadme] | Ya no tiene mantenimiento, dicen las notas de la v2.4.0[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Gratis; GNU GPL versión 3[^lmlicense] | Linux (GNOME, KDE Plasma, compositores basados en wlroots), Windows, macOS; X11 solo en el equipo receptor[^lmreadme] | Cuenta: No verificado | Portapapeles todavía no admitido[^lmreadme] | Todo el tráfico, con DTLS[^lmreadme] | Nombre de host introducido, huella digital autorizada[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Gratis, parte de Microsoft PowerToys[^pt]; licencia MIT[^ptlicense] | Windows 11, o Windows 10 versión 2004 o posterior; los requisitos indican solo Windows[^ptinstall] | Cuenta: No verificado; hasta 4 equipos[^mwb] | Portapapeles; un archivo cada vez, hasta 100 MB[^mwb] | No verificado | Nombre del equipo y clave de seguridad introducidos a mano[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Precio: No verificado; necesita un ratón Logitech compatible con Flow[^flow] | Windows 10 y posterior, macOS 14 y posterior[^flow]; sin Linux[^lplus] | Ratón Logitech compatible con Flow[^flow]; hasta 3 equipos[^lplus] | Texto, imágenes y archivos con copiar y pegar[^flow] | Cifrado, dice un artículo sobre el software anterior Logitech Options[^lold]; para Logi Options+: No verificado | Los equipos emparejados con el mismo ratón se encuentran automáticamente, dice el mismo artículo[^lold] | Versión: No verificado; artículo de soporte editado el 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Parte de macOS y iPadOS; la página de soporte no menciona ningún precio[^uc] | macOS Monterey 12.4 o posterior, iPadOS 15.4 o posterior; solo Mac y iPad[^uc] | La misma cuenta de Apple en todos los dispositivos; hasta 3 dispositivos[^uc] | Copiar contenido; arrastrar y soltar entre dispositivos[^uc] | No verificado | Llevar el puntero más allá del borde de la pantalla[^uc] | Una función del sistema; la página de soporte no le da un número de versión propio[^uc] |
| [ShareMouse](/compare/sharemouse/) | Edición gratuita para uso personal[^smhome]; ediciones de pago Standard y Professional[^smshop], precios: No verificado | Windows 10/11, macOS 14-15, 26-27[^smdl]; sin Linux[^smfaq] | Cuenta: No verificado; 2 equipos, o hasta 9 en Professional[^smshop] | Ediciones de pago: texto con formato, mapas de bits, archivos y carpetas[^smfeatures]; edición Free: nada[^smshop] | AES 128 una vez definida una contraseña[^smnet]; solo ediciones de pago[^smshop] | Las otras instalaciones de la red local se añaden automáticamente[^smnet] | 7.0.33, publicada el 12/15/2026[^smdl] |

Los precios se leyeron desde una red de Estados Unidos y pueden ser distintos en otras regiones. Synergy se ofrece como tres productos con niveles[^sfeatures] y ShareMouse como tres ediciones[^smshop], así que una celda no puede recoger todos los casos; las páginas enlazadas indican el producto, el nivel o la edición de cada afirmación.

## Cuál para quién

- **Solo Mac e iPad, con una misma cuenta de Apple, tres dispositivos o menos:** Universal Control. Forma parte de macOS y iPadOS y admite iPad[^uc].
- **Solo PC con Windows, cuatro o menos:** Mouse Without Borders, que forma parte de Microsoft PowerToys[^mwb].
- **Un ratón y un teclado Logitech compatibles con Flow, en Windows y macOS:** Logitech Flow, una función de la aplicación Logi Options+[^flow].
- **Una empresa con atención al cliente, o licencias de empresa con soporte prioritario y ayuda para instalarlo en muchos equipos:** Synergy[^sdeskflow].
- **Gratis y de código abierto en muchos sistemas, incluidos FreeBSD y los Mac con Intel, o equipos que ya usan un programa relacionado:** Deskflow, que es compatible en red con Input Leap, Barrier y Synergy 1[^dreadme].
- **Linux con un paquete de tu distribución, sin necesidad de un portapapeles compartido:** Lan Mouse[^lmreadme].
- **Windows y macOS con texto con formato e imágenes en el portapapeles, y una edición de pago es aceptable:** ShareMouse[^smfeatures].
- **Input Leap o Barrier ya está instalado y hace lo que necesitas:** puedes seguir con él, pero lee antes el aviso de archivo de Input Leap[^ilreadme] y la nota de mantenimiento de Barrier[^b240].
- **Mac, PC con Windows y escritorios Linux con Wayland a la vez, gratis, con cifrado siempre activado y sin direcciones que escribir:** RoamKey.

![RoamKey: La ventana del equipo principal con un Mac en el centro y cuatro equipos conectados alrededor: dos con Windows, uno con Linux y otro Mac](/media/window-cross.en.webp)

## Dónde RoamKey no es la mejor opción

RoamKey no encaja en todas las mesas, y es mejor saberlo antes de instalarlo.

- No hay versión para teléfonos ni tabletas.
- No se sincronizan imágenes ni texto con formato; el portapapeles lleva texto sin formato y archivos.
- Con X11, un equipo Linux puede ser controlado pero no puede ser el equipo principal.
- Todavía no hay paquete para Linux ni instalador para los Mac con Intel; ambos se compilan desde el código fuente.
- Copiar archivos todavía no se admite en Linux, y en Windows es nuevo y necesita más pruebas.
- RoamKey no se actualiza solo.

[Compatibilidad con sistemas operativos](/docs/os-support/) tiene la lista completa. Si la idea en sí es nueva para ti, empieza por [¿Qué es un KVM por software?](/guides/what-is-a-software-kvm/). Para probar RoamKey, ve a la [página de descarga](/download/).

[^rk]: README de RoamKey para la versión 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; la fecha de publicación está en la página de la versión, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Sitio web de Synergy, página de compra, <https://symless.com/synergy/purchase>.
[^sfeatures]: Sitio web de Synergy, funciones por producto y nivel, <https://symless.com/synergy/features>.
[^sdownload]: Sitio web de Synergy, página de descarga, <https://symless.com/synergy/download>.
[^sdeskflow]: Sitio web de Synergy, página sobre Synergy y Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Repositorio de Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositorio de Deskflow, documentación de configuración, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Wiki de Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: Interfaz de GitHub, última versión de Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Repositorio de Input Leap, README y aviso de archivo, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositorio de Input Leap, archivo de licencia, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: Interfaz de GitHub, última versión de Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Repositorio de Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositorio de Barrier, archivo de licencia, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notas de la versión v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interfaz de GitHub, última versión de Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Repositorio de Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositorio de Lan Mouse, archivo de licencia, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: Interfaz de GitHub, última versión de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, instalación de PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositorio de PowerToys, archivo de licencia, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interfaz de GitHub, última versión de PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, página del producto Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Soporte de Logitech, artículo sobre Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Soporte de Logitech, artículo "Logitech Flow" sobre el software anterior Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Soporte de Logitech, el artículo de Logi Options+ a través de la interfaz del centro de ayuda, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Soporte de Apple, artículo 102459 sobre Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Sitio web de ShareMouse, página de inicio, <https://www.sharemouse.com/>.
[^smshop]: Sitio web de ShareMouse, página de la tienda con la tabla de ediciones, <https://www.sharemouse.com/shop/>.
[^smdl]: Sitio web de ShareMouse, página de descarga, <https://www.sharemouse.com/download/>.
[^smfaq]: Sitio web de ShareMouse, preguntas frecuentes, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Sitio web de ShareMouse, funciones, <https://www.sharemouse.com/features/>.
[^smnet]: Documentación de ShareMouse, ajustes de red, <https://www.sharemouse.com/doc/settings/network/>.

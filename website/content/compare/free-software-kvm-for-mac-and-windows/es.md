---
title: "KVM por software gratis entre un Mac y un PC con Windows"
description: "Qué programas gratuitos comparten un teclado y un ratón entre un Mac y un PC con Windows, qué copia y cifra cada uno y qué nombres no encajan, con fuentes."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparación junto al logotipo de RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] y Lan Mouse[^lmreadme] son gratuitos, de código abierto y funcionan tanto en macOS como en Windows. ShareMouse también tiene una edición gratuita para esta pareja, para uso personal y sin portapapeles compartido[^smshop]. RoamKey copia texto sin formato y archivos entre los dos equipos; su instalador para Mac necesita Apple silicon y macOS 15 o posterior. Deskflow también comparte el portapapeles y admite además Mac con Intel[^dreadme]. Lan Mouse todavía no comparte el portapapeles[^lmreadme].

![RoamKey: El puntero pasa de un Mac a un equipo con Windows, allí se escribe texto con el mismo teclado y el puntero vuelve](/media/mac-windows.webp)

## Los programas gratuitos para esta pareja

La tabla solo mira lo que importa con un Mac y un PC con Windows en la misma mesa. «No verificado» significa que las páginas que leímos el 2026-12-24 no respondían a la pregunta.

| Programa | Qué significa gratis | En el Mac | En el PC | Copiar y pegar | Cifrado |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Todo, con GPL-3.0-or-later, en casa y en el trabajo | macOS 15 o posterior en Apple silicon; instalador firmado y notarizado | Windows 10 o posterior de 64 bits; instalador firmado | Texto sin formato de hasta 100 MiB por copia, y archivos; sin imágenes | Siempre activado[^rk] |
| [Deskflow](/compare/deskflow/) | Todo, con GPL-2.0 con una excepción de OpenSSL[^dreadme] | macOS 13 o superior en Apple silicon, macOS 12 o superior en Intel; la aplicación no está notarizada[^dreadme] | Windows 10 v1809 o superior, más el Visual C++ Redistributable[^dreadme] | Portapapeles compartido[^dreadme]; archivos: No verificado | TLS, activado de forma predeterminada[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Todo, con GNU GPL versión 3[^lmlicense] | Paquetes para Intel y ARM; la aplicación no está notarizada[^lmreadme]; versión mínima de macOS: No verificado | Instalador, o `winget install lan-mouse`[^lmreadme]; versión mínima de Windows: No verificado | Todavía no[^lmreadme] | Todo el tráfico, con DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), edición Free | Uso personal, 2 equipos con una pantalla cada uno[^smshop] | macOS 14-15 y 26-27[^smdl] | Windows 10 y 11[^smdl] | No en la edición Free[^smshop] | No en la edición Free: el cifrado se activa al definir una contraseña[^smnet], y solo las ediciones de pago tienen protección por contraseña[^smshop] |

Input Leap y Barrier son gratuitos[^illicense][^blicense] y también nombran los dos sistemas[^ilreadme][^breadme], pero ninguno de los dos sigue desarrollándose: el repositorio de Input Leap se archivó el 26/07/2026[^ilreadme], y las últimas notas de versión de Barrier dicen que ya no tiene mantenimiento[^b240]. No empezaríamos una instalación nueva con ellos. [Su página](/compare/input-leap-and-barrier/) explica qué hacer si ya usas uno.

## Nombres que aparecen, pero no encajan

Puede que te cruces con estos cuatro nombres en la misma búsqueda. Cada uno hace su trabajo, pero ninguno es un programa gratuito que una un Mac y un PC con Windows con el ratón que tengas.

- **Mouse Without Borders** es gratuito[^ptlicense], pero sus requisitos del sistema indican solo Windows[^ptinstall]. Para dos PC con Windows es [un buen candidato](/compare/mouse-without-borders/).
- **Universal Control** conecta Mac e iPad[^uc]. Un PC con Windows no puede participar.
- **Synergy** funciona en los dos sistemas y se puede probar gratis durante 30 días; después es un producto de pago. Synergy 3 Lite, por ejemplo, cuesta $49, en un solo pago[^spurchase].
- **Logitech Flow** funciona entre Windows y macOS, pero necesita un ratón compatible con Flow[^flow]. Si ya tienes uno, empieza por mirarlo.

## Cuál elegir para tus dos equipos

- **Un Mac con Apple silicon y copias archivos entre los dos:** RoamKey. Copia archivos y carpetas en ambos sentidos con el copiar y pegar de siempre. Es nuevo en Windows y necesita más pruebas.
- **Un Mac con Intel, o macOS anterior a la 15:** Deskflow, desde macOS 12 en Intel y macOS 13 en Apple silicon[^dreadme]. RoamKey no tiene instalador para estos Mac. Lan Mouse también tiene un paquete para Mac con Intel[^lmreadme].
- **Copias a menudo pasajes largos de texto:** Deskflow. Su límite del portapapeles es un ajuste que se cuenta en megabytes[^dconfig]. RoamKey acepta texto sin formato de hasta 100 MiB por copia, pero copiar texto largo es nuevo ahí y todavía no se ha probado en Windows.
- **Solo importan el puntero y las teclas:** Lan Mouse lo hace sin portapapeles[^lmreadme], y también la edición Free de ShareMouse, para uso personal[^smshop].
- **Un equipo de trabajo:** RoamKey, Deskflow o Lan Mouse. El ShareMouse gratuito no está pensado para usarse en una empresa ni para un trabajo con el que ganes dinero[^smfreeware].

## Qué esperar de RoamKey aquí

RoamKey es nuestro propio programa. Es una versión modificada de Mousehop, que a su vez es un fork de lan-mouse[^rk]. Estos son sus límites para esta pareja. No se sincronizan imágenes ni texto con formato. No se actualiza solo: descargas cada versión nueva. La versión 0.19.0 del 2026-12-22 es su primera versión pública, así que tiene un historial mucho más corto que Deskflow, que se remonta a 2001[^dreadme].

A cambio, hay poco que configurar. Lo abres en los dos equipos, eliges como anfitrión el que tiene el teclado y el ratón, y arrastras el otro a la disposición. Normalmente no hay direcciones que escribir, ni cuenta, ni nivel de pago.

![RoamKey: Clic en “Usar como equipo principal” y arrastre de las tarjetas de dos equipos a la disposición, donde se convierten en fichas conectadas](/media/setup.en.webp)

[Compartir un teclado y un ratón entre un Mac y un PC con Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) recorre los pasos, incluidos los permisos que pide macOS. Los instaladores están en la [página de descarga](/download/).

[^rk]: README de RoamKey para la versión 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; el cifrado se describe en la guía, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Repositorio de Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositorio de Deskflow, documentación de configuración, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Repositorio de Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositorio de Lan Mouse, archivo de licencia, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Sitio web de ShareMouse, página de la tienda con la tabla de ediciones, <https://www.sharemouse.com/shop/>.
[^smdl]: Sitio web de ShareMouse, página de descarga, <https://www.sharemouse.com/download/>.
[^smnet]: Documentación de ShareMouse, ajustes de red, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Sitio web de ShareMouse, condiciones de la edición gratuita, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Repositorio de Input Leap, README y aviso de archivo, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositorio de Input Leap, archivo de licencia, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Repositorio de Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositorio de Barrier, archivo de licencia, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notas de la versión v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, instalación de PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositorio de PowerToys, archivo de licencia, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Soporte técnico de Apple, artículo 102459 sobre Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Sitio web de Synergy, página de compra, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, página de producto de Flow, <https://www.logitech.com/en-us/software/flow.html>.

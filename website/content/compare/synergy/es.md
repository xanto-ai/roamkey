---
title: Comparativa de RoamKey y Synergy
description: En qué se diferencian RoamKey y Synergy en precio, licencia, sistemas, portapapeles, archivos, cifrado y puesta en marcha, con una fuente para cada dato sobre Synergy.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy es un programa comercial que comparte un teclado y un ratón entre equipos. Se vende como tres productos, Synergy 1, Synergy 3 y Synergy 4 Dragon, y cada uno tiene niveles que fijan el número de equipos y algunas funciones[^features]. RoamKey es software libre con una sola descarga y sin niveles. Synergy es para quienes quieren una empresa que pruebe cada versión y ofrezca atención al cliente, o que usan una distribución Linux de soporte a largo plazo[^sdeskflow]. RoamKey es para quienes quieren un programa gratuito y de código abierto para Mac, PC con Windows y escritorios Linux con Wayland, con cifrado siempre activado.

Una nota sobre los nombres: la empresa se llamó Symless durante algunos años y volvió a llamarse Synergy en julio de 2026[^about]. El sitio web sigue en symless.com, y su pie de página nombra a Synergy App Ltd[^shome]. La página de descarga etiqueta el tercer producto como "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey: Tres equipos con tres teclados y tres ratones; dos de los juegos dejan el escritorio, y uno basta para los tres equipos](/media/one-desk.webp)

## Comparación directa

| | RoamKey | Synergy |
| --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. Sin nivel de pago y sin límite en el número de equipos. | De pago. Una licencia personal es un pago único[^purchase]. Precios tal como se mostraban el 2026-12-24 a un visitante de Estados Unidos, en dólares estadounidenses: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. El 2026-12-25 la página también ofrecía a algunos visitantes una suscripción de $5 al mes que cubre todos los productos de Synergy[^purchase]. Precios de Synergy 4 Dragon: No verificado. La página elige la moneda según el país del visitante, así que los precios varían por región[^purchase]. El nivel fija el número de equipos: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Licencia: Synergy afirma que Synergy 1, y el Core que hay dentro de Synergy 3 y Synergy 4, están bajo la GPL 2.0[^sdeskflow]; la wiki de Deskflow, en una lista marcada como exacta a octubre de 2024, indica que Synergy 3 es propietario[^forks]. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente: GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores basados en wlroots. Con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | Windows 10 y posterior: x64 y Arm para Synergy 1, x64 para Synergy 3 y Synergy 4 Dragon. macOS 12 y posterior en Apple silicon e Intel para los tres. Linux: Synergy 1 indica la gama más amplia, incluidos Rocky 8 y Ubuntu 22.04, en x64 y Arm; Synergy 3 indica deb, rpm, Arch y Flatpak, en x64 y Arm; Synergy 4 Dragon indica Debian 13, Fedora 43 y posterior, Ubuntu 26.04 y Arch, en x64[^features]. Los tres funcionan en Wayland y en X11[^sdeskflow]. La página de compra nombra además Raspberry Pi OS[^purchase]. |
| Cuenta o hardware especial | Sin cuenta ni clave de licencia. El equipo principal es el que tiene el teclado y el ratón conectados, y los equipos están en la misma red local. | Los requisitos del sistema en la página de compra: los equipos están en la misma red y cada uno tiene su propia pantalla. No hace falta conexión a internet para usarlo. Una licencia personal se activa la primera vez que el programa arranca como servidor o como cliente; para redes sin conexión, la cuenta ofrece una clave de serie sin conexión[^purchase]. Synergy 4 Dragon está en acceso anticipado y durante ese tiempo no tiene activación[^features]. La página de descarga tiene un inicio de sesión para saber qué producto tienes[^sdownload]. Si hay que haber iniciado sesión para ejecutar el programa: No verificado. |
| Portapapeles y archivos | Texto sin formato, hasta 100 MiB por copia. Archivos y carpetas en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | Texto e imágenes se copian y pegan en todos los niveles de los tres productos. Transferencia de archivos: ninguna en Synergy 1 ni en Synergy 3; en Synergy 4 Dragon solo en los niveles Plus y Max[^features]. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. Cada equipo tiene su propio certificado. | Depende del producto y del nivel. TLS está en Synergy 1 Pro, en Synergy 3 Plus y Max, y en todos los niveles de Synergy 4 Dragon, donde viene activado de forma predeterminada. Synergy 1 Basic y Synergy 3 Lite no lo incluyen[^features]. |
| Puesta en marcha | Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Los demás se encuentran solos; arrastra cada uno a la disposición, al lugar que ocupa en tu mesa. | Synergy 1 no tiene detección automática: introduces una dirección IP. Synergy 3 y Synergy 4 Dragon encuentran los equipos automáticamente[^features]. Si los equipos se colocan arrastrando en la interfaz: No verificado. |
| Mantenimiento | Versión 0.19.2, publicada el 2026-12-25. La primera versión pública fue la 0.19.0, del 2026-12-22. RoamKey no se actualiza solo: las versiones nuevas se instalan a mano. | La página de descarga mostraba el 2026-12-24: Synergy 1 v1.22.5 (16 de diciembre de 2026), Synergy 3 v3.9.1 (29 de octubre de 2026), Synergy 4 Dragon Beta v4.2.0 (21 de diciembre de 2026)[^sdownload]. Synergy afirma que los tres se desarrollan y reciben nuevas funciones y correcciones[^sdeskflow]. |

## Cuándo es mejor Synergy

- **Quieres una empresa detrás del programa.** Synergy se describe como el producto comercial construido sobre Deskflow, el proyecto de código abierto. La empresa prueba las versiones antes de publicarlas y ofrece atención al cliente, y sus licencias de empresa añaden soporte prioritario, ajustes bloqueados y ayuda para instalarlo en muchos equipos[^sdeskflow]. En RoamKey, los errores y las preguntas van a la lista de incidencias de GitHub.
- **Usas una distribución Linux de soporte a largo plazo.** Synergy 1 admite esas distribuciones, por ejemplo Ubuntu 22.04 y Rocky Linux 8[^sdeskflow]. RoamKey todavía no tiene paquete para Linux y se compila desde el código fuente.
- **Tus equipos Linux usan X11.** Synergy afirma que los tres productos funcionan tanto en X11 como en Wayland[^sdeskflow]. Con RoamKey, un equipo Linux con X11 solo puede ser controlado.
- **Tienes un Mac con Intel o un macOS más antiguo.** Synergy indica macOS 12 y posterior, en Apple silicon y en Intel[^features]. El instalador de RoamKey necesita Apple silicon y macOS 15 o posterior; en un Mac con Intel, RoamKey se compila desde el código fuente.
- **Copias imágenes entre equipos.** Todos los niveles de Synergy copian y pegan texto e imágenes[^features]. RoamKey sincroniza texto sin formato y archivos, no imágenes.
- **Quieres probarlo primero y pagar una sola vez.** Las licencias personales son un pago único, con una prueba gratuita de 30 días que no pide tarjeta y un reembolso en 30 días[^purchase].
- **Valoras una larga trayectoria.** Synergy se publicó por primera vez en 2001, y la empresa lo asumió en 2008[^about].

## Cuándo es mejor RoamKey

- **No quieres pagar ni elegir un nivel.** RoamKey es gratis, y todas las funciones están en la única descarga: cifrado, sincronización del portapapeles, copia de archivos y cualquier número de equipos. En Synergy, el nivel decide el número de equipos y, en Synergy 1 y Synergy 3, si se incluye TLS[^features].
- **Copias archivos entre un Mac y un PC con Windows.** RoamKey copia archivos y carpetas entre macOS y Windows con copiar y pegar; en Windows esto es nuevo y necesita más pruebas. Synergy 1 y Synergy 3 no indican transferencia de archivos[^features]. Consulta [Copiar archivos](/docs/copying-files/).
- **No quieres cuenta ni activación.** RoamKey no tiene nada en lo que iniciar sesión ni nada que activar. Una licencia personal de Synergy 1 o Synergy 3 se activa cuando el programa arranca por primera vez[^purchase]; Synergy 4 Dragon no tiene activación durante el acceso anticipado[^features].
- **Tu empresa paga el software.** RoamKey tiene una licencia para todos y ninguna edición de empresa aparte. Para Synergy, la página de compra dice que hace falta una licencia Business cuando una empresa paga Synergy, lo reembolsa, lo despliega o lo administra, y que una licencia personal es la adecuada cuando pagas con tu propio dinero, aunque uses Synergy para trabajar[^purchase].

RoamKey también tiene límites que importan aquí. La versión 0.19.0 es su primera versión pública, no se sincronizan imágenes ni texto con formato, y en Linux todavía no hay paquete ni copia de archivos. La lista completa está en [Compatibilidad con sistemas operativos](/docs/os-support/).

## Cómo cambiar

1. Instala RoamKey en cada equipo que comparta el teclado y el ratón. Los instaladores están en la [página de descarga](/download/); [Instalación](/docs/installation/) tiene los detalles.
2. Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Arrastra cada equipo que reconozcas a la disposición. [Primeros pasos](/docs/getting-started/) muestra cada paso.
3. Arrastra las fichas hasta que coincidan con tu mesa.

![RoamKey: Clic en “Usar como equipo principal” y arrastre de las tarjetas de dos equipos a la disposición, donde se convierten en fichas conectadas](/media/setup.en.webp)

RoamKey no necesita clave de licencia ni cuenta, así que no hay nada más que configurar. Para comparar con otros programas, consulta la [vista general de los programas de KVM por software](/compare/software-kvm-overview/).

[^features]: Sitio web de Synergy, funciones por producto y nivel, <https://symless.com/synergy/features>.
[^purchase]: Sitio web de Synergy, página de compra, <https://symless.com/synergy/purchase>.
[^sdownload]: Sitio web de Synergy, página de descarga, <https://symless.com/synergy/download>.
[^sdeskflow]: Sitio web de Synergy, página sobre Synergy y Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Sitio web de Synergy, página «Acerca de», <https://symless.com/synergy/about>.
[^shome]: Sitio web de Synergy, página de inicio, <https://symless.com/synergy>.
[^forks]: Wiki de Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.

---
title: Comparativa entre RoamKey y Logitech Flow
description: Logitech Flow funciona con ratones Logitech compatibles con Flow en Windows y macOS. Cómo se compara con RoamKey, que comparte el teclado y el ratón de un equipo.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow es una función de la aplicación Logi Options+. Mueve un ratón Logitech compatible con Flow, y con él un teclado Logitech compatible con Flow, entre equipos con Windows o macOS[^flow]. RoamKey es un programa gratuito que comparte el teclado y el ratón conectados a un equipo, el equipo principal, y que además funciona en Linux. Logitech Flow es para quien ya tiene dispositivos Logitech compatibles y dos o tres equipos[^lplus]. RoamKey es para quien no tiene dispositivos compatibles con Flow, tiene un equipo Linux o tiene más equipos.

![RoamKey: Un ratón normal, un ratón vertical y un panel táctil se turnan, y con cada uno de ellos el puntero pasa al otro equipo](/media/any-mouse.webp)

## Lado a lado

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. | Precio: No verificado. La página del producto ofrece la descarga y no indica ningún precio. Se necesita un ratón Logitech compatible con Flow[^flow]. Condiciones de la licencia: No verificado. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente, para escritorios Wayland; con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | La página de Flow enumera Windows 10 y superior y macOS 14 y superior[^flow]. Logi Options+ no tiene versión para Linux: "There is currently no native Linux build."[^lplus] |
| Cuenta o hardware especial | Sin cuenta. RoamKey comparte el teclado y el ratón conectados al equipo principal. Sin límite en el número de equipos. | Un ratón Logitech compatible con Flow, emparejado con cada equipo en un canal propio; para que el teclado lo siga, un teclado Logitech compatible con Flow; Logi Options+ en cada equipo, todos en la misma red[^flow]. Hasta tres equipos[^lplus]: dos o tres, según cuántos dispositivos Easy-Switch admita el ratón[^lold], y la página del producto habla de dos[^flow]. Se recomienda iniciar sesión con un Logi ID para respaldar los ajustes, y el instalador sin conexión no contiene Flow, que Logitech cuenta entre las funciones que dependen de la nube[^lplus]. Si Flow exige iniciar sesión: No verificado. |
| Portapapeles y archivos | Texto sin formato, hasta 4 KiB por copia. Archivos y carpetas en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | Se pueden transferir texto, imágenes y archivos entre los equipos copiando y pegando[^flow]. Arrastrar archivos de un equipo a otro no se admite, según un artículo sobre el software Logitech Options anterior, editado por última vez en octubre de 2022[^lold]. Si esto sigue valiendo para Logi Options+: No verificado. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. | El artículo sobre el software Logitech Options anterior dice que los equipos establecen una red segura entre pares en el puerto TCP 59866 y que todo el tráfico enviado por ella está cifrado[^lold]. Si esta afirmación también cubre Logi Options+: No verificado. |
| Puesta en marcha | Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Los demás se encuentran solos; haz clic en **Permitir** en cada uno y arrastra las fichas hasta que coincidan con tu mesa. | Según el artículo sobre el software Logitech Options anterior: los equipos emparejados con el mismo ratón se encuentran automáticamente, un servicio en la nube de Logitech ayuda a descubrir equipos detrás de un router o un firewall, la primera conexión necesita acceso a internet y los equipos se arrastran a su posición en la interfaz[^lold]. El artículo de Logi Options+ pide exactamente la misma subred de Wi-Fi o de red por cable, y dice que Flow se pausa mientras un equipo está en suspensión o muestra la pantalla de bloqueo[^lplus]. |
| Mantenimiento | Versión 0.19.0, publicada el 2026-12-22, es la primera versión pública. | El artículo de soporte sobre Logi Options+ se editó por última vez el 2026-11-26[^lplusapi]. Versión actual y fecha de publicación de Logi Options+: No verificado. |

## Cuándo es mejor Logitech Flow

- **Ya usas dispositivos Logitech compatibles con Flow.** Con un ratón compatible con Flow, como los ratones MX que destaca la página del producto, Logitech Flow se configura en tres pasos: instalar Logi Options+ en cada equipo, emparejar el ratón con cada uno y conectarlos a la misma red[^flow].
- **Copias imágenes entre equipos.** Logitech Flow transfiere texto, imágenes y archivos copiando y pegando[^flow]. RoamKey sincroniza texto sin formato y archivos, no imágenes.
- **Tus equipos solo usan Windows y macOS, y son dos o tres.** Logitech describe Flow como el control de hasta tres equipos con Windows y macOS en la misma red local[^lplus].
- **Tu Mac usa macOS 14.** La página de Logitech Flow enumera macOS 14 y superior[^flow]. El instalador de RoamKey necesita macOS 15 o posterior con Apple silicon.

## Cuándo es mejor RoamKey

- **No tienes dispositivos compatibles con Flow.** RoamKey comparte el teclado y el ratón conectados al equipo principal, y siguen conectados a ese único equipo.
- **Hay un equipo Linux en la mesa.** RoamKey se compila desde el código fuente en Linux y admite escritorios Wayland. Logi Options+ no tiene versión para Linux[^lplus].
- **Tienes más de tres equipos.** RoamKey no limita el número de equipos. Los colocas en un lienzo, en cualquier lado, y el puntero puede cruzar varios seguidos.
- **Quieres que todo se quede en la red local.** RoamKey no tiene cuenta y funciona solo en la red local, sin ningún servidor de por medio.
- **Quieres leer el código fuente.** RoamKey es software libre bajo la licencia GPL-3.0-or-later, y su código es público.

RoamKey tiene sus propios límites: el texto del portapapeles se detiene en 4 KiB por copia y no se sincronizan imágenes.

## Cómo cambiar

Con RoamKey, el teclado y el ratón siguen conectados a un equipo, el equipo principal, y RoamKey lleva su entrada a los demás por la red local.

1. Instala RoamKey en cada equipo desde la [página de descarga](/download/).
2. Deja el teclado y el ratón conectados al equipo en el que más te sientas. Haz clic allí en **Usar como equipo principal**.
3. Haz clic en **Permitir** en cada uno de los demás equipos y arrastra las fichas hasta que coincidan con tu mesa.

![La ventana de RoamKey antes de conectar nada: el nombre y la dirección del equipo y el botón “Usar como equipo principal”](/media/window-home.en.webp)

[Primeros pasos](/docs/getting-started/) describe cada paso, y [Cambiar el equipo principal](/docs/changing-the-host/) muestra cómo otro equipo asume el papel. Los demás programas están en la [vista general](/compare/software-kvm-overview/).

[^flow]: Logitech, página del producto Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Soporte técnico de Logitech, artículo sobre Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Soporte técnico de Logitech, artículo "Logitech Flow" sobre el software Logitech Options anterior, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; la fecha de su última edición está en la interfaz del centro de ayuda, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Soporte técnico de Logitech, el mismo artículo de Logi Options+ a través de la interfaz del centro de ayuda, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.

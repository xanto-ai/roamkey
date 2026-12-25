---
title: Comparativa de RoamKey y ShareMouse
description: ShareMouse es software comercial para Windows y macOS con una edición gratuita de uso personal. Cómo se comparan sus ediciones con RoamKey, con fuentes.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse es software comercial para Windows y macOS que se ofrece en las ediciones Free, Standard y Professional[^shop][^dl]. RoamKey es software gratuito y de código abierto para macOS, Windows y Linux, con una sola edición. ShareMouse es para quienes usan Windows y macOS y quieren un portapapeles más completo, funciones de monitor y una puesta en marcha sin equipo principal, y aceptan pagar una edición por ello. RoamKey es para quienes quieren un solo programa gratuito con cifrado siempre activado, también en el trabajo y en Linux.

![RoamKey: Tres equipos con tres teclados y tres ratones; dos de los juegos dejan el escritorio, y uno basta para los tres equipos](/media/one-desk.webp)

## Comparación directa

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. Sin nivel de pago y sin límite en el número de equipos. | Software comercial en tres ediciones: Free, Standard y Professional. Las ediciones de pago son un pago único por una licencia válida de por vida que incluye 12 meses de mantenimiento; no hay política de reembolso[^shop]. Precios de Standard y Professional: No verificado. La edición Free es para uso personal[^home]. Número de equipos: Free 2, Standard 2, Professional hasta 9[^shop]. La descarga permite probar todas las funciones durante 30 minutos, y otros 30 tras reiniciar[^dl]. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente, para escritorios Wayland; con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. No es compatible con Linux, sin planes de momento; tampoco con iPhone, iPad ni Android[^faq]. |
| Cuenta o hardware especial | Sin cuenta ni clave de licencia. El equipo principal es el que tiene el teclado y el ratón conectados. | Si hace falta una cuenta: No verificado; las páginas que leímos no mencionan ninguna. Las ediciones de pago necesitan una breve conexión a internet al activar la licencia. ShareMouse es para la red local y no se puede usar a través de internet[^faq]. |
| Portapapeles y archivos | Texto sin formato, hasta 4 KiB por copia. Archivos y carpetas en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | En las ediciones de pago, el portapapeles lleva "formatted text, bitmaps, files and folders containing multiple files"[^features]. Los archivos y las carpetas se pueden arrastrar y soltar[^drag], también entre Mac y Windows[^shop]. El portapapeles se transfiere cuando pulsas un atajo de pegado específico en el equipo de destino, no en el momento de copiar[^clip]. La edición Free no tiene portapapeles compartido ni arrastrar y soltar archivos[^shop]. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. | El cifrado viene con la protección opcional por contraseña[^features]. Al definir una contraseña se activa el cifrado AES 128 (modo CBC) de los datos de red: entrada del teclado, coordenadas del ratón, transferencia del portapapeles y transmisión de archivos[^net]. La protección por contraseña solo está en Standard y Professional[^shop]. |
| Puesta en marcha | Abre RoamKey en cada equipo y haz clic en **Usar como equipo principal** en el que tiene el teclado y el ratón. Los demás se encuentran solos; haz clic en **Permitir** en cada uno y arrastra las fichas hasta que coincidan con tu mesa. | De forma predeterminada, ShareMouse añade automáticamente a la configuración cualquier otra instalación de ShareMouse de la red local[^net]. Se describe como "Zero configuration" y calcula solo la posición de los monitores. No hay un equipo principal fijo: cualquier equipo puede controlar a los demás[^features]. Colocar los monitores a mano: No verificado. |
| Mantenimiento | La versión 0.19.0, publicada el 2026-12-22, es la primera versión pública. RoamKey no se actualiza solo. | La página de descarga muestra la versión 7.0.33 para Windows y para Mac, ambas publicadas el 12/15/2026[^dl]. |

## Cuándo es mejor ShareMouse

- **Quieres texto con formato, imágenes y carpetas en el portapapeles.** Las ediciones de pago de ShareMouse llevan texto con formato, mapas de bits, archivos y carpetas[^features]. RoamKey sincroniza texto sin formato y archivos, no imágenes ni texto con formato.
- **Quieres controlar desde cualquier teclado.** ShareMouse no tiene un equipo principal fijo, así que cualquier equipo puede controlar a los demás[^features]. En RoamKey solo el teclado y el ratón del equipo principal pasan a otros equipos; otro equipo toma el relevo con **Convertir este equipo en el principal**.
- **Quieres que se configure solo.** ShareMouse añade por sí solo otras instalaciones de la red local[^net] y calcula la posición de los monitores[^features].
- **Necesitas sus funciones de monitor.** La tabla de ediciones enumera, en la edición Professional, compartir un monitor entre varios equipos, bloquear los equipos e iniciar a la vez sus protectores de pantalla, y enviar CTRL-ALT-DEL a un equipo Windows remoto[^shop].
- **Tu Mac usa macOS 14.** ShareMouse indica macOS 14-15 y 26-27[^dl]. El instalador de RoamKey necesita macOS 15 o posterior con Apple silicon.
- **Quieres una edición portátil.** La página de descarga de ShareMouse ofrece una Portable Edition para Windows y para Mac[^dl].

## Cuándo es mejor RoamKey

- **Lo usas en el trabajo.** RoamKey tiene una licencia para todos. La edición Free de ShareMouse es para usuarios personales[^home]; hace falta una edición de pago con más de dos pantallas en total, en una empresa u organización, cuando se usa una función de pago o cuando obtienes ingresos con el trabajo[^freeware].
- **Quieres cifrado en todos los casos.** RoamKey cifra siempre la entrada del teclado y del ratón con DTLS y los archivos con TLS. En ShareMouse, el cifrado empieza cuando se define una contraseña[^net], y la protección por contraseña pertenece a las ediciones de pago[^shop].
- **Hay un equipo Linux en la mesa.** RoamKey se compila desde el código fuente en Linux y admite escritorios Wayland. ShareMouse no es compatible con Linux[^faq].
- **Tienes muchos equipos.** RoamKey no limita el número de equipos. ShareMouse Professional permite hasta 9, y las otras dos ediciones 2[^shop].
- **Quieres leer el código fuente.** RoamKey es software libre bajo la licencia GPL-3.0-or-later, y su código es público.

RoamKey tiene sus propios límites: el texto del portapapeles se detiene en 4 KiB por copia, y copiar archivos desde y hacia Windows es nuevo.

## Cómo cambiar

RoamKey tiene un equipo principal, así que decide primero qué equipo tiene el teclado y el ratón.

1. Instala RoamKey en cada equipo desde la [página de descarga](/download/).
2. Haz clic en **Usar como equipo principal** en el equipo con el teclado y el ratón.
3. Haz clic en **Permitir** en cada equipo que reconozcas. Un equipo nuevo no recibe nada antes de este clic.
4. Arrastra las fichas hasta que coincidan con tu mesa.

Para trabajar después desde otro teclado, haz clic allí en **Convertir este equipo en el principal**; la disposición se mantiene. Consulta [Cambiar el equipo principal](/docs/changing-the-host/) y [Sincronización del portapapeles](/docs/clipboard-sync/). Los demás programas están en la [vista general](/compare/software-kvm-overview/).

![RoamKey: La ventana de un equipo controlado: conectado a su equipo principal, con los botones “Desconectar” y “Convertir este equipo en el principal”](/media/window-member.en.webp)

[^home]: Sitio web de ShareMouse, página de inicio, <https://www.sharemouse.com/>.
[^shop]: Sitio web de ShareMouse, página de la tienda con la tabla de ediciones, <https://www.sharemouse.com/shop/>.
[^freeware]: Sitio web de ShareMouse, condiciones de la edición Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Sitio web de ShareMouse, página de descarga, <https://www.sharemouse.com/download/>.
[^faq]: Sitio web de ShareMouse, preguntas frecuentes, <https://www.sharemouse.com/faq/>.
[^features]: Sitio web de ShareMouse, funciones, <https://www.sharemouse.com/features/>.
[^clip]: Sitio web de ShareMouse, portapapeles compartido, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Documentación de ShareMouse, arrastrar y soltar, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Documentación de ShareMouse, ajustes de red, <https://www.sharemouse.com/doc/settings/network/>.

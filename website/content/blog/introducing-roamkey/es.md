---
title: "Presentamos RoamKey: un teclado y un ratón para todos tus equipos"
description: Qué hace RoamKey, de dónde procede, qué contiene hoy y qué todavía no incluye. La primera versión pública, la 0.19.0, salió en diciembre de 2026.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta entrada junto al logotipo de RoamKey
topic: t007
related: [changelog/0-19-2, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 se publicó el 22/12/2026. Es la primera versión pública. Esta entrada explica qué es RoamKey, de dónde procede, qué contiene y qué falta todavía. Las listas se mantienen al día: describen RoamKey tal como es hoy, no solo la primera versión.

## Qué es RoamKey

RoamKey es un KVM por software. Comparte un teclado y un ratón entre los equipos de tu mesa a través de la red local. Llevas el puntero más allá del borde de una pantalla y continúa en el siguiente equipo. El teclado lo sigue, y también el texto del portapapeles y los archivos.

Es para quienes trabajan en una misma mesa con dos o más equipos, por ejemplo un Mac y un PC con Windows. Si el término es nuevo para ti, lee [¿Qué es un KVM por software?](/guides/what-is-a-software-kvm/).

![Un puntero sale del Mac del centro, entra en el equipo con Windows de la derecha, donde se escribe texto, y sigue después hasta el MacBook de la izquierda, todo con un solo teclado y ratón](/media/hero.en.webp)

## Gratis, y completo

RoamKey es software libre bajo la Licencia Pública General de GNU, versión 3 o posterior (GPL-3.0-or-later). Hay una sola edición. No tiene nivel de pago, ni límite en el número de equipos, ni cuenta, ni clave de licencia. El cifrado, la sincronización del portapapeles y la copia de archivos forman parte de ella.

## De dónde procede

RoamKey es una versión modificada de [Mousehop](https://github.com/jondkinney/mousehop), de Jon Kinney y colaboradores, que a su vez es una bifurcación de [lan-mouse](https://github.com/feschber/lan-mouse), de Ferdinand Schober y colaboradores. RoamKey existe gracias a su trabajo. Se modifica desde diciembre de 2026, y el historial de confirmaciones conserva todas las confirmaciones y autores originales. RoamKey no está afiliado a ninguno de los dos proyectos ni cuenta con su respaldo, y no puede conectarse a ellos.

Si antes usabas Mousehop, RoamKey copia su configuración y su certificado la primera vez que arranca, así que tus conexiones siguen funcionando.

## Qué contiene RoamKey

- **Una puesta en marcha sin direcciones.** Haz clic en **Usar como equipo principal** en el equipo que tiene el teclado y el ratón. Encuentra a los demás en la red local, y arrastras a la disposición cada uno que reconozcas. Consulta [Primeros pasos](/docs/getting-started/).
- **Una disposición como tu mesa.** Cada equipo es una ficha en un lienzo. Arrastra las fichas a cualquier lado o entre otras dos; el puntero puede cruzar varios equipos seguidos. Cada ficha muestra el fondo de pantalla real de su equipo.
- **Un equipo principal que puedes cambiar.** Haz clic en **Convertir este equipo en el principal** en otro equipo, y toma el relevo con la misma disposición.
- **Texto del portapapeles.** Copia en un equipo y pega en otro, como texto sin formato de hasta 100 MiB por copia. Copiar texto largo es nuevo y hasta ahora solo se ha probado en macOS.
- **Archivos en macOS y Windows.** Copia archivos o carpetas, pasa al otro equipo y pega. Se envían cuando pegas. Un Mac los recibe en segundo plano, y una ventana pequeña muestra por dónde van.
- **Cifrado.** La entrada del teclado y del ratón viaja por DTLS y los archivos por TLS. Consulta [Cifrado por defecto](/blog/encryption-by-default/).
- **18 idiomas.** Toda la interfaz. Consulta [RoamKey en 18 idiomas](/blog/eighteen-languages/).
- **Instaladores firmados.** Para macOS con Apple silicon, macOS 15 o posterior, y para Windows 10 de 64 bits o posterior. La aplicación de macOS está notarizada por Apple. En Linux, RoamKey se compila desde el código fuente.

![Clic en “Usar como equipo principal” y arrastre de las tarjetas de dos equipos a la disposición, donde se convierten en fichas conectadas](/media/setup.en.webp)

Lo que ha cambiado desde la primera versión está en las [páginas del registro de cambios](/changelog/).

## Qué todavía no incluye

- **Paquetes para Linux.** No hay paquete para Linux ni instalador para los Mac con Intel. Ambos se compilan desde el código fuente.
- **Archivos en Linux.** Copiar y arrastrar archivos todavía no se admite en Linux, y copiar archivos desde y hacia Windows es nuevo y necesita más pruebas.
- **Un equipo principal Linux con X11.** Con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. Todavía no se ha probado organizar varios equipos en Linux.
- **Más que texto sin formato en el portapapeles.** No se sincronizan imágenes ni texto con formato.
- **Actualizaciones automáticas.** RoamKey no se actualiza solo. Las versiones nuevas se instalan a mano.
- **Teléfonos y tabletas.** No hay versión para teléfonos ni tabletas.
- **Uso fuera de la red local.** RoamKey funciona solo en la red local.

Un problema conocido: en Windows, un comando enviado con `roamkey cli` puede perderse.

## Pruébalo

[Descarga RoamKey](/download/), instálalo en dos equipos y cruza el puntero. Úsalo solo en una red de confianza, y añade solo equipos que reconozcas. Si algo no funciona, [abre una incidencia en GitHub](https://github.com/xanto-ai/roamkey/issues). Ahora mismo ayudan más los informes desde escritorios Windows y Linux.

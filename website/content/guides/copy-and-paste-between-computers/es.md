---
title: Cómo copiar y pegar entre dos equipos con RoamKey
description: Qué hace la sincronización del portapapeles de RoamKey, cuáles son sus límites (texto sin formato de hasta 100 MiB, archivos en macOS y Windows) y cómo desactivarla en un equipo.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t004
product: 0.19.5
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Copia texto en un equipo, lleva el puntero a otro y pega: RoamKey envía el texto. Admite texto sin formato de hasta 100 MiB por copia y, en macOS y Windows, también archivos y carpetas. El uso compartido está activado en las conexiones nuevas y cada dirección tiene su propio interruptor en cada equipo, así que puedes desactivarlo.

## Copiar texto

1. Selecciona texto en un equipo y cópialo como siempre.
2. Lleva el puntero al otro equipo.
3. Pega como siempre.

![Texto copiado en un Mac que se pega en una ventana de un equipo con Windows](/media/clipboard.en.webp)

Funciona en los dos sentidos y entre sistemas distintos. También funciona con un equipo que no está junto al equipo principal. Entre dos equipos controlados, el texto pasa por el equipo principal.

El uso compartido empieza cuando un equipo se conecta. No hace falta llevar antes el puntero a ese equipo. Un detalle: el texto que copiaste antes de añadir un equipo no se envía después. Cópialo de nuevo.

## Copiar archivos en macOS y Windows

1. Copia archivos o carpetas en Finder o en el Explorador de archivos.
2. Lleva el puntero al otro equipo.
3. Presiona Comando+V en macOS o Ctrl+V en Windows.

Al copiar solo se anuncia la lista de archivos. Los archivos en sí se envían, cifrados, cuando pegas. Esto significa que el equipo desde el que copiaste debe seguir conectado, y seguir teniendo los archivos, en ese momento.

![Dos archivos copiados en un Mac aparecen en una carpeta de otro Mac después de pegar](/media/files.en.webp)

- En un Mac, pega una vez en una ventana de Finder o en el escritorio y sigue con otra cosa. Los archivos aparecen en esa carpeta cuando están completos. La primera vez, macOS pregunta si RoamKey puede controlar Finder.
- En cualquier otra aplicación de un Mac, RoamKey no pega por sí solo si la descarga tarda más de 15 segundos. Te avisa cuando los archivos están listos y tú vuelves a presionar Comando+V.
- En un Mac, una ventana pequeña en la esquina superior derecha muestra lo que está llegando, con un botón para cancelar. En Windows, una descarga de más de 50 MB muestra un aviso cuando empieza.
- Solo se trata así el atajo de pegado simple. Pegar desde un menú se comporta como de costumbre.

![La ventana pequeña en la esquina de un Mac: una transferencia en curso con su barra de progreso y otra terminada](/media/window-transfer.en.webp)

Copiar archivos hacia y desde Windows es nuevo y necesita más pruebas. Linux todavía no admite la copia de archivos. Los detalles están en [Copiar archivos](/docs/copying-files/).

## Los límites

- **Solo texto sin formato.** No se conserva el formato. Las imágenes no se sincronizan, ni tampoco el texto enriquecido.
- **Hasta 100 MiB por copia.** El límite cuenta bytes en UTF-8, no caracteres: una letra del inglés ocupa un byte y la mayoría de los caracteres chinos ocupan tres. El texto más largo no se envía, y una notificación lo indica. Se queda en el portapapeles del equipo donde lo copiaste.
- **El texto largo necesita algo más.** Copiar texto de más de unos pocos kilobytes es nuevo y solo se ha probado en macOS, todavía no en Windows ni en Linux. Los dos equipos necesitan una versión compatible con texto largo, y el puerto TCP de RoamKey tiene que estar abierto. En Linux tiene algunos límites propios. Consulta [Texto largo](/docs/clipboard-sync/#long-text).
- **El otro equipo debe estar conectado.** Una copia hecha en un equipo controlado mientras el equipo principal no está conectado no se guarda para más tarde.
- **Copias muy rápidas.** RoamKey mira el portapapeles a intervalos cortos. Dos copias hechas casi en el mismo instante pueden llegar como una sola.

## Desactivarlo en un equipo

Cada conexión tiene cuatro interruptores. El texto y los archivos son independientes, y también lo son las dos direcciones.

| Interruptor en Configuración | Qué permite |
| --- | --- |
| **Compartir el portapapeles con el otro equipo** | El texto que copias en este equipo va a ese equipo |
| **Aceptar el portapapeles del otro equipo** | El texto copiado en ese equipo se pone en el portapapeles de este equipo |
| **Enviar archivos** | Los archivos que copias o arrastras en este equipo pueden ir a ese equipo |
| **Recibir archivos** | Los archivos copiados o arrastrados en ese equipo pueden llegar a este equipo |

Para cambiarlos en el equipo principal:

1. En la ventana del equipo principal, abre el menú de la ficha del equipo y elige **Detalles…**. Se abre Configuración con la fila de ese equipo desplegada.
2. Desactiva los interruptores que no quieras.

![Los cuatro interruptores de uso compartido de una conexión en la ventana “Configuración”: dos para el portapapeles y dos para los archivos, todos activados](/media/window-sharing.en.webp)

El cambio surte efecto al instante y se conserva tras reiniciar. Para cada dirección se comprueban los dos equipos, así que una dirección se cierra en cuanto uno de los dos la tiene desactivada. En un equipo controlado, los interruptores del equipo principal están en **Configuración**, en Conexiones entrantes.

Desactivar los interruptores de texto deja activada la copia de archivos, y al revés. En un equipo que no puede recibir archivos, como un equipo con Linux, **Enviar archivos** y **Recibir archivos** aparecen atenuados.

## Mantén las contraseñas fuera

Algunas copias nunca deberían salir del equipo.

- En **Configuración**, en Privacidad del portapapeles, elige **Administrar** y selecciona las aplicaciones cuyas copias nunca se comparten, por ejemplo un gestor de contraseñas. RoamKey comprueba qué aplicación está en primer plano en el momento de copiar.
- En macOS, las copias que una aplicación marca como ocultas se excluyen automáticamente. La mayoría de los gestores de contraseñas marcan así sus copias.

![La ventana “Privacidad del portapapeles” con dos aplicaciones excluidas y un selector para añadir otra](/media/window-clipboard-privacy.en.webp)

La lista se guarda en cada equipo, así que configúrala en todos los equipos donde copies contraseñas.

## Dónde leer más

- [Sincronización del portapapeles](/docs/clipboard-sync/) describe cada interruptor y las claves correspondientes del archivo de configuración.
- [Copiar archivos](/docs/copying-files/) trata del arrastre de archivos por el borde de la pantalla y de los límites en Windows.
- [Cifrado](/docs/encryption/) explica cómo se protege la conexión entre los equipos.

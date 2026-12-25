---
title: RoamKey 0.19.2
description: Arrastra un equipo nuevo a su sitio, copia texto de hasta 100 MiB, recibe archivos en segundo plano en un Mac y escribe con mala conexión sin perder teclas.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: Las palabras RoamKey 0.19.2 junto al logotipo de RoamKey
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 se publicó el 25/12/2026. Mejora cuatro cosas: añadir un equipo, copiar texto largo, recibir archivos en un Mac y escribir con una mala conexión. La versión pública anterior era la 0.19.0.

El [registro de cambios del código fuente](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) incluye además una versión entre las dos, con dos correcciones para equipos que cambian a otra red. Nunca se publicó por separado. Sus correcciones llegan con esta versión, y todo lo que sigue es nuevo desde la 0.19.0.

## Arrastra un equipo nuevo a su sitio

Arrastra la tarjeta de un equipo nuevo desde **Equipos pendientes de añadir** a la disposición y suéltala. El equipo se conecta y queda donde lo sueltas, también entre otros dos. Esto sustituye a los botones **Permitir** e **Ignorar**.

![Una tarjeta se arrastra a un sitio libre del lienzo; un contorno discontinuo muestra dónde quedará el equipo](/media/window-drag-card.en.webp)

Para dejar fuera un equipo, cierra su tarjeta (**No añadir**). Para añadirlo sin arrastrar, elige **Añadir** en el menú de la tarjeta. Hay más información en [Añadir un equipo](/docs/adding-a-computer/).

## Copia texto de hasta 100 MiB

Ahora se puede copiar a otro equipo texto de hasta 100 MiB. En la 0.19.0, el texto de más de unos 4 KB se perdía sin ningún aviso. El texto largo viaja por la misma conexión cifrada que los archivos.

- Una notificación te avisa cuando un texto es demasiado largo, cuando el otro equipo tiene una versión demasiado antigua y cuando un texto no llegó. Durante una transferencia lenta, una notificación dice que el texto se está recibiendo y la siguiente que ya puedes pegarlo.
- Los dos equipos necesitan la 0.19.2. Un equipo con una versión anterior sigue recibiendo el texto corto.
- Copiar texto largo solo se ha probado hasta ahora en macOS, todavía no en Windows ni en Linux.

Las condiciones y los límites están en [Cómo funciona la sincronización del portapapeles](/docs/clipboard-sync/#long-text).

## Los archivos llegan a un Mac en segundo plano

Suelta archivos en una ventana de Finder o en el escritorio de un Mac, o presiona ⌘V ahí una vez, y sigue con otra cosa. Los archivos aparecen en esa carpeta cuando están completos. La primera vez que pegas así, macOS pregunta si RoamKey puede controlar Finder.

![Unos archivos se sueltan en una carpeta, el trabajo sigue en otra parte y los archivos aparecen en la carpeta cuando están completos](/media/files-background.webp)

Una ventana pequeña en la esquina de la pantalla muestra qué está llegando, de qué equipo y cuánto ha llegado, con un botón para cancelar. Después dice adónde fueron los archivos o por qué no llegaron. Pertenece al propio RoamKey, así que no depende de los ajustes de notificaciones del Mac. Hay más información en [Copiar y arrastrar archivos](/docs/copying-files/#the-transfer-window-on-a-mac).

![La ventana pequeña en la esquina de un Mac: una transferencia en curso con su barra de progreso y otra terminada](/media/window-transfer.en.webp)

## Escribir con una mala conexión

Mientras controlas otro equipo, cada pulsación de tecla y cada clic se repiten hasta que ese equipo los confirma. Por eso un corte breve de la red ya no pierde ni duplica ninguna tecla: lo que escribiste se ejecuta en orden.

- Si la conexión sigue cortada más de 5 segundos, el ratón y el teclado vuelven al equipo principal. Una notificación dice cuántas pulsaciones de teclas no llegaron y a qué equipo. No se escriben solas más tarde.
- El atajo que devuelve el ratón funciona siempre, también mientras la conexión está cortada.
- Los dos equipos necesitan la 0.19.2. Con una versión anterior en cualquiera de los dos lados, las teclas se comportan como antes.
- Esto se ha probado entre Mac, todavía no en un equipo real con Windows o Linux.

Los detalles están en [Escribir con una mala conexión](/docs/arranging-computers/#typing-over-a-poor-connection).

## Otros cambios y correcciones

- **Cambio de red.** Los equipos se vuelven a conectar solos después de cambiar a otra red o de volver. En la 0.19.0, a veces había que reiniciar RoamKey para ello.
- **Conexiones anteriores a la búsqueda automática.** Vuelven a encontrar su equipo cuando el nombre de host de este cambia con la red, y ya no lo confunden con otro equipo del mismo nombre.
- **Poner un equipo entre otros dos.** Una ficha que sueltas entre otras dos ahora se coloca entre ellas de una sola vez. Si la sueltas en el centro de una ficha, las dos siguen intercambiando sus lugares.
- **El puntero en un Mac controlado.** Ya no se queda atascado ahí cuando se pierde por el camino la señal de que soltaste el botón derecho, central o lateral del ratón.
- **Archivos soltados en una ventana de Finder.** En versiones recientes de macOS, se perdían si tocabas el ratón o el teclado durante la transferencia. Eso ya no ocurre.
- **Archivos soltados en otra aplicación de un Mac.** Si un clic, una pulsación de tecla o un desplazamiento cancela la entrega, los archivos se guardan ahora un día en lugar de borrarse.
- **Discos exFAT.** En un Mac ya se pueden dejar archivos en una carpeta de un disco exFAT.
- **Equipos que todavía no han aceptado unirse.** Ya no se muestran en la ventana del equipo principal. Su tarjeta aparece cuando aceptan.

## Límites conocidos

- Copiar archivos desde y hacia Windows sigue siendo nuevo. Todavía no se ha probado de principio a fin en un escritorio de Windows real.
- En Windows, un comando enviado con `roamkey cli` puede perderse.

## Actualización

Actualiza todos tus equipos a la vez. Copiar texto largo y repetir las pulsaciones perdidas solo funciona cuando los dos equipos tienen la 0.19.2.

RoamKey no comprueba si hay versiones nuevas ni se actualiza solo. Descarga el instalador de la [página de descarga](/download/), sal de RoamKey, instala esta versión sobre la anterior y haz lo mismo en tus otros equipos. Se conservan la configuración y las conexiones. En Linux y en los Mac con Intel, compílalo desde el código fuente; consulta [Compilar desde el código fuente](/docs/building-from-source/).

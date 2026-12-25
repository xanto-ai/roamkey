---
title: Copiar y arrastrar archivos entre equipos Mac y Windows
description: Copia archivos en un equipo y pégalos en otro, o arrástralos por el borde de la pantalla. Cómo funciona la transferencia, dónde llegan los archivos y qué límites tiene.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre copiar archivos, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copia archivos o carpetas en Finder (macOS) o en el Explorador de archivos (Windows), pasa a otro equipo y pega. Los archivos se envían solo cuando pegas. También puedes arrastrarlos por el borde de la pantalla. Funciona entre Mac y equipos con Windows. En Windows es nuevo y necesita más pruebas, y Linux todavía no lo admite.

![Dos archivos copiados en un Mac aparecen en una carpeta de otro Mac después de pegar](/media/files.en.webp)

## Copiar y pegar

Se pueden pegar en otro equipo archivos y carpetas, uno o varios y de cualquier tamaño. Al copiar solo se anuncia la lista de archivos. Los bytes se mueven cuando presionas **⌘V** (macOS) o **Ctrl+V** (Windows) en el equipo que recibe.

En macOS:

1. RoamKey retiene el ⌘V y descarga los archivos en `~/Library/Caches/RoamKey/received/`.
2. Los coloca en el portapapeles como URL de archivo normales y después envía el ⌘V a la aplicación. Finder, o cualquier aplicación que acepte archivos pegados, los copia en el destino.
3. Si la descarga tarda más de 15 segundos, RoamKey no pega automáticamente. Muestra una notificación; presiona ⌘V otra vez para pegar.

En Windows funciona igual con Ctrl+V. Los archivos se descargan en `%LOCALAPPDATA%\RoamKey\Cache\received\`, se colocan en el portapapeles como una lista de archivos y después se envía Ctrl+V al programa.

Una descarga de más de 50 MB muestra una notificación al empezar. Los fallos también muestran una notificación y se anotan en el registro.

## Los interruptores para archivos

Copiar archivos y arrastrarlos por el borde de la pantalla dependen de dos interruptores por cada pareja de equipos: **Enviar archivos** (`file_send`) y **Recibir archivos** (`file_receive`). Son independientes de los interruptores del texto del portapapeles; consulta [Un interruptor para cada dirección](/docs/clipboard-sync/#one-switch-for-each-direction).

![Los cuatro interruptores de uso compartido de una conexión en la ventana “Configuración”: dos para el portapapeles y dos para los archivos, todos activados](/media/window-sharing.en.webp)

Los archivos siguen la misma ruta que el texto. Esto incluye un equipo principal que hace de relé entre dos equipos controlados.

## Cómo funciona la transferencia

- **Atajo.** Solo se retiene el ⌘V (macOS) o el Ctrl+V (Windows) simples. ⌘⇧V, Ctrl+Shift+V y Edición → Pegar en un menú se comportan como siempre.
- **Transporte.** Los archivos van por TLS sobre TCP, en el mismo número de puerto que el tráfico de entrada por UDP (`4252` de forma predeterminada). El equipo que inicia la conexión de entrada abre también la conexión TCP, así que no hace falta ningún emparejamiento adicional. La conexión se autentica con los mismos certificados; el certificado del servidor debe coincidir con el que se vio en la sesión de entrada activa.
- **Relé.** Un equipo intermedio transmite los archivos directamente y no los escribe en su disco.
- **Tamaño.** Los archivos se transmiten por fragmentos, así que su tamaño no afecta al uso de memoria. Las transferencias se ejecutan en hilos propios, de modo que la entrada sigue respondiendo durante una copia grande.
- **Archivos recibidos.** Las dos últimas descargas se quedan en la caché hasta que se reinicie, así que volver a pegar los mismos archivos funciona sin una segunda descarga.
- **Disponibilidad.** El equipo de origen debe seguir conectado y seguir teniendo los archivos copiados cuando pegas.

## Qué equipos pueden participar

macOS y Windows admiten la transferencia de archivos, en todas las combinaciones. Cada equipo lo anuncia al conectarse. Linux no participa en las ofertas de archivos ni en los arrastres, y tampoco un equipo con Windows que ejecute una versión anterior a esta función. El teclado, el ratón y el portapapeles de texto funcionan con ellos como siempre.

Para un equipo así, la ventana de configuración atenúa **Enviar archivos** y **Recibir archivos** y muestra “El otro equipo aún no admite la transferencia de archivos”, o “Este equipo aún no admite la transferencia de archivos” cuando el que no puede es este equipo. Los valores de los interruptores no cambian.

Si arrastras archivos hacia un equipo que no puede recibirlos, recibes una notificación (una notificación de macOS o un aviso en la bandeja de Windows). Si un equipo anuncia una copia de archivos a un equipo que no admite archivos, aparece una nota en la ventana de configuración.

## Arrastrar archivos por el borde de la pantalla

Copiar y arrastrar archivos en Windows es nuevo y necesita más pruebas. Espera algunos fallos y, por favor, [cuéntanos lo que encuentres](https://github.com/xanto-ai/roamkey/issues).

En Windows, selecciona archivos o carpetas en el Explorador de archivos o en el escritorio, mantén presionado el botón izquierdo y cruza el borde de pantalla configurado. Un icono pequeño con el nombre y el número de archivos sigue al puntero en el otro equipo. Suelta sobre una ventana del Explorador de archivos o sobre el escritorio y los archivos se copian allí. Presiona Esc antes de soltar para cancelar. Los archivos de origen se quedan donde estaban y el portapapeles no se toca.

![Entre dos Mac: un archivo se arrastra desde una carpeta más allá del borde de la pantalla y se suelta en una carpeta del otro equipo; el original se queda donde estaba](/media/drag-file.webp)

El arrastre funciona en ambos sentidos, entre Windows y macOS y entre dos equipos con Windows.

## Soltar en la ventana de un programa en Windows

Soltar en la ventana de un programa, como la zona de subida de un navegador o una ventana de chat, es **experimental**. RoamKey entrega los archivos cuando han llegado todos. Mantén la ventana y el puntero donde soltaste, con una diferencia de unos pocos píxeles. Un clic nuevo, una tecla presionada, un desplazamiento, otra ventana delante o un puntero que se ha alejado cancelan la entrega. En macOS puedes alejar el puntero después de soltar; en Windows no.

Tras una entrega cancelada, los archivos se guardan en `%LOCALAPPDATA%\RoamKey\Cache\drops\` y se muestran en el Explorador de archivos. Las carpetas de ahí se limpian al cabo de un día. Lo mismo ocurre cuando sueltas sobre la barra de tareas o sobre otro lugar que no admite archivos. Tampoco se puede soltar en programas que se ejecutan como administrador.

## Nombres de archivo y vínculos en Windows

- **Nombres de archivo.** Los nombres que Windows no permite se modifican al llegar: los caracteres prohibidos pasan a ser `_`, los nombres reservados como `CON` reciben un `_`, se quitan los espacios y puntos finales y se acortan los nombres demasiado largos. Si el nombre ya existe, se le añade un número (`report (1).txt`). Un aviso enumera lo que se renombró. Si la ruta final superara los 259 caracteres, la transferencia falla y lo indica.
- **Vínculos simbólicos** y uniones no se transfieren. Una carpeta arrastrada que contiene un vínculo no se transfiere en absoluto, y un aviso explica el motivo. Al pegar, los vínculos se omiten y el resto llega con un aviso.

## Límites en Windows

- **Los avisos necesitan la ventana o el icono de la bandeja.** Los avisos de Windows son globos de la bandeja que muestra la aplicación RoamKey. Si solo se ejecuta el servicio en segundo plano (`roamkey daemon`), no se muestran; el registro solo indica que no se mostró un aviso, sin su texto.
- **Acceso controlado a carpetas.** Si *Acceso controlado a carpetas* de Seguridad de Windows está activado (de forma predeterminada está desactivado), Windows puede impedir que RoamKey escriba en el Escritorio o en Documentos y mostrar su propio aviso. Esto no se ha probado.
- **Pestañas del Explorador de archivos y lugares especiales.** Soltar en una ventana del Explorador de archivos con pestañas (Windows 11) solo funciona cuando RoamKey puede saber qué pestaña está bajo el puntero. Si no puede, o si la ventana muestra Inicio, Este equipo, una biblioteca, la Papelera de reciclaje, resultados de búsqueda o el interior de un zip, los archivos van a la carpeta de recepción (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) y se muestran en el Explorador de archivos. Si sueltas sobre el icono de una subcarpeta, los archivos van a la carpeta que muestra la ventana, no a la subcarpeta. Los iconos soltados en el escritorio los coloca Windows, no el puntero.
- **Las entregas grandes** muestran el aviso de “recibiendo” cuando han llegado 50 MB, sin el tamaño total.

## Límites en todos los sistemas

- **No junto al equipo principal.** No se admite arrastrar archivos desde un equipo controlado que no está junto al equipo principal hacia el equipo principal, porque el puntero tendría que pasar por otro equipo controlado. Copia y pega en su lugar. Otros dos límites del arrastre están en [Organiza tus equipos](/docs/arranging-computers/#limits).
- **Primeros datos lentos.** Una transferencia que no recibe nada durante 30 segundos se considera una conexión perdida; esto también se aplica entre Mac. Los primeros datos de una transferencia pueden tardar hasta 2 minutos, para dar tiempo a que el sistema pida acceso. Los archivos que existen solo en la nube (OneDrive, iCloud) y que el sistema tarda más que eso en descargar pueden notificarse como una conexión perdida.
- **Texto.** Los límites del texto del portapapeles están en [Cómo funciona la sincronización del portapapeles](/docs/clipboard-sync/#limits).

---
title: Copiar y arrastrar archivos entre equipos Mac y Windows
description: Copia archivos en un equipo y pégalos en otro, o arrástralos por el borde de la pantalla. Cómo funciona la transferencia, dónde llegan los archivos y qué límites tiene.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: El título de esta página sobre copiar archivos, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copia archivos o carpetas en Finder (macOS) o en el Explorador de archivos (Windows), pasa a otro equipo y pega. Los archivos se envían solo cuando pegas. También puedes arrastrarlos por el borde de la pantalla. Funciona entre Mac y equipos con Windows. En Windows es nuevo y necesita más pruebas, y Linux todavía no lo admite.

![Dos archivos copiados en un Mac aparecen en una carpeta de otro Mac después de pegar](/media/files.en.webp)

## Copiar y pegar

Se pueden pegar en otro equipo archivos y carpetas, uno o varios y de cualquier tamaño. Al copiar solo se anuncia la lista de archivos. Los bytes se mueven cuando presionas **⌘V** (macOS) o **Ctrl+V** (Windows) en el equipo que recibe.

En macOS, presiona ⌘V una vez en una ventana de Finder o en el escritorio y sigue con otra cosa. RoamKey pregunta a Finder qué carpeta está abierta en ese momento, descarga en segundo plano y deja allí los archivos, tarde lo que tarde. La primera vez, macOS pregunta si RoamKey puede controlar Finder. Si no lo permites, pegar en Finder funciona como en las demás aplicaciones, tal como se describe más abajo, salvo que esa primera vez presionas ⌘V una vez más. Puedes cambiarlo más tarde en Ajustes del Sistema → Privacidad y seguridad → Automatización. Una ventana de Finder que no muestra una carpeta real, como Recientes, los resultados de una búsqueda o una etiqueta, no puede recibir los archivos directamente: pegar ahí también funciona como en las demás aplicaciones.

En cualquier otra aplicación de macOS:

1. RoamKey retiene el ⌘V y descarga los archivos en `~/Library/Caches/RoamKey/received/`.
2. Los coloca en el portapapeles como URL de archivo normales y después envía el ⌘V a la aplicación.
3. Si la descarga tarda más de 15 segundos, RoamKey no pega automáticamente, porque para entonces puede que estés haciendo otra cosa. Te avisa cuando los archivos están listos; presiona ⌘V otra vez para pegar.

En Windows funciona igual con Ctrl+V. Los archivos se descargan en `%LOCALAPPDATA%\RoamKey\Cache\received\`, se colocan en el portapapeles como una lista de archivos y después se envía Ctrl+V al programa.

En Windows, una descarga de más de 50 MB muestra un aviso al empezar, y un fallo también. En macOS, una ventana pequeña muestra ambas cosas; se describe en la sección siguiente. Los fallos también se anotan en el registro.

## La ventana de transferencia en un Mac

Una transferencia que dura más de un segundo aparece en una ventana pequeña en la esquina superior derecha de la pantalla del Mac que recibe: qué está llegando, de qué equipo, cuánto ha llegado y un botón para cancelar. Puede haber varias transferencias a la vez, cada una en su propia fila; se muestran cinco filas como máximo, primero las que están en curso. La ventana dice adónde fueron los archivos y desaparece a los pocos segundos; un fallo se queda hasta que lo cierras. Pertenece al propio RoamKey, así que no depende de los ajustes de notificaciones del Mac.

![La ventana pequeña en la esquina de un Mac: una transferencia en curso con su barra de progreso y otra terminada](/media/window-transfer.en.webp)

En la carpeta nunca hay un archivo a medias. Los archivos se reúnen primero en la caché propia de RoamKey y solo después se mueven a la carpeta, así que una transferencia cancelada o interrumpida no deja nada allí. Si entretanto la carpeta se elimina o cambia de nombre, o su disco está lleno o desconectado, los archivos se guardan un día en `~/Library/Caches/RoamKey/drops/`, y la ventana lo indica. Para una carpeta en otro disco, el disco de arranque también necesita espacio libre suficiente, y los archivos se copian una vez más al final.

## Los interruptores para archivos

Copiar archivos y arrastrarlos por el borde de la pantalla dependen de dos interruptores por cada pareja de equipos: **Enviar archivos** (`file_send`) y **Recibir archivos** (`file_receive`). Son independientes de los interruptores del texto del portapapeles; consulta [Un interruptor para cada dirección](/docs/clipboard-sync/#one-switch-for-each-direction).

![Los cuatro interruptores de uso compartido de una conexión en la ventana “Configuración”: dos para el portapapeles y dos para los archivos, todos activados](/media/window-sharing.en.webp)

Los archivos siguen la misma ruta que el texto. Esto incluye un equipo principal que hace de relé entre dos equipos controlados.

## Cómo funciona la transferencia

- **Atajo.** Solo se retiene el ⌘V (macOS) o el Ctrl+V (Windows) simples. ⌘⇧V, Ctrl+Shift+V y Edición → Pegar en un menú se comportan como siempre.
- **Transporte.** Los archivos van por TLS sobre TCP, en el mismo número de puerto que el tráfico de entrada por UDP (`4252` de forma predeterminada). El equipo que inicia la conexión de entrada abre también la conexión TCP, así que no hace falta ningún emparejamiento adicional. La conexión se autentica con los mismos certificados; el certificado del servidor debe coincidir con el que se vio en la sesión de entrada activa.
- **Relé.** Un equipo intermedio transmite los archivos directamente y no los escribe en su disco.
- **Tamaño.** Los archivos se transmiten por fragmentos, así que su tamaño no afecta al uso de memoria. Las transferencias se ejecutan en hilos propios, de modo que la entrada sigue respondiendo durante una copia grande.
- **Archivos recibidos.** Las dos últimas descargas se quedan en la caché hasta que se reinicie, así que volver a pegar los mismos archivos funciona sin una segunda descarga. Pegar en Finder en macOS no deja nada en la caché y vuelve a descargar la próxima vez.
- **Disponibilidad.** El equipo de origen debe seguir conectado y seguir teniendo los archivos copiados cuando pegas.

## Qué equipos pueden participar

macOS y Windows admiten la transferencia de archivos, en todas las combinaciones. Cada equipo lo anuncia al conectarse. Linux no participa en las ofertas de archivos ni en los arrastres, y tampoco un equipo con Windows que ejecute una versión anterior a esta función. El teclado, el ratón y el portapapeles de texto funcionan con ellos como siempre.

Para un equipo así, la ventana de configuración atenúa **Enviar archivos** y **Recibir archivos** y muestra “El otro equipo aún no admite la transferencia de archivos”, o “Este equipo aún no admite la transferencia de archivos” cuando el que no puede es este equipo. Los valores de los interruptores no cambian.

Si arrastras archivos hacia un equipo que no puede recibirlos, recibes una notificación (una notificación de macOS o un aviso en la bandeja de Windows). Si un equipo anuncia una copia de archivos a un equipo que no admite archivos, aparece una nota en la ventana de configuración.

## Arrastrar archivos por el borde de la pantalla

Copiar y arrastrar archivos en Windows es nuevo. La transferencia en sí se ha probado entre un Mac y un equipo con Windows, pero copiar, arrastrar y pegar todavía no se ha probado de principio a fin en un escritorio de Windows real. Espera algunos fallos y, por favor, [cuéntanos lo que encuentres](https://github.com/xanto-ai/roamkey/issues).

En Windows, selecciona archivos o carpetas en el Explorador de archivos o en el escritorio, mantén presionado el botón izquierdo y cruza el borde de pantalla configurado. Un icono pequeño con el nombre y el número de archivos sigue al puntero en el otro equipo. Suelta sobre una ventana del Explorador de archivos o sobre el escritorio y los archivos se copian allí. Presiona Esc antes de soltar para cancelar. Los archivos de origen se quedan donde estaban y el portapapeles no se toca.

En un Mac, el arrastre funciona de la misma manera. Suelta sobre una ventana de Finder, el icono de una carpeta o el escritorio y sigue con lo tuyo. No importa si haces clic, escribes, te desplazas, cambias de aplicación o cierras la ventana: los archivos aparecen allí cuando están completos. Un nombre que ya existe recibe un número. Una ventana de Finder que no muestra una carpeta real, como Recientes, los resultados de una búsqueda o una etiqueta, no admite que sueltes archivos en ella: en ese caso se quedan un día en la carpeta de recepción (`~/Library/Caches/RoamKey/drops/`).

![Unos archivos se sueltan en una carpeta, el trabajo sigue en otra parte y los archivos aparecen en la carpeta cuando están completos](/media/files-background.webp)

El arrastre funciona en ambos sentidos, entre Windows y macOS y entre dos equipos con Windows.

![Entre dos Mac: un archivo se arrastra desde una carpeta más allá del borde de la pantalla y se suelta en una carpeta del otro equipo; el original se queda donde estaba](/media/drag-file.webp)

## Soltar en la ventana de un programa

Soltar en la ventana de un programa, como la zona de subida de un navegador o una ventana de chat, es **experimental**, tanto en macOS como en Windows. El programa necesita los archivos completos, así que RoamKey los entrega cuando han llegado todos. Un clic nuevo, una tecla presionada o un desplazamiento antes de eso cancelan la entrega. En Windows también la cancelan otra ventana delante o un puntero que se ha alejado más de unos pocos píxeles, así que mantén la ventana y el puntero donde soltaste. En macOS puedes alejar el puntero después de soltar, pero el lugar donde soltaste debe seguir visible: si otra ventana lo tapa cuando los archivos han llegado, la entrega también se cancela.

Tras una entrega cancelada, los archivos se guardan un día. En macOS están en `~/Library/Caches/RoamKey/drops/`, y la ventana de transferencia ofrece mostrarlos en Finder. En Windows están en `%LOCALAPPDATA%\RoamKey\Cache\drops\` y se muestran en el Explorador de archivos. En Windows ocurre lo mismo cuando sueltas sobre la barra de tareas o sobre otro lugar que no admite archivos. Tampoco se puede soltar en programas que se ejecutan como administrador.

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

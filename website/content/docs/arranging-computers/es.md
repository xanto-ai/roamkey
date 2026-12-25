---
title: Organiza tus equipos como están sobre tu mesa
description: Arrastra las fichas de la disposición del equipo principal para definir qué borde de pantalla lleva a qué equipo. Cómo se mueven las fichas, cómo cruza el puntero y los límites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre cómo organizar los equipos, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

En el equipo principal, la ventana principal muestra una disposición con una ficha por equipo. Arrastra las fichas hasta que coincidan con el lugar donde están los equipos sobre tu mesa. Dos fichas que comparten un borde son vecinas: lleva el puntero más allá de ese borde y pasa al otro equipo. La disposición se guarda automáticamente.

![Se arrastra la ficha de un equipo a otro lado de la disposición; un contorno discontinuo marca dónde quedará](/media/arrange.en.webp)

## Las fichas

La ficha del propio equipo principal lleva la marca **Equipo principal**. Cada ficha muestra el nombre del equipo sobre el fondo de pantalla de ese mismo equipo, nítido de forma predeterminada. Si pones el puntero sobre una ficha, el fondo se vuelve cristal esmerilado en unos 0,2 segundos; al retirarlo, vuelve a verse nítido. La ficha de este equipo en la primera pantalla y en la ventana de un equipo controlado se comporta igual. Una ficha que no está conectada aparece en gris y dice "Sin conexión".

## Dónde queda un equipo nuevo

Las fichas se colocan en una cuadrícula de celdas iguales, una por equipo. No hay límite de equipos que puedas organizar.

Un equipo que arrastras queda donde sueltas su tarjeta. Un equipo que añades con **Añadir** en el menú de su tarjeta ocupa la celda libre más cercana al equipo principal que toque a un equipo que ya esté en la disposición. Por eso los equipos añadidos así uno tras otro quedan en el orden en que los añades. Los cuatro primeros quedan a la derecha, luego a la izquierda, debajo y encima del equipo principal. Los siguientes llenan las esquinas y el siguiente anillo hacia fuera.

![Una disposición crece de tres equipos en fila a cinco y luego a nueve alrededor del equipo principal, y el puntero los visita cruzando los bordes que comparten](/media/grid-nine.webp)

## Mover una ficha

- Arrastra una ficha (también la del propio equipo principal) y suéltala. Un contorno discontinuo muestra dónde quedará. Si la sueltas en el centro de otra ficha, las dos intercambian sus lugares. Si la sueltas entre dos fichas contiguas, una al lado de la otra o una encima de la otra, cerca del borde que comparten, se coloca entre ellas: las fichas de un lado se desplazan una celda hacia fuera y todo conserva su orden. Si la sueltas en un espacio vacío, queda en el sitio más cercano que toque a otro equipo.
- O selecciona una ficha y pulsa una tecla de flecha, o abre el menú de la ficha y elige **Mover a la izquierda**, **Mover a la derecha**, **Subir** o **Bajar**. La ficha se mueve una celda o intercambia el lugar con el equipo de esa celda. Si esa celda no se puede usar, la ficha va al lugar utilizable más cercano en esa dirección. Cuando no hay ninguno, ves "No hay espacio en ese lado".
- Los equipos siempre forman un solo bloque conectado. Cuando un movimiento dejaría un equipo aislado, este se acerca a los demás. El contorno discontinuo muestra el sitio final.
- La nueva disposición surte efecto para el puntero al instante y se guarda automáticamente. Se mantiene igual tras reiniciar y cuando un equipo se desconecta y vuelve.

![Una ficha se arrastra entre dos equipos, y las fichas de un lado le hacen sitio](/media/window-insert.en.webp)

## Mover el puntero entre equipos

Lleva el puntero más allá del borde que tienen en común dos fichas y pasa al vecino, a la altura o la anchura correspondiente. Las esquinas no conectan, y un borde sin vecino detiene el puntero dentro de la pantalla.

El puntero puede cruzar varios equipos seguidos (el equipo principal, luego B, luego C) y volver por el mismo camino. Siempre sigue siendo el teclado y el ratón del equipo principal. Un equipo con varios monitores cuenta como una sola ficha; el puntero cruza por el borde exterior de todo su escritorio.

El texto del portapapeles también se comparte con los equipos que no están junto al equipo principal, según los interruptores habituales. Copiar y arrastrar archivos funciona entre Mac y equipos con Windows; consulta [Copiar y arrastrar archivos](/docs/copying-files/).

Si un equipo del camino está sin conexión, el puntero lo atraviesa en línea recta hasta el siguiente equipo conectado. Un equipo al que solo se puede llegar rodeando el que está sin conexión no es accesible por el momento. Su ficha dice "Hay un equipo sin conexión en medio; ahora no se puede llegar a este".

![Un equipo está sin conexión, y la ficha que hay detrás indica que ahora no se puede llegar a él](/media/window-unreachable.en.webp)

## El menú de una ficha

- **Identificar** hace que ese equipo muestre su nombre en su propia pantalla durante unos segundos. Solo se ofrece para equipos que ejecutan una versión con esta función.
- **Detalles…** abre **Configuración** con la fila de ese equipo desplegada.
- **Eliminar** te pide confirmación y después quita el equipo de la disposición; deja de estar añadido en este equipo principal. El equipo vuelve a su pantalla de inicio y los demás cierran el hueco. No vuelve solo: tras el siguiente **Buscar** aparece de nuevo en **Equipos pendientes de añadir**, y tienes que añadirlo otra vez. Entonces se coloca de nuevo, no en su antigua celda. El equipo principal no se puede eliminar, ni tampoco un equipo que añadiste por dirección IP (elimina ese en **Configuración**).

![El menú abierto de una ficha con los cuatro movimientos, “Identificar”, “Detalles” y “Eliminar”](/media/window-menu.en.webp)

**Ajustar a la ventana**, un botón de la disposición, cambia la escala de la disposición. Con muchas fichas puedes acercar la vista y desplazarte.

La opción **Posición** de una conexión (en **Configuración** y en la línea de comandos) sigue funcionando. Ahora significa "la celda justo al lado del equipo principal en ese lado". Si ya hay un equipo allí, los dos intercambian el lugar.

## Fondo de pantalla en las fichas

Una ficha puede mostrar dos cosas, y viajan de forma distinta.

- **El fondo de pantalla nítido.** Cada equipo genera una versión reducida de su fondo de pantalla, de 640 píxeles como máximo en el lado más largo. El equipo principal la obtiene por la conexión cifrada, y solo de un equipo al que está conectado en ese momento. Nunca se incluye en el anuncio de la red local ni se ofrece a un equipo que todavía está pendiente de añadir ni a ningún otro equipo. Se guarda solo en memoria, no en disco ni en el registro. El archivo del fondo de pantalla en sí nunca sale del equipo. El equipo principal la obtiene cuando se conecta un equipo y cuando cambian sus colores, y la pide de nuevo cada 30 segundos; sin ninguna ventana abierta no obtiene nada. Los dos equipos necesitan esta versión: con una versión anterior, la ficha conserva los bloques de color.
- **Los bloques de color.** Cada equipo también calcula 40 bloques de color (8 de ancho y 5 de alto; cada uno es el color medio de su parte del fondo de pantalla) y los incluye en su anuncio en la red local. Solo estos 40 colores son públicos. Nada en 40 bloques puede leerse como texto ni como un rostro, pero cualquier otro dispositivo de la misma red puede verlos.

Hasta que llega la versión nítida, la ficha muestra una versión desenfocada hecha con los 40 bloques de color. Cuando no hay ningún fondo de pantalla disponible, la ficha recibe un color propio que nunca cambia para ese equipo.

Cuando un fondo de pantalla tiene una versión clara y otra oscura, la ficha muestra la que hay en el escritorio de ese equipo: la versión que fijaste en los ajustes del sistema o, si no, la que corresponde al modo claro o al oscuro. Un cambio de fondo de pantalla, o del modo claro u oscuro, llega al equipo principal en unos 20 segundos, o en hasta unos 50 segundos para la versión nítida si se pierde un anuncio.

Un fondo de pantalla no se puede leer cuando es un color liso, un fondo de vídeo o uno de unos pocos formatos de archivo. Tampoco se lee cuando el archivo está en un lugar que haría que macOS pida permiso: discos externos o de red, las carpetas Escritorio, Documentos o Descargas, e iCloud. RoamKey no lee desde allí para que no aparezca ningún aviso de permiso. La ficha muestra su color propio hasta que muevas el archivo a otro sitio.

No hay ningún interruptor para esto en la interfaz. La variable de entorno `ROAMKEY_NO_WALLPAPER`, pensada para pruebas, hace que un equipo se comporte como si no tuviera ningún fondo de pantalla legible: no envía ninguna de las dos formas.

## Escribir con una mala conexión

Mientras controlas otro equipo, cada pulsación de tecla y cada clic se numeran y se repiten hasta que ese equipo los confirma. Por eso un corte breve de la red no pierde ni duplica ninguna tecla: lo que escribiste se ejecuta en orden en cuanto se recupera la conexión.

- Si la conexión sigue cortada más de 5 segundos, el ratón y el teclado vuelven al equipo principal. Una notificación dice cuántas pulsaciones de teclas no llegaron y a qué equipo, nunca qué teclas. No se escriben solas más tarde, porque para entonces puede que estés trabajando en otro sitio. Mira qué hay en ese equipo y vuelve a escribir lo que falte.
- El atajo que devuelve el ratón funciona siempre, también mientras la conexión está cortada.
- Los dos equipos necesitan una versión con esta función. Con una versión anterior en cualquiera de los dos lados, las teclas se comportan como antes.
- Esto se ha probado entre Mac, todavía no en un equipo real con Windows o Linux.

## Límites

- No se admite arrastrar archivos de un equipo controlado a otro equipo controlado; copia y pega en su lugar. Arrastrar archivos desde el equipo principal, a través de un equipo, hasta uno más lejano no se ha verificado.
- Mientras se mantiene presionado un botón del ratón, por ejemplo al seleccionar texto o arrastrar una ventana, el puntero no pasa de un equipo controlado al siguiente. Se queda dentro del borde de pantalla del primero. Suelta el botón y empuja de nuevo. Un arrastre de archivos que empieza en el equipo principal es la excepción.
- Un equipo que ejecuta una versión anterior a la disposición funciona como antes. Solo se puede entrar en él cuando está justo al lado del equipo principal, y no se puede usar como paso hacia otro equipo. No tiene **Identificar** y no puede asumir el papel de equipo principal ni cedérselo a otro.
- Todavía no se ha probado organizar varios equipos en Linux. Puede que allí la disposición, el cruce de varios equipos y las fichas con fondo de pantalla no funcionen como se describe.
- Edita a mano la tabla `[arrangement]` del archivo de configuración solo mientras RoamKey no esté en ejecución. Un cambio hecho mientras funciona no surte efecto y se sobrescribe la próxima vez que RoamKey guarde la disposición. Consulta [El archivo de configuración](/docs/configuration/).

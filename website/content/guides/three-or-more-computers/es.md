---
title: Cómo usar un teclado y un ratón con tres o más equipos
description: Cómo organizar tres o más equipos en RoamKey, en fila o en cuadrícula, qué ocurre en un borde sin vecino y cómo cambiar el equipo principal más adelante.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t006
product: 0.19.5
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Elige un equipo como principal y arrastra cada uno de los demás a la disposición. Cada equipo se convierte en una ficha de una cuadrícula, y colocas las fichas de modo que coincidan con tu mesa. El puntero cruza por donde dos fichas comparten un borde y puede cruzar varios equipos seguidos. No hay límite de equipos.

## Añade los equipos

1. Abre RoamKey en todos los equipos.
2. En el equipo con el teclado y el ratón, haz clic en **Usar como equipo principal**.
3. Los demás aparecen como tarjetas en **Equipos pendientes de añadir**. Arrastra a la disposición cada uno que reconozcas y suéltalo en el lugar que ocupa en tu mesa. Un contorno discontinuo muestra dónde quedará; también puede ser entre dos equipos.

Si eliges **Añadir** en el menú de una tarjeta, el equipo recibe la celda libre más cercana al equipo principal. El primero que añades así queda a la derecha del equipo principal, el segundo a la izquierda, el tercero debajo y el cuarto encima. Los siguientes ocupan las esquinas y después el siguiente anillo. Puedes cambiar la disposición en cualquier momento.

![Una disposición crece de tres equipos en fila a cinco y luego a nueve alrededor del equipo principal, y el puntero los visita cruzando los bordes que comparten](/media/grid-nine.webp)

## Cómo funciona la cuadrícula

- El lienzo es una cuadrícula de celdas iguales y cada equipo ocupa una celda.
- Un equipo con varios monitores es una sola ficha. El puntero cruza por el borde exterior de todo su escritorio.
- Dos fichas que comparten un borde son vecinas. El puntero cruza ese borde a la altura o la anchura correspondiente.
- Las esquinas no se conectan. El puntero llega a una ficha que está en diagonal respecto a otra solo a través de fichas que comparten un borde.
- Los equipos siempre forman un único bloque conectado. Si un movimiento dejara un equipo aislado, se lo vuelve a pegar a los demás.

## Una fila

Tres pantallas una al lado de otra son un ejemplo sencillo: el equipo principal en el centro, un equipo a la izquierda y otro a la derecha.

El equipo principal no tiene que estar en el centro. Con el equipo principal a la izquierda, luego el equipo B y luego el equipo C, llegas a C cruzando B: lleva el puntero más allá del borde derecho del equipo principal y después más allá del borde derecho de B. Vuelve por el mismo camino. Estés donde estés, sigue siendo el teclado y el ratón del equipo principal.

![Se arrastra la ficha de un equipo a otro lado del lienzo; un contorno discontinuo marca dónde quedará](/media/arrange.en.webp)

## Una cuadrícula

Los equipos también pueden estar encima y debajo. Un portátil que está bajo un monitor recibe la celda de debajo de la ficha de ese equipo.

![Nueve equipos en una cuadrícula en el lienzo: el equipo principal en el centro y ocho equipos conectados alrededor](/media/window-nine.en.webp)

## Mover una ficha

- Arrastra una ficha y suéltala. Un contorno discontinuo muestra dónde quedará. Esto también vale para la ficha del equipo principal.
- Suelta una ficha en el centro de otra y las dos intercambian su lugar.
- Suelta una ficha entre otras dos, cerca del borde que comparten, y se coloca entre ellas. Las fichas de un lado le hacen sitio.
- O selecciona una ficha y presiona una tecla de flecha, o abre el menú de la ficha y elige **Mover a la izquierda**, **Mover a la derecha**, **Subir** o **Bajar**. Cuando no hay sitio libre en esa dirección, RoamKey dice «No hay espacio en ese lado».
- Con muchas fichas, **Ajustar a la ventana** cambia la escala del lienzo.

![Una ficha se arrastra entre dos equipos, y las fichas de un lado le hacen sitio](/media/window-insert.en.webp)

La nueva disposición surte efecto al instante y se guarda. Sigue ahí después de reiniciar y después de que un equipo se desconecte y vuelva.

Cada ficha muestra el fondo de pantalla de su equipo. Si aun así no sabes cuál es cuál, **Identificar** en el menú de una ficha hace que ese equipo muestre su nombre en su propia pantalla durante unos segundos.

## Bordes sin vecino

Un borde sin ninguna ficha al lado se comporta como el borde de una pantalla normal: el puntero se detiene allí.

Cuando un equipo del medio está sin conexión, el puntero lo salta en línea recta hasta el siguiente equipo que está conectado. Un equipo al que solo se puede llegar rodeando al que está sin conexión no es accesible por el momento. Su ficha lo indica.

![Un equipo está sin conexión, y la ficha que hay detrás indica que ahora no se puede llegar a él](/media/window-unreachable.en.webp)

## Portapapeles y archivos con varios equipos

El texto del portapapeles se comparte con todos los equipos conectados, también con los que no están junto al equipo principal. Entre dos equipos controlados pasa por el equipo principal.

Los archivos se pueden copiar y pegar entre Mac y equipos con Windows de la misma manera. Arrastrar archivos tiene límites:

- No se admite arrastrar archivos de un equipo controlado a otro equipo controlado. Cópialos y pégalos.
- Arrastrar archivos desde el equipo principal, a través de un equipo, hasta otro más lejano no se ha verificado.

## Otros límites que conviene conocer

- Mientras se mantiene presionado un botón del ratón, el puntero no pasa de un equipo controlado al siguiente. Suelta el botón y empuja de nuevo. Un arrastre de archivos que empieza en el equipo principal es la excepción.
- Todavía no se ha probado organizar varios equipos en Linux.

## Cambia el equipo principal

Para trabajar con el teclado y el ratón de otro equipo, haz clic en **Convertir este equipo en el principal** en su ventana de RoamKey.

- La disposición se conserva. Todos los equipos mantienen sus posiciones relativas.
- Los demás equipos siguen solos al nuevo equipo principal y no tienes que añadirlos de nuevo. Un equipo que tiene activado **Preguntar antes de unirse a un equipo principal** pregunta primero, y un equipo en el que pulsaste **Desconectar** no lo sigue.
- Si el equipo principal anterior está sin conexión, el botón está desactivado. Haz clic en **Desconectar** y después en **Usar como equipo principal**. Es un nuevo comienzo y hay que volver a añadir los demás equipos.

Los detalles y los mensajes que puedes ver están en [Cambiar el equipo principal](/docs/changing-the-host/).

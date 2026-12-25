---
title: "Añadir un equipo: arrastrarlo, Buscar o su dirección IP"
description: Cómo arrastrar un equipo nuevo a la disposición del equipo principal o dejarlo fuera, cuándo pulsar Buscar y cómo añadir un equipo por su dirección IP si no se encuentra.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre cómo añadir un equipo, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Un equipo nuevo aparece en el equipo principal como una tarjeta en **Equipos pendientes de añadir**. Arrastra la tarjeta a la disposición para conectarlo, o ciérrala (**No añadir**) para dejarlo fuera. Si falta un equipo, pulsa **Buscar** para volver a buscar. Si la detección no lo encuentra, añádelo por su dirección IP en **Configuración**.

![Clic en “Usar como equipo principal” y arrastre de las tarjetas de dos equipos a la disposición, donde se convierten en fichas conectadas](/media/setup.en.webp)

## Arrastrar un equipo nuevo a la disposición

Un equipo que nunca se ha añadido en este equipo principal y que anuncia "Soy tuyo" no está conectado. Se muestra como una tarjeta en la sección **Equipos pendientes de añadir** de la ventana del equipo principal, debajo del lienzo. Una tarjeta se parece a una ficha: tiene el fondo de pantalla del equipo, desenfocado hasta que se añade, su nombre, su sistema y su dirección, y el estado "Pendiente de añadir". Mientras no hayas arrastrado un primer equipo, una animación breve muestra cómo se hace.

![La ventana del equipo principal con un equipo conectado en el lienzo y, debajo, las tarjetas de dos equipos nuevos pendientes de añadir](/media/window-allow.en.webp)

Arrastra la tarjeta a la disposición y suéltala. Un contorno discontinuo muestra dónde quedará el equipo; también puede ser entre dos equipos. Si la sueltas sobre un equipo que ya está ahí, el equipo nuevo va al sitio libre más cercano y no mueve nada más. Si sueltas fuera de la disposición o presionas Esc, no se añade nada y la tarjeta se queda.

![Una tarjeta se arrastra a un sitio libre del lienzo; un contorno discontinuo muestra dónde quedará el equipo](/media/window-drag-card.en.webp)

El equipo principal se conecta al equipo de inmediato, lo coloca donde soltaste y lo recuerda. El registro es la propia conexión en la configuración del equipo principal. Cuando ese equipo se reinicia o cambia de dirección, o cuando dejas de ser el equipo principal y vuelves a serlo, se reconecta sin preguntar. El portapapeles y los archivos se comparten según los interruptores habituales desde el momento en que se conecta (consulta [Valores predeterminados de uso compartido](/docs/configuration/#sharing-defaults)); no tienes que llevar el puntero hasta él antes. Lo que copiaste antes de añadirlo no se envía después; cópialo otra vez.

Añadir un equipo significa que recibe tu entrada de teclado y ratón y que comparte el portapapeles y los archivos con este equipo. Añade solo equipos que reconozcas.

## Añadirlo desde el menú o dejarlo fuera

El menú de una tarjeta se abre con un clic derecho, o con Intro cuando la tarjeta está seleccionada con el teclado.

- **Añadir** hace lo mismo sin arrastrar. El equipo va al sitio automático descrito en [Organizar los equipos](/docs/arranging-computers/#where-a-new-computer-lands).
- **No añadir** no conecta y quita la tarjeta. El botón de cierre que aparece en la esquina de la tarjeta mientras el puntero está encima hace lo mismo. Un equipo que descartaste permanece en silencio, aunque se desconecte y vuelva o cambie de dirección, hasta que pulses **Buscar** o vuelvas a hacer que este equipo sea el principal. La decisión se guarda en la configuración, así que también se mantiene después de reiniciar RoamKey.

![El menú abierto de una tarjeta con las opciones “Añadir” y “No añadir”](/media/window-card-menu.en.webp)

Varios equipos pueden esperar al mismo tiempo, y cada uno se añade o se descarta por separado. No hay ningún equivalente en la línea de comandos para añadir o descartar.

## Antes de añadirlo

Hasta que lo añadas, el equipo principal no se conecta a ese equipo y no le da un lugar en el lienzo. No le envía entrada de teclado ni de ratón, texto del portapapeles ni avisos de archivos, e ignora cualquier cambio del portapapeles que ese equipo intente hacer.

La tarjeta permanece hasta que actúes; no caduca. Desaparece cuando el equipo sale de la red (unos diez segundos después de que dejen de llegar sus anuncios) y vuelve si el equipo sigue esperando. Si la ventana del equipo principal no está visible, no aparece de golpe ni envía ninguna notificación; la tarjeta está ahí cuando abres la ventana. Dejar de ser el equipo principal borra todas las tarjetas. Los equipos que descartaste siguen descartados hasta la próxima vez que pulses **Buscar**.

En el equipo pendiente de añadir, que ya se ha unido a este equipo principal, la ventana dice "Esperando a que el equipo principal se conecte". Debajo hay una línea con el nombre del equipo principal entre comillas: "En “…”, arrastra este equipo a la disposición". El mismo texto aparece también cuando el equipo principal todavía no ha llamado, así que no siempre significa que haya una tarjeta esperando.

![La ventana de un equipo que se ha unido a un equipo principal y espera a que allí lo arrastren a la disposición](/media/window-member-waiting.en.webp)

Un equipo que todavía no ha aceptado unirse a este equipo principal, porque su propia pregunta sobre la unión sigue abierta, no se muestra en la ventana del equipo principal. Su tarjeta aparece cuando acepta.

## Equipos por los que no se pregunta

Los equipos a los que este equipo principal se conectó en una versión que todavía no preguntaba por los equipos nuevos, y los equipos que añadiste por dirección IP, se conectan sin una tarjeta así. Consulta [Cómo cifra RoamKey la conexión](/docs/encryption/#known-risks).

Tener que añadir un equipo protege frente a equipos en los que el equipo principal nunca ha confiado. No retira la confianza que este equipo concedió antes. Un equipo al que este se unió una vez como equipo principal permanece en la lista de equipos autorizados de este equipo (**Configuración**, Conexiones entrantes) hasta que te desconectes de él o te unas a otro equipo principal. Convertir este equipo en el principal no lo quita, así que ese equipo principal anterior todavía puede conectarse sin que lo añadas de nuevo. Quítalo de esa lista si ya no debe poder hacerlo.

## Deshacer que añadiste un equipo

Elige **Eliminar** en la ficha del equipo, o elimina el equipo en **Configuración**, en Conexiones salientes. Volverá a preguntar después del siguiente **Buscar**, o la próxima vez que este equipo se convierta en el principal.

## Volver a buscar con Buscar

**Buscar** vuelve a buscar y muestra "Buscando equipos cercanos…". La búsqueda termina a los 15 segundos, o antes si se encontraron equipos nuevos y no ha aparecido nada nuevo durante 4 segundos. Después informa de uno de estos resultados:

- "Se encontraron N equipos" o "No hay equipos nuevos cerca". El segundo no se muestra mientras haya equipos pendientes de añadir, así que nunca aparece junto a sus tarjetas.
- "Se encontraron N equipos nuevos; arrástralos a la disposición para añadirlos" cuando todos los equipos nuevos están pendientes de añadir, o "Se encontraron N equipos nuevos; M pendientes de añadir" cuando solo esperan algunos. Cuando los hayas añadido o descartado todos, la línea cambia a "Se encontraron N equipos".

Los equipos que ya están en la ventana conservan su posición y su conexión. Un equipo que quitaste de la disposición o eliminaste en **Configuración** no se vuelve a crear solo. Vuelve la próxima vez que pulses **Buscar** o que hagas que este equipo sea el principal, y hay que añadirlo de nuevo. Pulsar **Buscar** también recupera las tarjetas de los equipos que descartaste.

Una tarjeta se pone gris justo después de soltarla. Si el equipo no se añadió, la tarjeta se puede volver a usar pasados cinco segundos.

## Si no se encuentra ningún equipo

RoamKey muestra "No se encontraron otros equipos" con tres cosas que comprobar:

- Comprueba que estén en la misma red que este equipo.
- Comprueba que RoamKey esté abierto en ellos.
- También puedes añadir uno con su dirección IP.

![La ventana del equipo principal cuando la búsqueda no encontró ningún otro equipo, con cosas que revisar y un enlace para añadir uno por dirección IP](/media/window-not-found.en.webp)

Comprueba también que **Detección mDNS** esté activada en **Configuración** (Detección en la red) en cada equipo, y que nada bloquee el multicast en la red local. El firewall de cada equipo también tiene que dejar pasar a RoamKey; consulta [Firewall y puertos](/docs/command-line/#firewall-and-ports).

## Añadir un equipo por su dirección IP

Es el recurso para cuando la detección no encuentra un equipo. Es el procedimiento manual de las versiones anteriores.

1. En el equipo principal, abre **Configuración** y, en Conexiones salientes, pulsa **Añadir**. Introduce el nombre de host o la dirección IP del otro equipo (y el puerto y el lado cuando se pidan).
2. En el otro equipo, abre **Configuración** y, en Conexiones entrantes, pulsa **Autorizar**. Introduce la huella digital del certificado del equipo principal, que este muestra en General.

Una conexión añadida así no tiene una huella digital registrada, así que el equipo principal no comprueba qué equipo responde; se comporta como en las versiones anteriores. El equipo aparece en la ventana del equipo principal como cualquier otro.

---
title: Añadir un equipo con Permitir, Buscar o su dirección IP
description: Cómo entra un equipo nuevo en el equipo principal. Qué hacen Permitir e Ignorar, cuándo pulsar Buscar y cómo añadir un equipo por su dirección IP si no se encuentra.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre cómo añadir un equipo, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Un equipo nuevo aparece en el equipo principal en **Equipos nuevos encontrados**. Haz clic en **Permitir** para conectarlo o en **Ignorar** para dejarlo fuera. Si falta un equipo, pulsa **Buscar** para volver a buscar. Si la detección no lo encuentra, añádelo por su dirección IP en **Configuración**.

![Clic en “Usar como equipo principal” y luego en “Permitir” en dos equipos encontrados, que pasan a mostrarse como fichas conectadas](/media/setup.en.webp)

## Permitir o ignorar un equipo nuevo

Un equipo que nunca se ha permitido en este equipo principal y que anuncia "Soy tuyo" no está conectado. Aparece en la sección **Equipos nuevos encontrados** de la ventana del equipo principal. La sección explica: "Una vez permitido, el equipo nuevo recibirá todo lo que hagas con tu teclado y tu ratón, y compartirá el portapapeles y los archivos con este equipo. Permite solo equipos que reconozcas.". Cada fila muestra el nombre y la dirección del equipo, y dos botones.

- **Permitir** se conecta al equipo de inmediato, lo coloca en la disposición y lo recuerda. El registro es la propia conexión en la configuración del equipo principal. Cuando ese equipo se reinicia o cambia de dirección, o cuando dejas de ser el equipo principal y vuelves a serlo, se reconecta sin preguntar. El portapapeles y los archivos se comparten según los interruptores habituales desde el momento en que se conecta (consulta [Valores predeterminados de uso compartido](/docs/configuration/#sharing-defaults)); no tienes que llevar el puntero hasta él antes. Lo que copiaste antes de pulsar **Permitir** no se envía después; cópialo otra vez. Dónde queda la ficha se describe en [Organizar los equipos](/docs/arranging-computers/).
- **Ignorar** no conecta y quita el aviso. Un equipo que ignoraste permanece en silencio, aunque se desconecte y vuelva o cambie de dirección, hasta que pulses **Buscar** o vuelvas a hacer que este equipo sea el principal. La decisión se guarda en la configuración, así que también se mantiene después de reiniciar RoamKey.

Varios equipos pueden esperar al mismo tiempo, y cada uno se permite o se ignora por separado. No existe un equivalente de **Permitir** e **Ignorar** en la línea de comandos.

![La ventana del equipo principal con un equipo conectado y dos nuevos en la lista de abajo, cada uno con un botón “Ignorar” y un botón “Permitir”](/media/window-allow.en.webp)

## Antes de hacer clic en Permitir

Hasta que pulses **Permitir**, el equipo principal no se conecta a ese equipo y no le da un lugar en la disposición. No le envía entrada de teclado ni de ratón, texto del portapapeles ni avisos de archivos, e ignora cualquier cambio del portapapeles que ese equipo intente hacer.

El aviso permanece hasta que actúes; no caduca. Desaparece cuando el equipo sale de la red (unos diez segundos después de que dejen de llegar sus anuncios) y vuelve si el equipo sigue esperando. Si la ventana del equipo principal no está visible, no aparece de golpe ni envía ninguna notificación; el aviso está ahí cuando abres la ventana. Dejar de ser el equipo principal borra todos los avisos. Los equipos que ignoraste siguen ignorados hasta la próxima vez que pulses **Buscar**.

En el equipo que se va a permitir, que ya se ha unido a este equipo principal, la ventana dice "Esperando a que el equipo principal se conecte". Debajo hay una línea con el nombre del equipo principal entre comillas: "Si “…” muestra un aviso, haz clic allí en “Permitir”". El mismo texto aparece también cuando el equipo principal todavía no ha llamado, así que no siempre significa que haya un aviso esperando.

![La ventana de un equipo que se ha unido a un equipo principal y espera a que se haga clic en “Permitir” allí](/media/window-member-waiting.en.webp)

## Equipos por los que no se pregunta

Los equipos a los que este equipo principal se conectó en una versión anterior a la existencia de **Permitir**, y los equipos que añadiste por dirección IP, no son objeto de pregunta. Consulta [Cómo cifra RoamKey la conexión](/docs/encryption/#known-risks).

**Permitir** protege frente a equipos en los que el equipo principal nunca ha confiado. No retira la confianza que este equipo concedió antes. Un equipo al que este se unió una vez como equipo principal permanece en la lista de equipos autorizados de este equipo (**Configuración**, Conexiones entrantes) hasta que te desconectes de él o te unas a otro equipo principal. Convertir este equipo en el principal no lo quita, así que ese equipo principal anterior todavía puede conectarse sin un **Permitir**. Quítalo de esa lista si ya no debe poder hacerlo.

## Retirar un Permitir

Elige **Eliminar** en la ficha del equipo, o elimina el equipo en **Configuración**, en Conexiones salientes. Volverá a preguntar después del siguiente **Buscar**, o la próxima vez que este equipo se convierta en el principal.

## Volver a buscar con Buscar

**Buscar** vuelve a buscar y muestra "Buscando equipos cercanos…". La búsqueda termina a los 15 segundos, o antes si se encontraron equipos nuevos y no ha aparecido nada nuevo durante 4 segundos. Después informa de uno de estos resultados:

- "Se encontraron N equipos" o "No hay equipos nuevos cerca". El segundo no se muestra mientras haya equipos esperando tu **Permitir**, así que nunca aparece junto a sus avisos.
- "Se encontraron N equipos nuevos a la espera de que los permitas" cuando los equipos nuevos esperan tu **Permitir**, o "Se encontraron N equipos nuevos; M a la espera de que los permitas" cuando solo esperan algunos. Cuando hayas permitido o ignorado todos, la línea cambia a "Se encontraron N equipos".

Los equipos que ya están en la ventana conservan su posición y su conexión. Un equipo que quitaste de la disposición o eliminaste en **Configuración** no se vuelve a crear solo. Vuelve la próxima vez que pulses **Buscar** o que hagas que este equipo sea el principal, y hay que permitirlo de nuevo. Pulsar **Buscar** también recupera los avisos de los equipos que ignoraste.

Si pulsas un botón y no ocurre nada en cinco segundos, los botones vuelven a poder pulsarse para que repitas la elección.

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

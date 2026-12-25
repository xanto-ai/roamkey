---
title: Cómo configurar RoamKey en dos o más equipos
description: Abre RoamKey en cada equipo, haz que uno sea el principal, permite los demás y cruza el borde de la pantalla. Con los tres papeles que puede tener un equipo.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre la primera configuración, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.0
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Abre RoamKey en cada equipo. En el equipo que tiene el teclado y el ratón, haz clic en **Usar como equipo principal**. Los demás equipos aparecen solos y haces clic en **Permitir** en cada uno que reconozcas. Después lleva el puntero más allá del borde de la pantalla para controlar el siguiente equipo. No tienes que escribir ninguna dirección.

## Antes de empezar

Instala RoamKey en cada equipo; consulta [Instalar RoamKey](/docs/installation/). Los equipos deben estar en la misma red local. Usa RoamKey solo en una red de confianza; los motivos están en [Cómo cifra RoamKey la conexión](/docs/encryption/).

![La ventana de RoamKey antes de conectar nada: el nombre y la dirección del equipo y el botón “Usar como equipo principal”](/media/window-home.en.webp)

## Configura el equipo principal y conecta los demás

1. Abre RoamKey en cada equipo. Todos muestran la misma ventana pequeña: el nombre del equipo, su dirección en la red local, un botón **Usar como equipo principal** y la indicación "El equipo principal es el que tiene el teclado y el ratón". La línea de estado dice "Esperando al equipo principal…".
2. En el equipo que tiene el teclado y el ratón conectados, haz clic en **Usar como equipo principal**. La ventana se agranda y empieza a "Buscar equipos cercanos…".
3. Los demás equipos aparecen en esa ventana uno a uno, en una sección **Equipos nuevos encontrados**. Cada uno tiene un botón **Permitir** y otro **Ignorar**, y su estado dice "Esperando tu permiso". Un equipo que nunca se ha unido a un equipo principal no tiene nada que confirmar por su parte, pero el equipo principal todavía no se conecta a él.
4. Haz clic en **Permitir** en cada equipo que reconozcas. El equipo principal se conecta a él, coloca su ficha en la disposición junto a los equipos que ya están y lo recuerda. Desde entonces se conecta solo y no se te vuelve a preguntar. **Ignorar** deja el equipo sin conectar y quita el aviso.
5. Arrastra las fichas para que coincidan con la posición de los equipos sobre tu mesa.
6. Lleva el puntero al borde de la pantalla por donde la ficha de un equipo toca la ficha de este equipo. El teclado y el ratón controlan ahora ese equipo. Puedes seguir: a una ficha más allá se llega cruzando, a su vez, el borde de ese equipo.

![Clic en “Usar como equipo principal” y luego en “Permitir” en dos equipos encontrados, que pasan a mostrarse como fichas conectadas](/media/setup.en.webp)

Los pasos 3 y 4 se describen con detalle en [Añadir un equipo](/docs/adding-a-computer/), y el paso 5 en [Organizar los equipos](/docs/arranging-computers/). Un equipo que ya pertenece a otro equipo principal, o que pregunta antes, se comporta de otra manera; consulta [Quién puede controlar un equipo](/docs/who-may-control/).

## Después de la primera configuración

Cerrar la ventana no desconecta nada: RoamKey sigue funcionando en la barra de menús o en la bandeja.

Un equipo que abre RoamKey más tarde, mientras se muestra la ventana del equipo principal, aparece solo y espera tu **Permitir**. Pulsa **Buscar** si se pasó alguno por alto.

Si la detección automática no encuentra un equipo, por ejemplo en una red Wi-Fi de invitados que impide que los dispositivos se vean entre sí, añádelo a mano. Consulta [Añadir un equipo por su dirección IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Los tres papeles

Cada equipo está en uno, y solo uno, de tres estados.

| Papel | Qué ves | Qué significa |
| --- | --- | --- |
| En espera | La pantalla de inicio con **Usar como equipo principal** | No se comparte nada. Un equipo principal puede encontrar este equipo. |
| Equipo principal | Una ventana más grande con la disposición (una ficha por equipo), debajo la sección **Equipos nuevos encontrados** para los equipos que esperan tu **Permitir**, **Buscar** y **Dejar de ser el equipo principal** | El teclado y el ratón están conectados aquí. Solo el teclado y el ratón del equipo principal pueden pasar a otros equipos. El equipo principal mantiene abierta una conexión con cada equipo activado, así que cada ficha indica si está conectado. Un equipo que aún no se ha permitido no está conectado. |
| Controlado | "Conectado al equipo principal", el nombre del equipo principal, **Convertir este equipo en el principal** y **Desconectar** | Un equipo principal controla este equipo; se comparten el teclado, el ratón, el portapapeles y los archivos. El teclado y el ratón de este equipo solo actúan sobre este equipo. |

![La ventana de un equipo controlado: conectado a su equipo principal, con los botones “Desconectar” y “Convertir este equipo en el principal”](/media/window-member.en.webp)

Para pasar el papel de equipo principal a un equipo controlado, consulta [Convertir otro equipo en el principal](/docs/changing-the-host/).

## Dejar de ser el equipo principal

**Dejar de ser el equipo principal** devuelve el equipo principal a la pantalla de inicio, y los equipos que controlaba vuelven a estar en espera. Las conexiones que creó el equipo principal se quedan en su configuración, desactivadas, y la disposición también. Las posiciones siguen ahí la próxima vez que este equipo sea el principal.

Las conexiones que configuraste a mano en una versión anterior siguen funcionando en ambos sentidos como antes; consulta [Actualizar](/docs/installation/#upgrade-to-a-new-version).

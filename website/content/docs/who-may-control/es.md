---
title: Quién puede controlar un equipo y cuándo pregunta antes
description: Cuándo un equipo se une solo a un equipo principal, cuándo te pregunta antes, qué hace Desconectar y qué pasa si el equipo principal se desconecta o cambia.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre unirse a un equipo principal, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Un equipo se une solo a un equipo principal en una única situación: nunca se ha unido a uno, ve exactamente uno y no ha visto ningún otro equipo principal desde que se inició RoamKey. En cualquier otra situación te pregunta o no hace nada. Un equipo que ya se ha unido a un equipo principal solo acepta a ese.

![La ventana de un equipo controlado: conectado a su equipo principal, con los botones “Desconectar” y “Convertir este equipo en el principal”](/media/window-member.en.webp)

## Qué ocurre en cada situación

La tabla describe el equipo que sería controlado. En los mensajes, NAME representa el nombre del equipo principal.

| Situación | Qué ocurre |
| --- | --- |
| Nunca se ha unido a un equipo principal, ve exactamente uno y no ha visto ningún otro desde que se inició RoamKey | Se une automáticamente a ese equipo principal, tras observar unos 3 segundos por si aparece otro en el mismo momento. |
| Nunca se ha unido a un equipo principal, ve exactamente uno, pero ha visto dos o más desde que se inició RoamKey | No se une solo. Pregunta, igual que con un equipo principal nuevo cuando **Preguntar antes de unirse a un equipo principal** está activado: “NAME quiere controlar este equipo. ¿Prefieres unirte a él?” con **Unirse** y **No unirse**. |
| Nunca se ha unido a un equipo principal y ve varios | Los enumera (“Hay varios equipos principales cerca. Elige uno”) y espera a que elijas uno con **Unirse**. Si rechazas uno, los demás tampoco se unen automáticamente. |
| Ya se ha unido a un equipo principal | Solo acepta a ese. Cuando el equipo principal vuelve, la conexión se reanuda sola. |
| Aparece un equipo principal distinto | No se une. Pregunta: “NAME quiere controlar este equipo. ¿Prefieres unirte a él?” con **Unirse** y **No unirse**. Si te unes, el equipo principal anterior pierde el acceso de inmediato. **No unirse** se recuerda hasta que se reinicie RoamKey. |
| **Preguntar antes de unirse a un equipo principal** está activado | Se pregunta primero por cada equipo principal nuevo. Los equipos principales a los que ya pertenece se reconectan sin preguntar. |
| Presionaste **Desconectar** | El equipo principal pierde el acceso de inmediato y el equipo vuelve a la pantalla de inicio. Nunca se reconecta solo: cuando ese equipo principal está en la red, la pantalla de inicio ofrece “Volver a conectar con NAME”, y solo hacer clic ahí restablece la conexión. Hacer clic en **Usar como equipo principal** en este equipo también pone fin al estado desconectado. |

![La pregunta que hace un equipo antes de unirse a un equipo principal al que no pertenece, con los botones “No unirse” y “Unirse”](/media/window-stranger-host.en.webp)

## Preguntar antes de unirse a un equipo principal

El interruptor **Preguntar antes de unirse a un equipo principal** está en **Configuración**, en el grupo Conexiones entrantes. Actívalo si un equipo nunca debe unirse a un equipo principal nuevo sin tu respuesta. Hasta que respondas, el equipo no se muestra en la ventana de ese equipo principal.

![El interruptor “Preguntar antes de unirse a un equipo principal” en la ventana “Configuración”, activado](/media/window-ask-before.en.webp)

El registro de los equipos principales que un equipo ha visto se conserva solo mientras RoamKey está en ejecución. El motivo se explica en [Cómo cifra RoamKey la conexión](/docs/encryption/#how-a-computer-decides-to-join).

## Cuando el equipo principal se desconecta o deja de serlo

Si el equipo principal desaparece de la red porque se cerró o se suspendió, el equipo controlado se queda en su pantalla y muestra “El equipo principal está sin conexión”. Se recupera solo cuando el equipo principal vuelve.

Si el equipo principal deja de serlo, el equipo vuelve a la pantalla de inicio pero lo sigue recordando, y se une de nuevo a él cuando vuelva a ser un equipo principal.

## Dos equipos principales a la vez

Un equipo que es a su vez un equipo principal nunca se une a otro. Si dos equipos se convierten en equipo principal casi al mismo tiempo, ambos siguen siéndolo y los demás te piden que elijas.

![La ventana de un equipo que ve dos equipos principales cerca y pregunta a cuál unirse](/media/window-choose-host.en.webp)

Para pasar el papel de equipo principal de un equipo a otro a propósito, consulta [Convertir otro equipo en el equipo principal](/docs/changing-the-host/). Cómo trata el equipo principal a un equipo que se anuncia está descrito en [Añadir un equipo](/docs/adding-a-computer/).

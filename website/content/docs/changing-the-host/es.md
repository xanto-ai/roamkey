---
title: Convertir otro equipo en el principal sin perder la disposición
description: Haz clic en Convertir este equipo en el principal en un equipo controlado para pasarle el papel de equipo principal. Qué hacen los demás equipos y qué hacer si el equipo principal está sin conexión.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre el cambio de equipo principal, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

En un equipo controlado, haz clic en **Convertir este equipo en el principal**. Este equipo pasa a ser el equipo principal y el anterior pasa a ser un equipo controlado. La disposición no cambia: todos los equipos conservan sus posiciones relativas. Los demás equipos siguen al nuevo equipo principal por sí solos.

![Un equipo controlado se convierte en el equipo principal con un clic y muestra la misma disposición](/media/handover.en.webp)

## Qué hacen los demás equipos

El equipo principal anterior avisa a los demás equipos por sus conexiones cifradas, y solo se avisa a los equipos que le pertenecen. Se unen al nuevo equipo principal sin preguntar, con dos condiciones: que el nuevo equipo principal esté en la disposición que guardaron y que no hayas pulsado **Desconectar** en ellos.

- Un equipo con **Preguntar antes de unirse a un equipo principal** activado pregunta: "El equipo principal ha cedido el control a “…”. ¿Quieres unirte?", con el nombre del nuevo equipo principal entre comillas.
- Un equipo que estaba sin conexión en ese momento lo sigue cuando vuelve.

![La pregunta en un equipo controlado después de que su equipo principal haya cedido el control a otro, con los botones “No unirse” y “Unirse”](/media/window-handed-over.en.webp)

## Qué equipos se consideran permitidos

Los equipos que ya estaban en la disposición se tratan como añadidos en el nuevo equipo principal. No muestran "Pendiente de añadir", se conectan de inmediato y ocupan sus celdas anteriores.

Los equipos que aparecen después del cambio esperan a que los añadas, como de costumbre, y los arrastras a la disposición. Consulta [Añadir un equipo](/docs/adding-a-computer/).

## Cuando el equipo principal anterior está sin conexión

Cuando el equipo principal anterior está sin conexión, el botón está desactivado y dice "El equipo principal está sin conexión. Primero desconéctate de él y luego haz que este equipo sea el principal".

1. Pulsa **Desconectar**.
2. Pulsa **Usar como equipo principal**.

![La ventana de un equipo controlado cuyo equipo principal está sin conexión](/media/window-host-offline.en.webp)

Esto no es un cambio de equipo principal, así que hay que volver a añadir los demás equipos en el nuevo equipo principal.

## Otros mensajes

- "No se pudo tomar el control: el equipo principal no respondió"
- "No se pudo tomar el control: el equipo principal lo rechazó"
- "El equipo principal usa una versión anterior de RoamKey que no puede ceder el control"
- "El equipo principal está cediendo el control a otro equipo"

## Límites

Un equipo que ejecuta una versión anterior a la disposición no puede asumir el papel de equipo principal ni cedérselo a otro. Los demás límites de la disposición están en [Organizar los equipos](/docs/arranging-computers/#limits).

Lo que hace un equipo controlado cuando aparece un equipo principal distinto sin un cambio ordenado se describe en [Quién puede controlar un equipo](/docs/who-may-control/).

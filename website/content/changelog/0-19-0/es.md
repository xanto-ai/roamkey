---
title: RoamKey 0.19.0
description: La primera versión pública de RoamKey. Las fichas muestran el fondo de pantalla real de cada equipo, hay un icono nuevo y los instaladores incluyen las licencias. Con límites conocidos.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Las palabras RoamKey 0.19.0 junto al logotipo de RoamKey
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 se publicó el 22/12/2026. Es la primera versión pública de RoamKey: un teclado y un ratón para todos los equipos de tu mesa. La lista de abajo indica qué ha cambiado desde la 0.18.1.

![La ventana del equipo principal con un Mac en el centro y cuatro equipos conectados alrededor: dos con Windows, uno con Linux y otro Mac](/media/window-cross.en.webp)

## Novedades

- **Fondos de pantalla reales en las fichas.** Ahora una ficha muestra el fondo de pantalla real de su equipo, nítido de forma predeterminada. Mientras el puntero está sobre una ficha, el fondo se vuelve de cristal esmerilado. La primera pantalla y la ventana de un equipo controlado hacen lo mismo. Hasta que llega el fondo de pantalla, o si no se puede obtener, la ficha conserva los bloques de color o el degradado.
- **Cómo viaja el fondo de pantalla.** El equipo principal obtiene de cada equipo conectado una copia reducida del fondo de pantalla, de 640 píxeles como máximo en el lado más largo, por la conexión cifrada. La copia se queda en la memoria y no forma parte del anuncio en la red local. Los dos equipos necesitan esta versión.
- **Claro y oscuro.** Un fondo de pantalla que tiene una versión clara y otra oscura se muestra en la que usa el escritorio, y sigue el cambio entre el modo claro y el oscuro.
- **Un icono nuevo** para la aplicación, la bandeja y la barra de menús: una tecla partida entre dos equipos, con el puntero cruzando la unión.
- **Licencias en los instaladores.** Los instaladores incluyen la licencia de RoamKey y las de las bibliotecas que contienen.

## Correcciones

- Un evento enviado a la ventana que es mayor que el búfer del socket ya no se corta.
- Una ventana que deja de leer se desconecta en lugar de retener a las demás.

## Límites conocidos

- El texto de más de unos 4 KB no se copia al otro equipo.
- Copiar archivos desde y hacia Windows es nuevo y necesita más pruebas.
- En Windows, un comando enviado con `roamkey cli` puede perderse.

## Actualización

RoamKey todavía no se actualiza solo. Cierra RoamKey, instala esta versión sobre la anterior y haz lo mismo en tus otros equipos. Se conservan la configuración y las conexiones.

## Descarga

Los instaladores están en la [página de descarga](/download/).

| Sistema | Requisitos |
| --- | --- |
| macOS | Apple silicon, macOS 15 o posterior |
| Windows | Windows 10 de 64 bits o posterior, sin permisos de administrador |
| Linux y Mac con Intel | Compilar desde el código fuente; consulta [Compilar desde el código fuente](/docs/building-from-source/) |

Los dos instaladores están firmados, y el de macOS está notarizado por Apple. Sus sumas de verificación SHA-256 están en el archivo `SHA256SUMS.txt` de la versión. Se compilan a partir del código fuente de esta versión, que está bajo GPL-3.0-or-later. RoamKey es una versión modificada de [Mousehop](https://github.com/jondkinney/mousehop).

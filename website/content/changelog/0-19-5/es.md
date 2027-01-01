---
title: RoamKey 0.19.5
description: Recupera el control de un Mac después de que se reinicie el servicio de pantalla y mantén el puntero en pantallas reales, no en pantallas virtuales invisibles.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Las palabras RoamKey 0.19.5 junto al logotipo de RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 se publicó el 2026-12-30. Corrige dos problemas de macOS que podían dejar inaccesible un Mac controlado o enviar el puntero a una pantalla que no se podía ver. La versión pública anterior era la 0.19.2.

![Una ventana de Mac controlado muestra Studio Mac conectado a MacBook, con los botones Disconnect y Make This the Host Instead](/media/window-member.en.webp)

## Un Mac vuelve a poder controlarse después de reiniciar su servicio de pantalla

Si la pantalla de un Mac se quedaba negra y macOS pedía la contraseña sin reiniciar el Mac, RoamKey podía seguir funcionando sin una conexión activa con la pantalla de ese Mac. El puntero se negaba entonces a entrar en él, y cerrar RoamKey o instalar una versión más nueva no sustituía el proceso en segundo plano que había quedado.

En la 0.19.5, el proceso en segundo plano termina con la aplicación que lo inició y RoamKey sustituye al iniciar el que haya quedado atrás. Instala esta versión en el Mac al que mueves el puntero, especialmente si ese Mac mostró este problema.

## El puntero se queda en las pantallas visibles

Algunos programas de control remoto añaden una pantalla virtual junto al monitor. Las versiones anteriores de RoamKey podían enviar allí el puntero, donde los clics funcionaban aunque no se veía nada. RoamKey 0.19.5 usa en su lugar pantallas reales y pantallas AirPlay. Un Mac sin monitor sigue usando su pantalla virtual, por lo que se puede controlar.

## Actualiza todos los equipos

Instala la 0.19.5 en todos tus equipos para que usen la misma versión. Esta versión no cambia el comportamiento de Windows, pero mantener la misma versión evita diferencias entre el equipo principal y los equipos que controla.

El instalador de macOS está notarizado por Apple. El instalador de Windows, el programa principal y el desinstalador están firmados y llevan una marca de tiempo. Descarga los instaladores desde la [página de descargas](/download/) o consulta la [versión en GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Tus ajustes y conexiones se conservan al instalar esta versión sobre la anterior.

[^release]: Notas de la versión y archivos de RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.

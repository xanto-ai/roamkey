---
title: Comparativa entre RoamKey y Lan Mouse
description: RoamKey es una versión modificada de Mousehop, una bifurcación de Lan Mouse. Qué comparten los dos programas, en qué se diferencian y cuál encaja con cada mesa.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta comparativa junto al logotipo de RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey y Lan Mouse comparten raíces: RoamKey es una versión modificada de Mousehop, que a su vez es una bifurcación de lan-mouse[^roamkey]. RoamKey no está afiliado a ninguno de los dos proyectos ni cuenta con su respaldo, y no puede conectarse a ellos. La diferencia principal es lo que se añadió encima. RoamKey encuentra los equipos solo, organiza cualquier número de ellos en un lienzo y sincroniza texto del portapapeles y archivos; Lan Mouse tiene paquetes en varias distribuciones de Linux y todavía no admite el portapapeles[^lmreadme]. Lan Mouse es para quien quiere el proyecto original, sobre todo en Linux. RoamKey es para mesas mixtas de Mac y PC con Windows que además necesitan copiar y pegar.

## Qué tienen en común

Ambos son software libre bajo la GPL, versión 3[^lmlicense]. Ambos cifran la entrada del teclado y del ratón con DTLS, y el README de Lan Mouse lleva la misma nota que el tutorial de RoamKey: actualmente no hay mitigaciones contra ataques de canal lateral por temporización[^lmreadme]. Ambos enumeran los mismos escritorios Linux, y en ambos un equipo Linux con X11 solo puede estar en el lado receptor[^lmreadme]. Ambos tienen una interfaz de línea de comandos y un modo en segundo plano[^lmreadme].

## Lado a lado

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Precio y licencia | Gratis. GPL-3.0-or-later. | Gratuito y de código abierto. El archivo de licencia es la GNU GPL versión 3[^lmlicense], y `Cargo.toml` indica `GPL-3.0-or-later`[^lmcargo]. |
| Sistemas operativos | Instaladores para macOS 15 o posterior con Apple silicon y para Windows 10 de 64 bits o posterior. Linux se compila desde el código fuente: GNOME 45 o posterior, KDE Plasma 6.1 o posterior y la mayoría de los compositores basados en wlroots. Con X11, un equipo Linux puede ser controlado pero no puede controlar a otros equipos. | GNOME >= 45; KDE Plasma >= 6.1; la mayoría de los compositores basados en wlroots, incluidos Sway (>= 1.8), Hyprland y Wayfire; Windows; macOS. X11 solo tiene emulación de entrada, así que solo puede estar en el lado receptor. El README dice que la aplicación de macOS no está notarizada por Apple. También nombra una aplicación de prueba de concepto para Android e iOS de otro autor, que puede usarse como mando a distancia[^lmreadme]. Versiones mínimas de Windows y macOS: No verificado. |
| Cuenta o hardware especial | Sin cuenta. El equipo principal es el que tiene el teclado y el ratón conectados. | Si se necesita una cuenta: No verificado. Una conexión se establece autorizando la huella digital del certificado del otro equipo, con **Authorize** en la interfaz[^lmreadme]. |
| Portapapeles y archivos | Texto sin formato, hasta 4 KiB por copia. Archivos y carpetas en macOS y Windows (nuevo en Windows, necesita más pruebas; todavía no en Linux). No se sincronizan imágenes ni texto con formato. | Todavía no se admite el portapapeles: "Clipboard support" es un punto abierto de la hoja de ruta del README[^lmreadme]. Transferencia de archivos: No verificado; el README no la menciona. |
| Cifrado | Siempre activado: DTLS para la entrada del teclado y del ratón, TLS para los archivos. | Todo el tráfico de red está cifrado, con la implementación de DTLS de WebRTC.rs[^lmreadme]. |
| Puesta en marcha | Haz clic en **Usar como equipo principal** en el equipo que tiene el teclado y el ratón. Los demás se encuentran solos; haz clic en **Permitir** en cada uno. Arrastra las fichas a cualquier lado, en cualquier número. Añadir un equipo por dirección IP es la alternativa. | En la interfaz, haz clic en **Add** e introduce el nombre de host del otro equipo; el equipo receptor autoriza la huella digital. Un archivo de configuración, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, tiene las posiciones izquierda, derecha, arriba y abajo. Hay una interfaz de línea de comandos y un modo en segundo plano, `lan-mouse daemon`. El puerto UDP 4242, o el que elijas, tiene que estar abierto en el firewall[^lmreadme]. Detección automática: No verificado. |
| Mantenimiento | Versión 0.19.0, publicada el 2026-12-22, es la primera versión pública. | El 2026-12-24 a las 15:23 UTC, la última versión en GitHub era la v0.11.0, publicada el 2026-06-12[^lmlatest]; la anterior, la v0.10.0, es del 2024-11-07[^lmreleases]. El repositorio también tiene una etiqueta v0.12.0[^lmtags], en una confirmación del 2026-12-24, 12:48 UTC, con el mensaje "chore: Release"[^lmcommits], y crates.io mostraba la 0.12.0 como la versión estable más reciente[^lmcrates]. En ese momento la lista de versiones de GitHub no contenía la v0.12.0[^lmreleases]. El repositorio no está archivado, y su último envío es del 2026-12-24[^lmrepo]. |

## Cuándo es mejor Lan Mouse

- **Quieres un paquete para Linux.** Lan Mouse está en el repositorio oficial de Arch, en nixpkgs y en el repositorio Terra de Fedora, y en Windows puede instalarse con winget[^lmreadme]. RoamKey todavía no tiene paquete para Linux y se compila desde el código fuente.
- **Linux es tu sistema principal.** Lan Mouse cubre muchos escritorios Linux, en particular los compositores basados en wlroots como Sway y Hyprland, y su README describe un servicio de systemd[^lmreadme]. RoamKey enumera los mismos escritorios, pero sus partes más nuevas tienen límites allí: todavía no se admite copiar archivos en Linux, y no se ha probado organizar varios equipos en Linux.
- **Quieres el proyecto original.** Lan Mouse es donde empezó este código, y su repositorio tiene una etiqueta nueva, v0.12.0, en una confirmación del día en que lo comprobamos[^lmtags][^lmcommits]. RoamKey existe gracias a ese trabajo.
- **No necesitas un portapapeles compartido.** Si solo quieres mover el puntero y escribir, Lan Mouse lo hace con cifrado para todo el tráfico[^lmreadme].

## Cuándo es mejor RoamKey

- **Quieres copiar y pegar entre equipos.** RoamKey sincroniza texto del portapapeles, hasta 4 KiB por copia, y copia archivos y carpetas entre macOS y Windows. En Lan Mouse, la compatibilidad con el portapapeles sigue siendo un punto abierto de la hoja de ruta[^lmreadme].
- **No quieres escribir nombres de host.** En RoamKey el equipo principal encuentra solo los demás equipos de la red local, y un equipo nuevo no recibe nada hasta que haces clic en **Permitir**.
- **Quieres colocar los equipos libremente.** RoamKey tiene un lienzo donde arrastras fichas a cualquier lado, y el puntero puede cruzar varios equipos seguidos. El archivo de configuración de Lan Mouse tiene cuatro posiciones: izquierda, derecha, arriba y abajo[^lmreadme].
- **Usas un Mac.** La aplicación de RoamKey para macOS está firmada con un Developer ID y notarizada por Apple. El README de Lan Mouse dice que su aplicación de macOS no está notarizada[^lmreadme].
- **Quieres la interfaz en tu idioma.** RoamKey está disponible en 18 idiomas y cambia entre ellos sin reiniciar.

## Cómo cambiar

RoamKey no puede conectarse a lan-mouse, así que todos los equipos cambian a la vez[^roamkey].

1. Instala RoamKey en todos los equipos: la [página de descarga](/download/) tiene los instaladores, y [Compilar desde el código fuente](/docs/building-from-source/) cubre Linux.
2. Haz clic en **Usar como equipo principal** en el equipo que tiene el teclado y el ratón, y después en **Permitir** en cada uno de los demás; consulta [Primeros pasos](/docs/getting-started/).

RoamKey usa su propio puerto, el 4252 de forma predeterminada: UDP para la entrada y el mismo número por TCP para los archivos. Revisa la regla del firewall si la creaste a mano. [RoamKey en Linux](/guides/roamkey-on-linux/) cubre Linux con más detalle, y la [vista general](/compare/software-kvm-overview/) tiene los demás programas.

[^roamkey]: README de RoamKey para la versión 0.19.0, sección "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Repositorio de Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositorio de Lan Mouse, archivo de licencia, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Repositorio de Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Interfaz de GitHub, última versión de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Interfaz de GitHub, versiones de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: Interfaz de GitHub, etiquetas de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: Interfaz de GitHub, confirmaciones de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: Interfaz de crates.io, el paquete lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: Interfaz de GitHub, repositorio de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.

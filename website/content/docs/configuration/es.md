---
title: "El archivo de configuración de RoamKey: config.toml explicado"
description: Dónde está config.toml, un ejemplo para copiar, los cuatro interruptores de uso compartido, Comando como Control, cruzar con una tecla modificadora y las direcciones de conexión.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre el archivo de configuración, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey lee el archivo `$XDG_CONFIG_HOME/roamkey/config.toml` al iniciarse y carga los equipos que figuran en él. `$XDG_CONFIG_HOME` es `~/.config/` por defecto; en Windows, la configuración está en `%LOCALAPPDATA%\RoamKey\`. Para crear el archivo, copia el ejemplo de abajo. Las opciones de una conexión también se pueden definir en la ventana de configuración.

## Configuración de ejemplo

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` puede ser `left`, `right`, `top` o `bottom`.

![En config.toml, position indica a qué lado del equipo principal está un equipo: con left en lugar de right, su ficha está al otro lado](/media/config-file.webp)

Los símbolos de tecla de `release_bind` se llaman como en [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs). Es probable que estos nombres cambien.

## Claves que escribe RoamKey por sí mismo

La disposición hecha en el lienzo se guarda en una tabla `[arrangement]` con un `[[arrangement.cell]]` por equipo (`fp`, `x`, `y`, `name`, `os`). El equipo principal está en `x = 0, y = 0`. RoamKey reescribe la tabla cada vez que cambia la disposición, y cada equipo conserva su propia versión, que el equipo principal actualiza. No la edites mientras RoamKey está en ejecución: un cambio así no surte efecto y se sobrescribe.

RoamKey también escribe por su cuenta algunas claves cuando usas las funciones de equipo principal y de unión:

- en el nivel superior: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` y la tabla `[arrangement]`;
- en las conexiones que creó: `fingerprint`, `managed`, `entered` y `cell`.

Normalmente no las escribes a mano. Se describen en [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys).

## Valores predeterminados de uso compartido

Cada conexión tiene cuatro interruptores de uso compartido. El texto del portapapeles y los archivos van por separado: cada sentido tiene su propio interruptor, por equipo.

| Clave | Dónde | Significado |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | el texto que copias aquí va a este equipo |
| `clipboard_receive` | `[[clients]]` | el texto copiado en este equipo se aplica aquí |
| `file_send` | `[[clients]]` | los archivos que copias o arrastras aquí pueden ir a este equipo |
| `file_receive` | `[[clients]]` | los archivos copiados o arrastrados en este equipo pueden llegar aquí |

Las mismas cuatro claves existen en cada entrada `[authorized_fingerprints."<fingerprint>"]`. Allí, `*_send` significa "a este equipo por su conexión entrante" y `*_receive` significa "desde este equipo". Cómo trabajan juntos los dos extremos se describe en [Cómo funciona la sincronización del portapapeles](/docs/clipboard-sync/).

- **Conexiones nuevas.** Una conexión que añades, y un equipo que autorizas, empiezan con los cuatro interruptores activados. La ventana de configuración los muestra como **Compartir el portapapeles con el otro equipo**, **Aceptar el portapapeles del otro equipo**, **Enviar archivos** y **Recibir archivos**. Autorizar un equipo que ya está autorizado solo actualiza su nombre; sus interruptores conservan sus valores.
- **Entradas existentes.** Una entrada conserva los valores que tiene en `config.toml`.
- **Archivos escritos a mano.** Una clave de portapapeles ausente cuenta como desactivada. Una clave de archivos ausente sigue a la clave de portapapeles de la misma entrada: `file_send` sigue a `clipboard_send`, y `file_receive` sigue a `clipboard_receive`. La primera vez que RoamKey guarda el archivo escribe explícitamente las dos claves de archivos, con true o false, así que desde entonces las claves de archivos son independientes. La forma corta `"<fingerprint>" = "name"` de `authorized_fingerprints` tiene todos los interruptores desactivados.

Desactivar un interruptor surte efecto al instante y se conserva tras los reinicios.

![Los cuatro interruptores de uso compartido de una conexión en la ventana “Configuración”: dos para el portapapeles y dos para los archivos, todos activados](/media/window-sharing.en.webp)

## Comando como Control en un Mac

En un Mac, cada cliente saliente tiene un interruptor opcional **Usar Comando como Control**. Está desactivado por defecto. Es útil cuando el otro equipo ejecuta Windows o Linux: Comando+C, V, A y Z llegan allí como Ctrl+C, V, A y Z.

Es un alias en un solo sentido, no un intercambio. La tecla Control física sigue actuando como Control, mientras que Comando deja de actuar como la tecla Super o Windows del otro equipo para ese cliente. En el archivo, define `command_as_ctrl = true` en la entrada `[[clients]]`. La clave se ignora cuando el equipo que envía no ejecuta macOS.

## Exigir una tecla modificadora para cruzar

Cada cliente saliente tiene un interruptor opcional **Exigir tecla modificadora para cruzar**. Cuando está activado, llevar el puntero al borde de ese cliente no hace nada a menos que se mantenga presionada la tecla modificadora elegida. Con la tecla presionada, el cruce se comporta exactamente como el cruce automático. Sirve la tecla izquierda o la derecha.

En la ventana de configuración, elige Control, Alt / Opción, Mayús o Super / Comando / Windows. En el archivo, los ajustes de la entrada `[[clients]]` son `require_crossing_modifier = true` y `crossing_modifier = "control"`, `"alt"`, `"shift"` o `"super"`. Por defecto está desactivado, así que los clientes existentes conservan el cruce automático.

En los backends que informan de qué teclas modificadoras están presionadas en el borde, RoamKey lo comprueba antes de bloquear u ocultar el puntero. Un cruce bloqueado queda entonces en el borde de la pantalla local sin una captura y liberación breves. Esta comprobación se omite por completo mientras el interruptor está desactivado.

## Equipos con más de una dirección

Un equipo con más de una dirección, por ejemplo un portátil conectado por cable y por Wi-Fi a la vez, anuncia la dirección de cada interfaz por mDNS. RoamKey las detecta todas sin ningún ajuste. Probarlas en paralelo y usar la primera que conecte puede acabar en una ruta Wi-Fi lenta, así que puedes elegir.

La lista desplegable **Dirección de conexión** de la ventana de configuración muestra cada candidata con su dirección IP, el tipo de interfaz (Con cable o Wi-Fi) y su latencia. El tipo de interfaz lo anuncia el otro equipo; la latencia procede de una sonda ligera en segundo plano. La lista ofrece:

- **Automática**: prueba todas las candidatas en paralelo, con preferencia por la interfaz principal anunciada por mDNS. Nunca cambia por sí sola.
- **Más rápida** (el valor predeterminado): prefiere la candidata accesible con la menor latencia y se queda en ella. Solo cambia cuando la ruta activa deja de funcionar o cuando otra es mucho más rápida durante un tiempo sostenido. Cambiar significa volver a conectar, y una reconexión devuelve el puntero a este equipo. Por eso RoamKey espera una hora desde la última vez que el puntero entró en ese equipo (hasta que la conexión se reemplace de todos modos) y cambia como máximo una vez cada cinco minutos por equipo. Este modo funciona en cualquier red sin configuración.
- **Una dirección concreta**: fija la conexión a esa dirección IP solo en la red actual. La fijación se mantiene (no hay conmutación silenciosa a otra). Está ligada a una huella digital de la red (la dirección MAC de la puerta de enlace predeterminada), así que una fijación hecha en casa no rompe la conexión en otra red. Allí, RoamKey vuelve al `mode` base.

`mode` se guarda en la entrada `[[clients]]`. Las fijaciones por red se guardan en una tabla `network_locks`, con la huella digital de la red como clave y solo direcciones IP numéricas. Las direcciones detectadas, la latencia y las etiquetas de interfaz son estado en vivo y no se guardan.

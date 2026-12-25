---
title: Cómo funciona la sincronización del portapapeles entre tus equipos
description: Qué envía la sincronización del portapapeles de RoamKey, el interruptor de cada sentido y de cada equipo, cómo dejar fuera los gestores de contraseñas y sus límites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre la sincronización del portapapeles, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Copia texto en un equipo y pégalo en otro: RoamKey sincroniza el portapapeles en ambos sentidos entre los equipos conectados. Abarca texto sin formato de hasta 100 MiB por copia y, en macOS y Windows, también archivos y carpetas. Las conexiones nuevas lo tienen activado, y cada sentido se puede desactivar para cada par de equipos.

![El texto copiado en un Mac se pega en una ventana de un equipo con Windows](/media/clipboard.en.webp)

## Qué se sincroniza

- **Texto** en macOS, Windows y Linux. Se envía en cuanto lo copias.
- **Archivos y carpetas** en macOS y Windows. Solo se envían cuando pegas; consulta [Copiar y arrastrar archivos](/docs/copying-files/).

El texto del portapapeles también llega a los equipos que no están junto al equipo principal en la disposición. Un equipo que todavía está pendiente de añadir no recibe nada; consulta [Añadir un equipo](/docs/adding-a-computer/).

## Un interruptor para cada sentido

Cada sentido se controla por separado, y los dos extremos deben permitirlo para que el texto del portapapeles fluya en ese sentido.

| Sentido | Clave en `config.toml` | Dónde | En la ventana de configuración |
| --- | --- | --- | --- |
| Saliente | `clipboard_send` | cada entrada `[[clients]]` | **Compartir el portapapeles con el otro equipo** |
| Entrante | `clipboard_receive` | cada entrada `[authorized_fingerprints]` | **Aceptar el portapapeles del otro equipo** |

Con `clipboard_send` activado, lo que copias en este equipo va a ese otro equipo. Con `clipboard_receive` activado, el texto del portapapeles de ese otro equipo se aplica al portapapeles de este equipo.

![Cada dirección del portapapeles tiene su propio interruptor: con uno de ellos desactivado, las copias dejan de ir en esa dirección y siguen llegando en la otra](/media/clipboard-direction.webp)

Los archivos tienen su propio par de interruptores, `file_send` y `file_receive`, en los mismos dos lugares. El texto se rige por las claves `clipboard_*` y los archivos por las claves `file_*`, así que desactivar los archivos deja funcionando la sincronización del texto, y al revés. Se comprueban los dos extremos en cada sentido.

En un `config.toml` escrito a mano, una clave de portapapeles ausente cuenta como desactivada, y una clave de archivos ausente sigue a la clave del portapapeles. Los valores predeterminados de las conexiones nuevas están en [Valores predeterminados de uso compartido](/docs/configuration/#sharing-defaults).

## Portapapeles de un equipo controlado

Un equipo que solo es controlado no tiene una entrada `[[clients]]` para el equipo que lo controla. Aun así puede enviar su portapapeles: sus copias viajan de vuelta por la conexión entrante ya existente del controlador. Así, un equipo en el medio puede dirigir a los demás, y no tienes que configurar cada equipo como cliente de todos los demás. Los dos extremos lo permiten:

- **Equipo controlado**: `clipboard_send = true` en la entrada `[authorized_fingerprints]` del controlador (en la ventana de configuración: **Devolver el portapapeles al otro equipo**).
- **Controlador**: `clipboard_receive = true` en la entrada `[[clients]]` de ese equipo (en la ventana de configuración: **Aceptar el portapapeles del otro equipo**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

El controlador aplica el texto y lo reenvía a sus demás equipos de portapapeles, así que todos los equipos acaban con el mismo portapapeles. Las copias del equipo controlado se envían solo mientras el controlador está conectado. Una copia hecha sin conexión no se pone en cola.

## Dejar aplicaciones fuera del portapapeles

Una lista de exclusión marca las aplicaciones cuyo contenido del portapapeles nunca debe reenviarse, como los gestores de contraseñas, los editores sensibles o Mensajes de Apple. RoamKey comprueba qué aplicación está en primer plano en el momento de la copia.

En la ventana de configuración, abre **Privacidad del portapapeles → Administrar**. Tiene un selector con búsqueda de las aplicaciones que se están ejecutando en este equipo, con nombre e icono, y una lista de las aplicaciones excluidas ahora, cada una de las cuales se puede quitar con un clic.

![La ventana “Privacidad del portapapeles” con dos aplicaciones excluidas y un selector para añadir otra](/media/window-clipboard-privacy.en.webp)

En `config.toml` la lista es `clipboard_suppress_apps`, con una ranura por sistema:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Cada equipo lee y escribe solo la ranura de su propio sistema y deja las demás intactas. Así se puede usar un mismo archivo de configuración en varios equipos, por ejemplo mediante un repositorio de dotfiles, sin que un equipo escriba sus identificadores en la ranura equivocada.

## Exclusión automática en macOS

Además de tu lista, RoamKey en macOS deja fuera el contenido del portapapeles que lleva el tipo [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). Es la convención de la comunidad que usan 1Password, Bitwarden, KeePassXC y la mayoría de los gestores de contraseñas modernos, así que sus copias se excluyen sin una entrada en la lista.

## Tres o más equipos

Cada copia que envía RoamKey lleva la huella digital del certificado del equipo del que procede. RoamKey recuerda el origen y el contenido de cada copia durante 1 segundo y no vuelve a reenviar la misma. Con tres o más equipos, una copia no regresa al punto de partida: de A a B y a C no vuelve a A.

## Texto largo

Copiar texto largo es nuevo. Hasta ahora solo se ha probado en macOS, todavía no en Windows ni en Linux.

El texto corto viaja junto con el anuncio de la copia. El texto de más de unos pocos kilobytes lo recoge enseguida el otro equipo, por la misma conexión TCP cifrada que usan los archivos. Esto funciona con estas condiciones:

- **Los dos equipos necesitan una versión compatible con texto largo.** Un equipo con una versión anterior sigue recibiendo el texto corto.
- **El puerto TCP debe ser accesible.** Tiene el mismo número que el puerto UDP de la entrada, `4252` de forma predeterminada; consulta [Firewall y puertos](/docs/command-line/#firewall-and-ports).
- **Solo cuentan los interruptores del portapapeles.** El texto largo sigue `clipboard_send` y `clipboard_receive`, no los interruptores para archivos.

Una notificación te avisa cuando un texto supera el límite, cuando un equipo conectado tiene una versión demasiado antigua para el texto largo y cuando un texto largo no llegó. Durante una transferencia lenta, una notificación dice que el texto se está recibiendo y la siguiente que ya puedes pegarlo. En Windows y Linux, estas notificaciones necesitan que el proceso de la ventana de RoamKey esté en ejecución; si solo está en marcha el servicio en segundo plano, no se muestran, y el registro solo dice que no se mostró un aviso, sin su texto.

En Linux, el texto largo tiene además algunos límites propios:

- El portapapeles se lee entero dos veces por segundo mientras contiene un texto largo, porque Linux no ofrece ninguna forma poco costosa de notar un cambio.
- Copiar de nuevo el mismo texto largo no lo envía otra vez. Copia otra cosa entre medias.
- La lista de exclusión se comprueba después de leer el texto, así que no salgas de una aplicación de la lista justo después de copiar un texto largo.
- Con X11, es posible que algunos programas no puedan pegar texto muy largo. Lo que cuenta es el tamaño máximo de petición del servidor X, a menudo de unos 16 MiB.

## Límites

- **Solo texto y archivos**, y los archivos solo en macOS y Windows. No se sincronizan las imágenes ni el texto enriquecido (RTF, HTML), ni un portapapeles que contenga varios formatos a la vez.
- **Texto de hasta 100 MiB por copia.** El texto más largo no se envía, y una notificación lo indica. El portapapeles del equipo donde copiaste no se ve afectado.
- **Solo UTF-8.** Las secuencias de bytes no válidas se rechazan.
- **Copias muy rápidas pueden contar como una.** RoamKey detecta un cambio comprobando el portapapeles a intervalos, porque macOS no tiene un evento nativo para ello. Dos copias hechas en una sucesión muy rápida, dentro de una misma comprobación, pueden fusionarse.
- **Conexiones de una versión anterior.** Una conexión que el equipo principal creó automáticamente en una versión que todavía no preguntaba por los equipos nuevos no recibe texto del portapapeles hasta que el puntero haya pasado una vez a ese equipo. Consulta [Cómo cifra RoamKey la conexión](/docs/encryption/#connections-from-earlier-versions).

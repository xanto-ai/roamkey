---
title: ¿Por qué no llegó al otro equipo el texto que copié?
description: "Cuando el texto copiado no llega al otro equipo: una prueba breve y luego las causas una por una, desde los interruptores y las aplicaciones excluidas hasta el texto largo y el puerto TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Normalmente, por una de estas razones: los equipos no estaban conectados cuando copiaste, un interruptor del portapapeles está desactivado en uno de ellos, la aplicación está en la lista de aplicaciones excluidas, o el texto es largo y necesita algo más. Primero copia de nuevo una sola línea corta. Según llegue o no, sabrás dónde mirar.

## Empieza con una línea corta

Abre un editor de texto sin formato, copia unas palabras, lleva el puntero al otro equipo y pégalas allí.

![Una línea de texto copiada en un Mac se pega en un mensaje en un equipo con Windows](/media/clipboard.en.webp)

| Qué ocurre | Dónde mirar |
| --- | --- |
| La línea corta llega, y tu texto también cuando lo copias de nuevo | La primera copia se hizo demasiado pronto. Consulta «La copia se hizo demasiado pronto» |
| La línea corta llega, un texto largo no | Consulta «El texto es largo» |
| La línea corta llega, una copia de una aplicación concreta no | Consulta «La aplicación está excluida» y «No era texto sin formato» |
| Llega solo en una dirección | Consulta «Un interruptor está desactivado» |
| No llega nada en ninguna de las dos direcciones | Consulta «Los equipos no están conectados» y luego «Un interruptor está desactivado» |

## Los equipos no están conectados

El texto solo viaja entre equipos conectados. Mira la ventana del equipo principal: la ficha del otro equipo tiene que decir «Conectado». Si dice «Conectando…», «Desconectado» o «Sin conexión», resuelve eso primero; [Los equipos no se encuentran o no se conectan](/guides/computers-cannot-connect/) explica los pasos.

![La ventana del equipo principal con cuatro equipos a su alrededor: uno está conectado, uno se está conectando, uno está desconectado y uno está sin conexión](/media/window-offline.en.webp)

Un equipo que todavía espera como una tarjeta en **Equipos pendientes de añadir** tampoco recibe texto, y el equipo principal ignora lo que se copia en él. Arrastra la tarjeta a la disposición.

Cuando copias entre dos equipos controlados, el texto pasa por el equipo principal. Los dos tienen que estar conectados a él.

## La copia se hizo demasiado pronto

RoamKey no envía después lo que se perdió. Hay que copiar el texto de nuevo en estos casos:

- Lo copiaste antes de añadir el otro equipo.
- Lo copiaste mientras el otro equipo estaba en suspensión, sin conexión o desconectado. Una copia así no se guarda para más tarde, en ninguna de las dos direcciones.
- Copiaste dos cosas casi en el mismo instante. RoamKey mira el portapapeles a intervalos, y dos copias muy rápidas pueden contar como una.

**Copia otra cosa entre medias.** RoamKey no envía el mismo texto corto dos veces seguidas, aunque la primera copia no haya llegado nunca. Copia primero cualquier otra palabra, espera un segundo y luego copia tu texto de nuevo. Esto vale para cada «copia de nuevo» de esta página.

Hay un caso especial. Si el equipo principal se conectó por sí solo a un equipo en una versión antigua, que todavía no preguntaba por los equipos nuevos, ese equipo no recibe texto hasta que hayas llevado el puntero a él una vez.

## Un interruptor está desactivado

Cada dirección tiene su propio interruptor, y los dos equipos tienen que permitirla. Un solo interruptor desactivado, en cualquiera de los dos lados, detiene esa dirección y deja que la otra siga funcionando.

![Dos equipos con un interruptor para cada dirección del portapapeles: cuando uno está desactivado, la copia se detiene en una barrera, y la otra dirección sigue abierta](/media/clipboard-direction.webp)

Estos son los interruptores cuando un equipo es el principal y controla al otro:

| Dirección | En el equipo principal | En el equipo controlado |
| --- | --- | --- |
| Del equipo principal al equipo controlado | **Compartir el portapapeles con el otro equipo** | **Aceptar el portapapeles del otro equipo** |
| Del equipo controlado al equipo principal | **Aceptar el portapapeles del otro equipo** | **Devolver el portapapeles al otro equipo** |

1. En el equipo principal, abre el menú de la ficha del equipo y elige **Detalles…**. Se abre Configuración con su fila desplegada.
2. En el equipo controlado, abre **Configuración** y despliega la fila del equipo principal en Conexiones entrantes.
3. Activa lo que falte. Surte efecto al instante. Luego copia otra palabra y, después, tu texto de nuevo.

Las conexiones nuevas empiezan con todos estos interruptores activados. Aun así, tres cosas pueden dejarlos desactivados: alguien los desactivó, la conexión procede de una versión anterior a la 0.18.0 o la entrada de `config.toml` se escribió a mano. En una entrada así, una clave de portapapeles ausente cuenta como desactivada. Las claves figuran en [Valores predeterminados de uso compartido](/docs/configuration/#sharing-defaults).

Los interruptores **Enviar archivos** y **Recibir archivos** no influyen en el texto.

## La aplicación está excluida

RoamKey puede hacer que las copias de las aplicaciones que elijas no salgan del equipo donde se hacen. Comprueba qué aplicación está en primer plano en el momento en que copias.

1. En el equipo donde copiaste, abre **Configuración**.
2. En Privacidad del portapapeles, elige **Administrar**.
3. Si la aplicación está en la lista y no debería estar, quítala. Luego copia otra palabra y, después, tu texto de nuevo. La lista es solo de este equipo; el otro tiene la suya.

En un Mac hay una segunda razón. Muchos gestores de contraseñas marcan sus copias como ocultas, y RoamKey nunca las envía, aunque la aplicación no esté en la lista. Es intencionado y no hay nada que reparar. La marca es una [convención entre aplicaciones para Mac](https://nspasteboard.org/).

## El texto es largo

El texto de más de unos pocos kilobytes sigue otro camino: el otro equipo lo recoge por la conexión TCP cifrada que también usan los archivos. El texto corto no necesita nada de eso, y por eso una línea corta puede llegar mientras que un documento largo no. Comprueba tres cosas.

- **La versión.** Los dos equipos necesitan RoamKey 0.19.2 o posterior. Antes de esa versión, el texto largo se perdía sin ningún mensaje.
- **El puerto TCP.** TCP usa el mismo número que el puerto UDP del teclado y el ratón, 4252 salvo que lo hayas cambiado. Si en un firewall solo está abierto UDP, el puntero y el texto corto funcionan y el texto largo no. El puerto tiene que estar abierto en el equipo controlado, para las dos direcciones. En Windows, la regla que añade RoamKey abarca también TCP. En Linux, `sudo roamkey firewall` abre solo UDP, así que permite tú mismo el puerto TCP. Consulta [Firewall y puertos](/docs/command-line/#firewall-and-ports).
- **El tamaño.** Una copia puede contener hasta 100 MiB de texto. Lo que supere ese límite no se envía. Guárdalo como archivo; entre equipos Mac y equipos con Windows puedes [copiar el archivo](/docs/copying-files/) en su lugar.

Las notificaciones ayudan a distinguir estos casos. Ninguna menciona el puerto TCP, y si el equipo donde copiaste es el que tiene la versión antigua, no aparece nada.

| Notificación | Dónde aparece | Qué hacer |
| --- | --- | --- |
| «Este texto es demasiado largo para copiarlo a tus otros equipos» | Donde copiaste | Guarda el texto como archivo |
| «necesita una versión más reciente de RoamKey para recibir texto largo» | Donde copiaste | Actualiza RoamKey en el equipo que indica |
| «no llegó. Cópialo de nuevo.» | Donde quieres pegar | Copia de nuevo; si vuelve a aparecer, comprueba el puerto TCP |
| «Recibiendo texto largo de» | Donde quieres pegar | Espera. Después aparece «El texto largo ya llegó. Ya puedes pegarlo.» o el mensaje de que no llegó |

Entre dos equipos controlados, todos los mensajes menos el primero pueden aparecer en el equipo principal en su lugar. En Windows y Linux, estas notificaciones aparecen solo mientras el proceso de la ventana de RoamKey está en ejecución, no cuando solo lo está el servicio en segundo plano.

El texto largo es una función nueva y hasta ahora solo se ha probado en macOS, todavía no en un equipo real con Windows o Linux. Linux tiene algunos límites propios: allí tampoco se envía dos veces seguidas el mismo texto largo, y con X11 es posible que algunos programas no puedan pegar un texto muy largo. Consulta [Texto largo](/docs/clipboard-sync/#long-text).

## No era texto sin formato

RoamKey sincroniza texto sin formato, y archivos entre equipos Mac y equipos con Windows. Las imágenes, las capturas de pantalla y el formato no se sincronizan. Para enviar una imagen entre equipos Mac y equipos con Windows, guárdala primero y luego copia el archivo guardado en Finder o en el Explorador de archivos.

## Si sigue sin llegar

Anota qué sistemas usas, la versión en cada uno, la dirección que falla y si una línea corta llega. RoamKey guarda un registro en cada equipo; [Línea de comandos](/docs/command-line/) indica dónde. Con estos datos, [abre una incidencia en GitHub](https://github.com/xanto-ai/roamkey/issues). No incluyas el texto que copiaste si es privado.

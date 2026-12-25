---
title: Qué es un KVM por software y en qué se diferencia de un conmutador KVM
description: Un KVM por software comparte un teclado y un ratón entre equipos por la red local. En qué se diferencia de un conmutador KVM de hardware y qué no puede hacer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t001
product: 0.19.2
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Un KVM por software es un programa que permite usar un teclado y un ratón en varios equipos por la red local. Cada equipo conserva su propia pantalla y el puntero pasa de uno a otro por el borde de la pantalla. Un conmutador KVM de hardware es una caja con cables que conmuta a la vez el teclado, el ratón y el monitor.

## Qué significan las letras

KVM son las siglas en inglés de teclado, vídeo y ratón (keyboard, video, mouse). Un conmutador KVM de hardware suele ser una caja sobre la mesa. En ella se conectan un teclado, un ratón y un monitor, y de la caja salen cables a cada equipo. Un botón de la caja, o una combinación de teclas, elige el equipo al que están conectados los tres en ese momento. Los equipos no saben nada unos de otros y normalmente no hace falta instalar ningún programa en ellos.

![Con un conmutador KVM, al pulsar un botón el otro equipo pasa a la pantalla compartida; con un KVM de software, ambos equipos conservan su propia pantalla y el puntero cruza el borde que hay entre ellos](/media/switch-box.webp)

Un KVM por software toma prestado el nombre, pero solo se ocupa de dos de las tres letras. Comparte el teclado y el ratón. No transporta la señal de vídeo.

## Cómo funciona un KVM por software

RoamKey es un KVM por software, así que sirve aquí de ejemplo.

1. RoamKey está instalado y abierto en todos los equipos.
2. Un equipo es el principal: aquel al que están conectados el teclado y el ratón.
3. El equipo principal lee lo que escribes y cómo mueves el ratón. Mientras el puntero está en otro equipo, el equipo principal envía esa entrada a ese equipo por la red local, y RoamKey allí la reproduce.
4. Indicas al equipo principal dónde están los equipos en tu mesa organizando fichas en su ventana. Donde dos fichas comparten un borde, el puntero cruza de una pantalla a la otra.

![Un puntero sale del Mac del centro, entra en el equipo con Windows de la derecha, donde se escribe texto, y sigue después hasta el MacBook de la izquierda, todo con un solo teclado y ratón](/media/hero.en.webp)

No se conmuta nada. Todas las pantallas siguen encendidas y el teclado sigue al puntero. Los pasos están en [Primeros pasos](/docs/getting-started/).

## Las diferencias, lado a lado

| | Conmutador KVM de hardware | KVM por software como RoamKey |
| --- | --- | --- |
| Qué necesitas | Una caja y un juego de cables para cada equipo | El programa en cada equipo y una red local |
| Pantallas | Normalmente un monitor muestra un equipo cada vez | Cada equipo tiene su propia pantalla y todas se ven a la vez |
| Cambiar de equipo | Presionar un botón o una combinación de teclas | Llevar el puntero más allá del borde de la pantalla |
| Texto y archivos | Normalmente no pasan entre los equipos | Se comparte el texto del portapapeles; los archivos se pueden copiar entre macOS y Windows |
| Antes de que arranque el sistema | Normalmente funciona, porque el equipo ve un teclado corriente | No funciona, porque el programa todavía no se está ejecutando |
| Red | Normalmente no hace falta | Todos los equipos deben estar en la misma red local |

## Qué no puede hacer un KVM por software

- **No conmuta el vídeo.** Cada equipo necesita su propia pantalla. Si quieres un monitor para dos equipos, de esa parte tiene que encargarse un conmutador de hardware o el botón de entrada del monitor.
- **Todos los equipos deben estar en marcha.** RoamKey se inicia cuando inicias sesión en el equipo. Mientras un equipo arranca, en la configuración de su firmware, o antes de que nadie haya iniciado sesión tras un reinicio, RoamKey no se está ejecutando allí. Para esos momentos necesitas un teclado conectado a ese equipo.
- **Necesita la red.** Los equipos deben estar en la misma red local. RoamKey no funciona por internet y no hay ningún servidor de por medio. Lo ágil que se sienta el puntero depende de tu red.
- **Depende del equipo principal.** Si el equipo principal se cierra o entra en suspensión, los demás equipos muestran **El equipo principal está sin conexión** y se recuperan solos cuando vuelve. El teclado y el ratón de cada equipo siguen funcionando en ese equipo.
- **Admite algunos sistemas, no todos.** RoamKey funciona en macOS, Windows y Linux, con limitaciones en Linux. La tabla está en [Compatibilidad con sistemas operativos](/docs/os-support/). Un conmutador de hardware normalmente no depende del sistema que ejecute cada equipo.

## Qué añade un KVM por software

Como los equipos se comunican entre sí, un KVM por software puede hacer cosas que una caja con cables normalmente no puede.

- El texto que copias en un equipo se puede pegar en otro. En RoamKey es texto sin formato, de hasta 100 MiB por copia. Consulta [Sincronización del portapapeles](/docs/clipboard-sync/).
- Los archivos y las carpetas se pueden copiar en un equipo y pegar en otro. En RoamKey funciona en macOS y Windows; Linux todavía no lo admite. Consulta [Copiar archivos](/docs/copying-files/).
- La disposición sigue a tu mesa: cualquier número de equipos, en cualquier lado. Consulta [Organizar los equipos](/docs/arranging-computers/).
- RoamKey es gratuito y de código abierto, y la conexión entre los equipos está cifrada.

## Cuál te conviene

Elige un conmutador KVM de hardware cuando los equipos comparten un monitor, cuando necesitas el teclado antes de que arranque el sistema o cuando puede que los equipos no estén en la misma red o no puedan tener programas adicionales instalados.

Elige un KVM por software cuando cada equipo tiene su propia pantalla, por ejemplo un equipo de sobremesa junto a un portátil, y quieres un solo teclado y ratón, un portapapeles compartido y ningún cable adicional.

## Siguientes pasos

- [Descarga RoamKey](/download/) y sigue [Primeros pasos](/docs/getting-started/).
- Para un Mac y un equipo con Windows, consulta [la guía paso a paso](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Hay varios KVM por software. [El resumen](/compare/software-kvm-overview/) los pone uno junto a otro, con una fuente para cada dato.

---
title: Cómo compartir un teclado y un ratón entre un Mac y un PC con Windows
description: Paso a paso, de la descarga al primer cruce. Instala RoamKey en el Mac y en el PC con Windows, elige el equipo principal, arrastra el otro a la disposición y cruza.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t003
product: 0.19.5
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Instala RoamKey en los dos equipos y ábrelo en ambos. En el que tiene el teclado y el ratón, haz clic en **Usar como equipo principal**. Cuando aparezca el otro equipo, arrástralo a la disposición. Después lleva el puntero más allá del borde de la pantalla: continúa en el otro equipo y el teclado lo sigue. RoamKey es gratuito.

![El puntero pasa de un Mac a un equipo con Windows, allí se escribe texto con el mismo teclado y el puntero vuelve](/media/mac-windows.webp)

## Qué necesitas

- Un Mac con Apple silicon y macOS 15 o posterior. En un Mac con Intel, RoamKey debe compilarse desde el código fuente; consulta [Compilar desde el código fuente](/docs/building-from-source/).
- Un PC con Windows 10 o posterior de 64 bits.
- Los dos equipos en la misma red local, por cable o por Wi-Fi. Usa una red de confianza.
- Una pantalla para cada equipo. RoamKey comparte el teclado y el ratón, no la imagen.
- La misma versión de RoamKey en ambos.

## Paso 1: Instala RoamKey en el Mac

1. Descarga el archivo `.dmg` desde la [página de descarga](/download/).
2. Ábrelo y arrastra RoamKey a Aplicaciones.
3. Inicia RoamKey. La aplicación está firmada con un ID de desarrollador y notarizada por Apple.
4. Una ventana **Configurar RoamKey** muestra dos permisos, Accesibilidad y Monitorización de los dispositivos de entrada, cada uno con un botón **Abrir Ajustes**. Permítelos en Ajustes del Sistema. RoamKey se reinicia solo cuando están permitidos. Basta con Accesibilidad para que RoamKey funcione.

![La ventana de configuración en un Mac con los dos permisos que pide RoamKey, “Accesibilidad” y “Monitorización de los dispositivos de entrada”, ambos todavía sin permitir](/media/window-permissions.en.webp)

RoamKey se ejecuta en la barra de menús y no tiene icono en el Dock. Usa el elemento de la barra de menús para abrir su ventana.

## Paso 2: Instala RoamKey en el PC con Windows

1. Descarga el archivo `-setup.exe` desde la [página de descarga](/download/) y ejecútalo. Se instala para el usuario actual y no necesita derechos de administrador.
2. Inicia RoamKey desde la última página del instalador o desde el menú Inicio.
3. En el primer inicio, RoamKey pide una sola vez confirmación de administrador para poder añadir una regla al Firewall de Windows. Confírmala. Sin la regla, puede que los dos equipos no se alcancen.

Cerrar la ventana no significa salir de RoamKey. Sigue en el área de notificaciones. Windows 11 coloca los iconos nuevos en el área de desbordamiento, tras la flecha pequeña; puedes arrastrar el icono de RoamKey a la barra de tareas.

## Paso 3: Elige el equipo principal

Los dos equipos muestran ahora la misma ventana pequeña: el nombre del equipo, su dirección en la red local y un botón **Usar como equipo principal**.

El equipo principal es el que tiene el teclado y el ratón. Puede serlo el Mac o el PC con Windows. Haz clic en **Usar como equipo principal** en ese. Su ventana crece y empieza a buscar equipos cercanos.

## Paso 4: Arrastra el otro equipo a la disposición

El otro equipo aparece en la ventana del equipo principal como una tarjeta en **Equipos pendientes de añadir**. No tienes que escribir ninguna dirección. Arrastra la tarjeta a la disposición que está encima y suéltala en el lado del equipo principal en el que está ese equipo en tu mesa. El equipo principal se conecta a él y coloca su ficha ahí. A partir de entonces se conecta solo y no se te vuelve a preguntar.

![Clic en “Usar como equipo principal” y arrastre de las tarjetas de dos equipos a la disposición, donde se convierten en fichas conectadas](/media/setup.en.webp)

Añade solo equipos que reconozcas. Un equipo que añades recibe tu entrada de teclado y ratón y comparte el portapapeles y los archivos con el equipo principal.

## Paso 5: Comprueba el lado

Si la ficha no está en el lado donde está el otro equipo, arrástrala al lado correcto de la ficha del equipo principal y suéltala. Un contorno discontinuo muestra dónde quedará. El cambio surte efecto al instante y se guarda.

![Se arrastra la ficha de un equipo a otro lado de la disposición; un contorno discontinuo marca dónde quedará](/media/arrange.en.webp)

## Paso 6: Cruza

Lleva el puntero más allá del borde de la pantalla donde se tocan las dos fichas. Continúa en el otro equipo y lo que escribas ahora va allí. Para volver, empuja de nuevo sobre el mismo borde.

Si alguna vez el puntero se queda en el otro equipo, presiona el atajo de liberación. De forma predeterminada es Ctrl + Mayús + Alt + Super y devuelve el teclado y el ratón al equipo principal.

## Mac y Windows: qué conviene saber

- **Comando y Control.** Si el Mac es el equipo principal, puedes activar **Usar Comando como Control** para el PC con Windows. Comando+C, V, A y Z llegan entonces a Windows como Ctrl+C, V, A y Z. La tecla Control sigue funcionando como Control. En la ficha del PC con Windows, abre el menú y elige **Detalles…** para encontrar el interruptor. Está desactivado de forma predeterminada.
- **Un puntero invisible en Windows.** Si al PC con Windows no está conectado ningún ratón real, el puntero es invisible allí mientras otro equipo lo controla. Es un problema conocido.
- **Copiar y pegar.** El texto que copias en un equipo se puede pegar en el otro, hasta 100 MiB por copia. Copiar texto largo es nuevo y todavía no se ha probado en Windows. Consulta [Copiar y pegar entre equipos](/guides/copy-and-paste-between-computers/).
- **Archivos.** Copia archivos en Finder y pégalos en el Explorador de archivos con Ctrl+V, o al revés con Comando+V. El Mac los recibe en segundo plano, así que puedes seguir con otra cosa. Copiar archivos hacia y desde Windows es nuevo y necesita más pruebas. Consulta [Copiar archivos](/docs/copying-files/).

## Si el otro equipo no aparece

Haz clic en **Buscar** en el equipo principal. Si no se encuentra nada, sigue [Los equipos no se encuentran o no se conectan](/guides/computers-cannot-connect/).

## Más de dos equipos

Los mismos pasos sirven para un tercer y un cuarto equipo. Consulta [Tres o más equipos](/guides/three-or-more-computers/).

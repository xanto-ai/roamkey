---
title: "Los equipos no se encuentran o no se conectan: qué comprobar"
description: "Qué comprobar, por orden, cuando RoamKey no encuentra un equipo o no se conecta a él: el aviso de Permitir, la red, el firewall y añadir por dirección IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta guía junto al logotipo de RoamKey
topic: t002
product: 0.19.0
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Comprueba estas cosas por orden: RoamKey está abierto en todos los equipos y exactamente uno de ellos es el equipo principal; has hecho clic en **Permitir** en el equipo principal; todos los equipos están en la misma red local; el firewall deja pasar a RoamKey por el puerto 4252. Si la red impide que los dispositivos se vean entre sí, añade el equipo por su dirección IP.

![Cuatro cosas que revisar por turno: RoamKey está abierto, el equipo está permitido, ambos están en la misma red y el cortafuegos deja pasar a RoamKey](/media/check-connection.webp)

## Lee lo que dice la ventana

El texto de la ventana de RoamKey suele indicar qué paso falta.

| Lo que ves | Qué significa |
| --- | --- |
| «Esperando al equipo principal…» | Ningún equipo principal se ha conectado todavía a este equipo. A menudo ningún equipo es el principal, o este equipo no lo ve. Pasos 1 y 3. |
| «No se encontraron otros equipos», en el equipo principal | La detección no encontró nada. Pasos 1 y 3. |
| «Esperando tu permiso», en el equipo principal | Se encontró el equipo. Paso 2. |
| «Esperando a que el equipo principal se conecte» | A menudo hay un aviso esperando en el equipo principal. Paso 2. |
| Una ficha gris que dice «Sin conexión» | El equipo es conocido, pero ahora no se puede llegar a él. Pasos 3 y 4. |
| «El equipo principal está sin conexión» | El equipo principal se cerró, entró en suspensión o salió de la red. Consulta la última sección. |

## Paso 1: RoamKey está abierto y un equipo es el principal

1. Abre RoamKey en todos los equipos. Cerrar su ventana no lo cierra: en macOS sigue en la barra de menús y en Windows, en el área de notificaciones.
2. En el equipo que tiene el teclado y el ratón conectados, haz clic en **Usar como equipo principal**.
3. Comprueba que ningún otro equipo sea el principal, porque un equipo principal nunca se une a otro. En un equipo que se haya convertido en principal por error, haz clic en **Dejar de ser el equipo principal**.
4. En el equipo principal, haz clic en **Buscar**. La búsqueda termina como máximo a los 15 segundos y después indica qué encontró.
5. Usa la misma versión de RoamKey en todos los equipos.

![La ventana de RoamKey antes de conectar nada: el nombre y la dirección del equipo y el botón “Usar como equipo principal”](/media/window-home.en.webp)

## Paso 2: Haz clic en Permitir en el equipo principal

El equipo principal no se conecta por sí solo a un equipo nuevo. El equipo aparece en **Equipos nuevos encontrados**, con un botón **Permitir** y otro **Ignorar**. Mientras no hagas clic en **Permitir**, no está conectado.

![La ventana del equipo principal con un equipo conectado y dos nuevos en la lista de abajo, cada uno con un botón “Ignorar” y un botón “Permitir”](/media/window-allow.en.webp)

- El aviso no genera ninguna notificación. Si la ventana del equipo principal está cerrada, ábrela y mira.
- Si hiciste clic en **Ignorar**, o elegiste **Eliminar** en una ficha, el equipo no vuelve por sí solo. Haz clic en **Buscar**; el aviso reaparece y puedes permitirlo.

El otro lado también puede preguntar. Un equipo que ya pertenece a otro equipo principal, o que tiene activado **Preguntar antes de unirse a un equipo principal**, muestra una pregunta con **Unirse** y **No unirse**. Respóndela en ese equipo. Un equipo en el que pulsaste **Desconectar** espera hasta que hagas clic en «Volver a conectar con» y el nombre del equipo principal en su pantalla de inicio. Las reglas están en [Quién puede controlar un equipo](/docs/who-may-control/).

## Paso 3: Todos los equipos están en la misma red

La detección automática funciona dentro de una misma red local.

- Comprueba que todos los equipos estén en la misma red.
- Algunas redes impiden que los dispositivos se vean entre sí, por ejemplo algunas redes Wi-Fi de invitados. La detección no puede funcionar ahí. Pasa al paso 5.
- La detección usa mDNS, que es una forma de multicast. En **Configuración**, en Detección en la red, **Detección mDNS** debe estar activada en todos los equipos. Si algo de la red bloquea el multicast, pasa al paso 5.

![La ventana del equipo principal cuando la búsqueda no encontró ningún otro equipo, con cosas que revisar y un enlace para añadir uno por dirección IP](/media/window-not-found.en.webp)

## Paso 4: El firewall deja pasar a RoamKey

RoamKey usa el puerto UDP 4252 para el teclado y el ratón, salvo que hayas elegido otro puerto en Configuración. La copia de archivos usa el mismo número de puerto por TCP.

- **Windows.** Cuando RoamKey se inicia y el Firewall de Windows todavía no tiene una regla para él, RoamKey pide una sola vez confirmación de administrador y añade la regla. Si la rechazaste, no vuelve a preguntar. Abre un símbolo del sistema como administrador y ejecuta `roamkey firewall`.
- **Linux.** Ejecuta `roamkey firewall`. Añade una regla para el firewall que detecte.
- **Cualquier otro firewall.** Comprueba que el puerto UDP 4252, o el puerto que hayas elegido, esté abierto, y el mismo número de puerto por TCP para copiar archivos.

## Paso 5: Añade el equipo por su dirección IP

Cuando la detección no encuentra un equipo, puedes indicarlo tú. Cada equipo muestra su nombre y su dirección en la red local en la primera ventana de RoamKey.

1. En el equipo principal, abre **Configuración**. En Conexiones salientes, haz clic en **Añadir**. Introduce el nombre de host o la dirección IP del otro equipo, por ejemplo `192.168.1.20` o `office-pc.local`, y el puerto y el lado cuando se pidan.
2. En el otro equipo, abre **Configuración**. En Conexiones entrantes, haz clic en **Autorizar**. Introduce la huella digital del certificado del equipo principal, que este muestra en Configuración, en General.

Un equipo añadido así aparece en la ventana del equipo principal como los demás. Hay dos diferencias: el equipo principal no te pide que lo **Permitas** y no comprueba qué equipo responde en esa dirección. Úsalo solo en una red de confianza. Hay más detalles en [Añadir un equipo](/docs/adding-a-computer/).

## Tras la suspensión, un reinicio o un cambio de red

- Un equipo que has permitido se vuelve a conectar solo después de reiniciarse o de reactivarse. RoamKey se inicia en segundo plano al iniciar sesión, salvo que hayas desactivado **Abrir al iniciar sesión**.
- Cuando el equipo principal entra en suspensión o se cierra, los demás equipos muestran «El equipo principal está sin conexión» y se recuperan solos cuando vuelve.
- Una excepción en la versión actual: después de que un equipo cambie a otra red, o vuelva de otra, puede que no se reconecte solo. Cierra RoamKey en ese equipo y ábrelo de nuevo.

## Si sigue sin funcionar

RoamKey escribe un registro en cada equipo; [Línea de comandos](/docs/command-line/) indica dónde. [Abre una incidencia en GitHub](https://github.com/xanto-ai/roamkey/issues) e indica qué sistemas usas y qué muestra cada ventana.

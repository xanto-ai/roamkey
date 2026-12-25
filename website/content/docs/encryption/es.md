---
title: Cómo cifra RoamKey la conexión
description: Qué cifra RoamKey, qué comprueba el equipo principal antes de conectarse, por qué añades tú mismo cada equipo nuevo y qué riesgos quedan en una red no fiable.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre el cifrado, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey cifra la entrada del teclado y del ratón con DTLS y los archivos con TLS, y cada equipo tiene su propio certificado. Todas las conexiones están cifradas. Un equipo recién encontrado no recibe nada hasta que lo añades en el equipo principal. Los anuncios de la red local no están autenticados, así que usa RoamKey solo en una red de confianza.

## Qué se cifra

RoamKey usa la implementación de DTLS de [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Actualmente no hay medidas de mitigación contra los ataques de canal lateral por temporización.

Un equipo que se unió a un equipo principal automáticamente está protegido exactamente igual que uno que autorizaste a mano: el mismo cifrado DTLS para el teclado, el ratón y el texto corto del portapapeles, y el mismo TLS para los archivos y el texto más largo. Unirse solo decide qué huella digital se escribe en la lista de autorizados. Los ajustes de cifrado son los mismos.

![Las pulsaciones de teclas y el contenido del portapapeles viajan entre el equipo principal y los demás equipos por conexiones cifradas dentro de la red local; ninguna línea llega a la nube de fuera](/media/local-only.webp)

Cuando el equipo principal se conecta a un equipo que se unió a él, comprueba que la huella digital del certificado de ese equipo sea la que anunció. Si no coincide, cierra la conexión, la ficha muestra Sin conexión y se anota una advertencia en el registro. Las conexiones sin huella digital registrada, que son las añadidas por dirección IP, no se comprueban.

## Por qué añades tú mismo cada equipo nuevo

El equipo principal no se conecta por sí solo a un equipo nuevo. Un equipo que anuncia “te pertenezco” solo se muestra como una tarjeta en **Equipos pendientes de añadir** hasta que lo arrastras a la disposición o eliges **Añadir** en su menú. Antes de eso, el equipo principal no se conecta a él, no le asigna un lado, no le envía entrada del teclado ni del ratón, texto del portapapeles ni avisos de archivos, y no deja que cambie el portapapeles del equipo principal. Esta es la protección principal contra un dispositivo que solo afirma pertenecer al equipo principal.

Añadir un equipo significa consentimiento para compartir. Un equipo que añades se conecta de inmediato y comparte texto del portapapeles y archivos según los interruptores habituales desde el primer momento; el equipo principal no espera a que el puntero entre en él. Esto queda registrado en la configuración del equipo principal (`entered = true`). El reenvío del teclado y del ratón, y el arrastre de archivos entre Mac, no se ven afectados.

**No añadir**, igual que **Eliminar**, se guarda en la configuración, así que la tarjeta tampoco vuelve después de reiniciar. **Buscar** o volver a ser el equipo principal la trae de nuevo. La ventana del equipo principal no da ninguna notificación cuando no está visible, por lo que una tarjeta pendiente puede pasar inadvertida. Los pasos están en [Añadir un equipo](/docs/adding-a-computer/).

![La ventana del equipo principal con un equipo conectado en el lienzo y, debajo, las tarjetas de dos equipos nuevos pendientes de añadir](/media/window-allow.en.webp)

## Cómo decide un equipo unirse

- Un equipo que ya pertenece a un equipo principal nunca deja que otro lo controle sin tu respuesta en ese equipo.
- Un equipo que no pertenece a ningún equipo principal se une por su cuenta solo cuando ha visto exactamente un equipo principal desde que se inició RoamKey. Recuerda todos los equipos principales que ve durante una ejecución (hasta 32; a partir de ahí cuenta como si hubiera visto varios). Una vez que ha visto dos o más, pregunta, aunque solo quede uno: una pregunta con **Unirse** y **No unirse** cuando hay un equipo principal en la red, o una lista para elegir cuando hay varios.
- Esta memoria se borra al reiniciar RoamKey. Presionar tú mismo **Unirse** o **Volver a conectar** nunca queda bloqueado por ella.

Todas las situaciones están en [Quién puede controlar un equipo](/docs/who-may-control/).

## Los anuncios no están autenticados

Los anuncios de la red local no están autenticados, así que RoamKey no confía ciegamente en ellos. Si varios anuncios afirman la misma huella digital de certificado y se contradicen, el equipo principal trata a ese equipo como en disputa. Mientras no vuelvan a coincidir, no crea una conexión para él, no lo desactiva, no cambia su dirección ni se hace cargo de una conexión anterior basándose en esos anuncios. Un equipo se muestra sin conexión solo cuando han desaparecido todos los anuncios que afirman su huella digital.

Esto protege únicamente contra interferencias torpes. Un dispositivo que copia exactamente el anuncio de otro equipo, o lo retira en nombre de ese equipo, aún puede hacer que aparezca sin conexión, desactivado o inalcanzable en el equipo principal. No puede tomar el control de nada así, porque el equipo principal sigue comprobando la huella digital del certificado al conectarse.

## Conexiones de versiones anteriores

Las conexiones que el equipo principal creó automáticamente en una versión que todavía no preguntaba por los equipos nuevos se tratan como ya permitidas y no preguntan. Conservan la regla anterior: un equipo así no recibe texto del portapapeles ni archivos hasta que hayas movido el puntero sobre él una vez, con la conexión establecida y el intercambio de versiones completado. El primer paso hacia él abre ambas direcciones, y el equipo principal le envía una vez el último texto del portapapeles que registró.

Los equipos que añadiste por dirección IP, y las conexiones antiguas de las que el equipo principal se hizo cargo cuando el equipo se anunció, no quedan retenidos. El equipo principal aplica esta regla; el equipo controlado no la comprueba.

## Cambiar el equipo principal

El traspaso del papel de equipo principal lo anuncia el equipo principal anterior por su conexión cifrada, y solo a los equipos que le pertenecen. Un equipo controlado solo sigue a un equipo principal nuevo que esté en la disposición que guardó, y no después de que presionaste **Desconectar**. Los equipos que estaban en la disposición que se traspasa cuentan como permitidos en el nuevo equipo principal. Los equipos que aparecen después también hay que añadirlos, igual que todos los equipos después de un **Desconectar** seguido de **Usar como equipo principal**. Consulta [Convertir otro equipo en el equipo principal](/docs/changing-the-host/).

## Fondo de pantalla y lista de autorizados

El fondo de pantalla de un equipo sale de él de dos formas. Los 40 colores promedio de su anuncio de red los puede leer cualquier dispositivo de la red local. La versión reducida y nítida (lado más largo de 640 píxeles) va solo por la conexión cifrada hacia el equipo principal al que está conectado este equipo, y se queda en memoria. Los detalles están en [Organiza tus equipos](/docs/arranging-computers/#wallpaper-on-the-tiles).

Quitar un equipo de la lista de autorizados, en **Configuración** (Conexiones entrantes) o editando el archivo de configuración, cierra de inmediato la conexión abierta de ese equipo con este y detiene sus transferencias de archivos en curso.

## Riesgos conocidos

Unirse es automático en el lado controlado, y la detección se basa en anuncios que cualquier dispositivo de la red local puede enviar. RoamKey limita lo que ese dispositivo puede hacer, pero no elimina el riesgo.

- **En un equipo principal.** Un equipo principal sigue creyendo un anuncio que dice “te pertenezco”, así que un dispositivo no fiable puede aparecer en la sección **Equipos pendientes de añadir**. Hasta que lo añades no recibe nada. El riesgo que queda es que añadas a un impostor. El nombre y la dirección de la tarjeta pueden falsificarse: un impostor puede usar el mismo nombre que uno de tus equipos. La huella digital del certificado no se puede falsificar, pero la tarjeta no la muestra. Una vez añadido, el dispositivo se trata como cualquier equipo controlado: recibe tu entrada del teclado y del ratón y comparte portapapeles y archivos de inmediato, y puede dejar tu puntero atrapado en él hasta que presiones la combinación de teclas de liberación o empujes hacia atrás. Añade solo equipos que reconozcas.
- **Conexiones que se saltan este paso.** Las conexiones añadidas por dirección IP en una versión anterior no esperan a que las añadas. Tampoco una conexión manual anterior de la que la detección se hace cargo la primera vez que el equipo se anuncia, ni una conexión que el equipo principal creó en una versión que todavía no preguntaba por los equipos nuevos. Un equipo al que este se unió antes como su equipo principal es un caso aparte; consulta [Equipos por los que no se pregunta](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **En un equipo que no pertenece a ningún equipo principal.** Un equipo que nunca se ha unido a un equipo principal se une al único que ve después de iniciarse. Si primero aparece el equipo principal de un atacante, o se impide que aparezca el real, ese equipo se une al del atacante. Ver dos o más equipos principales hace que pregunte, pero eso solo protege si te fijas en la pregunta. Activa **Preguntar antes de unirse a un equipo principal** (**Configuración**, Conexiones entrantes) en ese equipo para cerrar esta brecha.
- **En una red no fiable**, como una red Wi-Fi de invitados o una red pública. Las comprobaciones anteriores reducen el daño; no hacen seguras esas redes. Un dispositivo aún puede interferir con la detección, por ejemplo haciendo que un equipo parezca estar sin conexión o inundando la sección **Equipos pendientes de añadir** de tarjetas. Eso es denegación de servicio, no control. Usa RoamKey solo en una red de confianza. Si no puedes, activa **Preguntar antes de unirse a un equipo principal**, cierra las tarjetas de los equipos que no reconozcas (**No añadir**) y elimina un equipo en **Configuración** (Conexiones salientes) si lo añadiste por error.

Eliminar no es permanente. Significa que el equipo deja de estar añadido. El equipo principal olvida que eliminaste un equipo cuando presionas **Buscar** o vuelves a hacer de este equipo el equipo principal; un reinicio no lo recupera. Si para entonces ese dispositivo sigue anunciando que te pertenece, vuelve a aparecer en **Equipos pendientes de añadir** y hay que añadirlo de nuevo.

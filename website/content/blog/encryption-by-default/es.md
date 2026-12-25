---
title: "Cifrado por defecto: qué protege RoamKey y qué no"
description: RoamKey cifra todas las conexiones entre tus equipos. Qué cubre eso, qué permite y qué no permite la unión automática, y qué riesgos quedan.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta entrada junto al logotipo de RoamKey
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Un programa que comparte un teclado lleva todo lo que escribes de un equipo a otro, contraseñas incluidas. RoamKey cifra todo este tráfico. El cifrado forma parte de la única edición gratuita; no es un extra y no cuesta nada. Esta entrada describe qué está protegido, cómo se unen los equipos entre sí y qué riesgos quedan.

## Qué se cifra

- **La entrada del teclado y del ratón** viaja por DTLS. RoamKey usa la implementación de DTLS de [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Los archivos** viajan por TLS. El texto del portapapeles usa la misma conexión que el teclado y el ratón o, cuando es largo, la misma que los archivos.
- **El fondo de pantalla de una ficha.** El equipo principal obtiene una copia reducida del fondo de pantalla de cada equipo por la conexión cifrada, y solo de un equipo al que está conectado.

Cada equipo tiene su propio certificado, y la huella digital del certificado es la forma en que los equipos se reconocen entre sí.

Un equipo que se unió a un equipo principal automáticamente está protegido exactamente igual que uno que configuraste a mano. Unirse solo decide qué huella digital se escribe en la lista de equipos autorizados. El cifrado es el mismo.

![Las pulsaciones de teclas y el contenido del portapapeles viajan entre el equipo principal y los demás equipos por conexiones cifradas dentro de la red local; ninguna línea llega a la nube de fuera](/media/local-only.webp)

## Qué es público en tu red

Antes de que dos equipos se conecten, tienen que encontrarse. Cada equipo se anuncia en la red local, y estos anuncios son públicos y no están autenticados. Cualquier dispositivo de la misma red puede verlos, y cualquier dispositivo puede enviar uno.

Un anuncio contiene el nombre y las direcciones del equipo, su sistema y su función, la huella digital de su certificado y 40 colores promedio de su fondo de pantalla, que el equipo principal usa para una ficha difuminada. Nada en 40 bloques de color puede leerse como texto o como un rostro, pero otros dispositivos de la red pueden verlos.

## Qué permite la unión automática

RoamKey se configura sin direcciones escritas a mano. Dos reglas limitan lo que esto permite.

**El equipo principal no se conecta por sí solo a un equipo nuevo.** Un equipo que anuncia que pertenece a tu equipo principal solo se muestra como una tarjeta en **Equipos pendientes de añadir**. Hasta que lo arrastras a la disposición, el equipo principal no se conecta a él, no le envía entrada de teclado ni de ratón, ni texto del portapapeles, ni avisos de archivos, y no le deja cambiar el portapapeles del equipo principal.

![La ventana del equipo principal con un equipo conectado en el lienzo y, debajo, las tarjetas de dos equipos nuevos pendientes de añadir](/media/window-allow.en.webp)

**Un equipo controlado se une por sí solo en un único caso.** Nunca se ha unido a un equipo principal y ha visto exactamente un equipo principal desde que arrancó RoamKey. En cualquier otro caso te pregunta, o no hace nada. Un equipo que ya pertenece a un equipo principal nunca deja que otro lo controle sin tu respuesta en ese equipo. El cambio de equipo principal se trata aparte: el equipo principal anterior lo anuncia por su conexión cifrada, solo a los equipos que le pertenecen, y un equipo controlado solo sigue a un equipo principal nuevo que esté en la disposición que guardó.

Cuando el equipo principal se conecta a un equipo que se le unió, comprueba que la huella digital del certificado sea la que ese equipo anunció. Si no lo es, el equipo principal cierra la conexión, la ficha muestra Sin conexión y se escribe una advertencia en el registro.

## Contra qué no protege

- **Añadir el equipo equivocado.** El nombre y la dirección de la tarjeta pueden falsificarse. La huella digital no puede falsificarse, pero la tarjeta no la muestra. Una vez que lo has añadido, ese equipo recibe tu entrada de teclado y ratón y comparte el portapapeles y los archivos de inmediato, y puede dejar tu puntero atrapado en él hasta que presiones el atajo de liberación o empujes de vuelta.
- **Un equipo principal falso que aparece primero.** Un equipo que nunca se ha unido a un equipo principal se une al único que ve. Si el equipo principal de un atacante aparece antes que el tuyo, o impide que aparezca el tuyo, el equipo se une al del atacante. Si ve dos o más equipos principales, pregunta en lugar de unirse, pero eso solo protege si te das cuenta de la pregunta.
- **Interferencias en una red no fiable.** Un dispositivo puede hacer que un equipo parezca estar sin conexión, o llenar la sección **Equipos pendientes de añadir** de tarjetas. Es una denegación de servicio, no un control. Las comprobaciones de RoamKey reducen el daño; no hacen segura una red así.
- **Equipos añadidos por dirección IP.** Una conexión así no tiene una huella digital registrada, así que el equipo principal no comprueba qué equipo responde, y se establece sin esperar a que lo añadas.
- **Ataques de temporización.** Actualmente no hay mitigaciones contra ataques de canal lateral por temporización.

## Qué puedes hacer

- Usa RoamKey solo en una red de confianza.
- Añade solo equipos que reconozcas. Si no estás seguro, cierra la tarjeta (**No añadir**).
- En un equipo que nunca deba unirse a un equipo principal por sí solo, activa **Preguntar antes de unirse a un equipo principal** en Configuración, en Conexiones entrantes. Entonces se te pregunta primero por cada equipo principal nuevo.
- Si añadiste un equipo por error, elimínalo en Configuración, en Conexiones salientes. Eliminarlo no es permanente: si ese dispositivo sigue anunciando que te pertenece, vuelve a aparecer en **Equipos pendientes de añadir** cuando pulsas **Buscar** o vuelves a hacer que este equipo sea el principal, y hay que añadirlo de nuevo. Un reinicio no lo recupera. En un equipo controlado, quitar un equipo principal de la lista de equipos autorizados cierra su conexión al instante.

Las reglas completas están en la documentación: [Cifrado](/docs/encryption/) y [Quién puede controlar un equipo](/docs/who-may-control/). Las respuestas breves a las preguntas habituales están en las [preguntas frecuentes](/faq/).

---
title: Configuración de RoamKey y cómo cambiar el idioma
description: Dónde está cada ajuste en la ventana Configuración, cómo cambiar la interfaz entre sus 18 idiomas y qué no cubren las traducciones.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: El título de esta página sobre la configuración y el idioma, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.5
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Abre **Configuración** con el botón Configuración de la barra de título de la ventana de RoamKey. Los ajustes se ordenan en nueve grupos, desde el estado hasta General y Acerca de. Para cambiar el idioma, elige uno en **Configuración › General › Idioma**: la interfaz cambia al instante, sin reiniciar, y la elección se recuerda.

## Los grupos de Configuración

![El grupo “General” de la ventana “Configuración”: idioma, nombre de host y puerto, huella digital del certificado y “Abrir al iniciar sesión”](/media/window-general.en.webp)

La larga página de ajustes de versiones anteriores es ahora la ventana **Configuración**. Todo sigue ahí, en estos grupos:

| Grupo | Contenido |
| --- | --- |
| Estado de lectura y ejecución de entrada | Si la captura y la emulación de entrada están activadas, con **Reactivar** |
| General | **Idioma**, nombre de host y puerto, huella digital del certificado, **Abrir al iniciar sesión** |
| Liberación automática al controlar otro equipo | Umbral de liberación |
| Conexiones salientes | **Añadir** (por dirección IP) y una fila por conexión con sus propias opciones: compartir portapapeles y archivos, Comando como Control, Exigir tecla modificadora para cruzar, dirección de conexión |
| Conexiones entrantes | **Autorizar**, la lista de equipos autorizados, **Preguntar antes de unirse a un equipo principal** |
| Detección en la red | Detección mDNS |
| Privacidad del portapapeles | Aplicaciones excluidas |
| Atajo de liberación | La combinación de teclas que libera el ratón |
| Acerca de | Versión, compilación, código fuente |

Elegir **Detalles…** en una ficha del lienzo abre **Configuración** con la fila de ese equipo desplegada.

Estas páginas explican las opciones: [Añadir un equipo](/docs/adding-a-computer/) para **Añadir** y **Autorizar**, [Quién puede controlar un equipo](/docs/who-may-control/) para **Preguntar antes de unirse a un equipo principal**, [Cómo funciona la sincronización del portapapeles](/docs/clipboard-sync/) para compartir y las aplicaciones excluidas, y [El archivo de configuración](/docs/configuration/) para las opciones de una conexión.

## Cambiar el idioma

![La ventana del equipo principal cambiando de idioma y luego al modo oscuro](/media/languages.webp)

La interfaz está disponible en 18 idiomas. Cada uno aparece en el selector de idioma con su propio nombre:

English, 简体中文 (chino simplificado), 繁體中文 (chino tradicional), Español (español), العربية (árabe), Bahasa Indonesia (indonesio), Português (Brasil) (portugués de Brasil), Français (francés), 日本語 (japonés), Русский (ruso), Deutsch (alemán), Italiano (italiano), Nederlands (neerlandés), Polski (polaco), Türkçe (turco), Tiếng Việt (vietnamita), 한국어 (coreano) y हिन्दी (hindi).

La primera entrada del selector, **Igual que el sistema**, es la predeterminada.

La elección se guarda como `ui_language` en `config.toml`, y las notificaciones que envía RoamKey usan el mismo idioma. La salida de la línea de comandos y el registro siguen en inglés.

El árabe se muestra de derecha a izquierda. El lienzo de la disposición no se refleja: un equipo que está a la derecha sigue dibujándose a la derecha, de modo que las direcciones reales siguen siendo correctas.

## Cómo elige Igual que el sistema

RoamKey recorre la lista de idiomas preferidos del sistema y usa el primero que tiene. Si no tiene ninguno, usa inglés. Las variantes regionales se asignan al idioma al que pertenecen, y cada idioma tiene una única traducción:

- El portugués de Portugal muestra portugués de Brasil. El español de cualquier región muestra la única traducción al español.
- El chino con escritura tradicional, o de Taiwán, Hong Kong o Macao, muestra chino tradicional. Cualquier otro chino muestra chino simplificado.
- Con los idiomas del sistema sueco y después alemán, la interfaz está en alemán.

## Limitaciones conocidas

- Algunos textos proceden de GTK y libadwaita y no siguen el idioma elegido en RoamKey: el menú contextual de los campos de texto (Cortar, Copiar, Pegar, Seleccionar todo, Insertar emoji), la sugerencia “Buscar” de la lista de aplicaciones, la sugerencia del botón de cierre de los avisos y los nombres de botones que leen los lectores de pantalla.
- Un idioma se ofrece solo si el equipo tiene fuentes que puedan mostrarlo. Esto se comprueba para chino, japonés, coreano, ruso, árabe e hindi. Si el idioma del sistema no las tiene, RoamKey usa inglés.
- El texto de los avisos de permisos de macOS sigue el idioma del sistema, no el elegido en RoamKey.
- La entrada de escritorio de Linux y la información de los centros de software conservan sus idiomas actuales (inglés, alemán y chino simplificado).
- Las traducciones se han producido con IA y no las han revisado hablantes nativos. Las comprobaciones automáticas cubren traducciones que faltan, términos coherentes y texto cortado, no si una frase suena natural. Las correcciones son bienvenidas.

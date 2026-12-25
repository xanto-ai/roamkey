---
title: "RoamKey en 18 idiomas: la interfaz y el sitio web"
description: Qué 18 idiomas habla RoamKey y su sitio web, cómo se elige el idioma, cómo se hicieron las traducciones y cómo informar de un error en alguna de ellas.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta entrada junto al logotipo de RoamKey
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

La interfaz de RoamKey está disponible en 18 idiomas, y este sitio web también. Esta entrada los enumera, explica cómo se elige el idioma en la aplicación y en el sitio, y dice con claridad cómo se hicieron las traducciones: con IA, sin la revisión de hablantes nativos. Si encuentras un error, cuéntanoslo; la última sección explica cómo.

## Los idiomas

English (inglés), 简体中文 (chino simplificado), 繁體中文 (chino tradicional), Español, العربية (árabe), Bahasa Indonesia (indonesio), Português (Brasil) (portugués de Brasil), Français (francés), 日本語 (japonés), Русский (ruso), Deutsch (alemán), Italiano (italiano), Nederlands (neerlandés), Polski (polaco), Türkçe (turco), Tiếng Việt (vietnamita), 한국어 (coreano) y हिन्दी (hindi).

![La ventana del equipo principal cambiando de idioma y después al modo oscuro](/media/languages.webp)

## Cómo elige la aplicación

De forma predeterminada, la aplicación sigue al sistema. El ajuste se llama **Igual que el sistema**. RoamKey recorre la lista de idiomas preferidos del sistema y usa el primero que admite. Si no admite ninguno, usa inglés.

Cada idioma tiene una sola traducción, así que las variantes regionales la comparten:

- El portugués de Portugal muestra el portugués de Brasil. El español de cualquier región muestra la única traducción al español.
- El chino en escritura tradicional, o de Taiwán, Hong Kong o Macao, muestra el chino tradicional. Cualquier otro chino muestra el chino simplificado.
- Si el sistema lista primero el sueco y después el alemán, la interfaz está en alemán.

Para elegir tú mismo, abre **Configuración**, ve a General y cambia **Idioma**. La interfaz cambia al instante, sin reiniciar, y la elección se recuerda. Las notificaciones de RoamKey usan el mismo idioma. La salida de la línea de comandos y el registro siguen en inglés.

![El grupo “General” de la ventana “Configuración”: idioma, nombre de host y puerto, huella digital del certificado y “Abrir al iniciar sesión”](/media/window-general.en.webp)

El árabe se muestra de derecha a izquierda. El lienzo de la disposición no se refleja: un equipo que está a la derecha de tu mesa se sigue dibujando a la derecha.

## Cómo elige el sitio web

Las páginas de este sitio existen en los 18 idiomas, cada una en su propia dirección. El sitio no te lleva a otro idioma por sí solo. Si abres una página en inglés y tu navegador prefiere alguno de los otros idiomas, un pequeño aviso indica que la página está disponible en tu idioma y enlaza a ella. Puedes cerrar el aviso, y tu navegador lo recuerda. El menú de idioma de la parte superior de cada página permite cambiar en cualquier momento.

Los artículos traducidos están pensados para usar las mismas palabras que la interfaz. Un botón que en la aplicación en inglés se llama **Discover** debe tener, en un artículo en alemán, el nombre que tiene en la aplicación en alemán.

## Cómo se hicieron las traducciones

Las traducciones de la interfaz y del sitio web las produjo una IA. No las han revisado hablantes nativos. En el caso de la aplicación, unas comprobaciones automáticas verifican que no falte ningún texto, que los términos se usen de forma coherente y que ningún texto quede cortado. No pueden saber si una frase suena natural.

Por eso una frase puede sonar rígida o usar una palabra que un hablante nativo no elegiría. Cuando una página traducida de este sitio difiere de la página en inglés, prevalece la página en inglés.

## Qué no se traduce

- Algunos textos de la aplicación proceden del conjunto de herramientas de la interfaz, no de RoamKey, y no siguen el idioma elegido en RoamKey: por ejemplo, el menú de los campos de texto con Cortar, Copiar y Pegar, y los nombres de botones que leen los lectores de pantalla.
- Los avisos de permisos de macOS siguen el idioma del sistema.
- Un idioma solo se ofrece si el equipo tiene tipos de letra que puedan mostrarlo. Esto se comprueba para chino, japonés, coreano, ruso, árabe y hindi.
- En Linux, la entrada del escritorio existe solo en inglés, alemán y chino simplificado.

## Informar de un error

Las correcciones son bienvenidas.

- En este sitio web, cada página traducida tiene un enlace al final: «¿Has encontrado un error en la traducción? Cuéntanoslo». Los artículos tienen un enlace similar debajo del texto.
- Para la aplicación, [abre una incidencia en GitHub](https://github.com/xanto-ai/roamkey/issues).

Ambos llevan al gestor de incidencias de GitHub. Indica a qué idioma te refieres, dónde aparece el texto y qué debería decir en su lugar.

El ajuste de idioma y el resto de la ventana de configuración se describen en [Configuración e idioma](/docs/settings-and-language/).

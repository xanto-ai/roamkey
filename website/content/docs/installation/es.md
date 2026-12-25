---
title: Instalar RoamKey en macOS, Windows y Linux, y actualizarlo
description: Instala RoamKey con el instalador de macOS o Windows o en Linux, configura los permisos y el firewall, haz que se inicie al iniciar sesión y actualiza desde versiones anteriores.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: El título de esta página sobre la instalación y la actualización, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Descarga el instalador para macOS o Windows desde la [página de descarga](/download/) y ejecútalo. En Linux todavía no hay paquete, así que compilas RoamKey desde el código fuente. RoamKey no se actualiza solo: para actualizar, sal de RoamKey e instala la nueva versión sobre la anterior, en cada equipo. Se conservan la configuración, las conexiones y las autorizaciones.

## macOS

1. Descarga el `.dmg`. Necesita Apple silicon y macOS 15 o posterior. En un Mac con Intel, [compila desde el código fuente](/docs/building-from-source/).
2. Abre el `.dmg` y arrastra `RoamKey.app` a `Applications`.
3. Inicia la aplicación. Las versiones publicadas están firmadas con un Developer ID y notarizadas por Apple, así que macOS abre la aplicación sin el aviso que muestra para las aplicaciones de desarrolladores no identificados.
4. Concede los permisos del sistema que necesita RoamKey. Cuando Accesibilidad todavía no está permitida, se abre una ventana **Configurar RoamKey**. Enumera Accesibilidad y Monitorización de los dispositivos de entrada con su estado actual y un botón **Abrir Ajustes** para cada uno, que lleva al panel correspondiente de Ajustes del Sistema. La ventana se actualiza sola y, cuando todo está permitido, RoamKey se reinicia por sí mismo.

![La ventana de configuración en un Mac con los dos permisos que pide RoamKey, “Accesibilidad” y “Monitorización de los dispositivos de entrada”, ambos todavía sin permitir](/media/window-permissions.en.webp)

Sobre los permisos:

- Si Accesibilidad está activada pero la Monitorización de los dispositivos de entrada sigue indicando “No permitido” pasados unos diez segundos, la ventana ofrece un botón **Reiniciar RoamKey**. Solo con Accesibilidad basta para que RoamKey funcione.
- Cerrar la ventana antes de tiempo no es un problema. El siguiente inicio vuelve a comprobarlo y muestra de nuevo la ventana mientras siga faltando Accesibilidad.
- La primera vez que pegas en Finder archivos copiados en otro equipo, macOS pregunta además si RoamKey puede controlar Finder; consulta [Copiar y arrastrar archivos](/docs/copying-files/#copy-and-paste).
- Una compilación de desarrollo, que no se ejecuta desde un paquete `.app`, te pide que salgas de ella y la vuelvas a abrir en lugar de reiniciarse sola.

La aplicación instalada se ejecuta como aplicación de la barra de menús y no mantiene visible un icono en el Dock. Usa el elemento de la barra de menús para abrir la ventana de RoamKey o para salir de RoamKey.

### Salvapantallas y Mac bloqueado

Mientras este Mac controla a otro equipo, RoamKey evita que macOS inicie el salvapantallas por inactividad o apague la pantalla. Esto termina en cuanto el cursor vuelve a este Mac.

Si el Mac se bloquea de todos modos después de que un equipo controlado se suspenda o se desconecte, RoamKey libera la captura y muestra en ese equipo el estado de recuperación confirmado. Usa el teclado conectado físicamente al Mac: Mayús es una tecla de reactivación inofensiva. Después espera al estado, y escribe la contraseña del Mac solo mientras el equipo siga indicando **bloqueado**. El cuadro de diálogo no tiene campo de contraseña, y RoamKey nunca lee ni transporta la contraseña. Si el estado pasa a **no disponible**, cambia el monitor al Mac, o usa Touch ID, Apple Watch o tu conmutador de entrada por hardware.

## Windows

1. Descarga el `-setup.exe` y ejecútalo. Necesita Windows 10 de 64 bits o posterior, se instala para el usuario actual en `%LOCALAPPDATA%\Programs\RoamKey` y no requiere derechos de administrador.
2. Inicia RoamKey desde la última página del instalador o desde el menú Inicio.

Ejecutar un instalador más reciente sustituye la versión instalada y cierra RoamKey antes. Al desinstalar se conserva tu configuración.

**Área de notificación.** Cerrar la ventana de RoamKey no equivale a salir de RoamKey. Se oculta en el área de notificación (la “bandeja del sistema”) y sigue compartiendo la entrada.

- Haz clic con el botón izquierdo en el icono de la bandeja para mostrar u ocultar la ventana de RoamKey.
- Haz clic con el botón derecho para ver **Abrir RoamKey** y **Salir de RoamKey**. Salir desde ese menú es lo único que detiene el uso compartido de la entrada.
- Windows 11 pone los iconos nuevos de la bandeja en el menú desplegable de desbordamiento (el símbolo `^`) de forma predeterminada. Arrastra el icono de RoamKey fuera del menú hasta la barra de tareas para mantenerlo visible, o búscalo en Configuración → Personalización → Barra de tareas → Otros iconos de la bandeja del sistema.

**Firewall de Windows.** Cuando RoamKey se inicia y el firewall todavía no tiene una regla para este programa, pide una vez confirmación de administrador y añade una regla de entrada que permite `roamkey.exe` para TCP y UDP. Si la rechazas, RoamKey no vuelve a preguntar. Ejecuta `roamkey firewall` desde un símbolo del sistema con privilegios elevados para añadir la regla más tarde; `roamkey firewall --remove` la elimina y `--dry-run` muestra los comandos.

**Inicio con Windows.** RoamKey se registra para iniciarse cuando inicias sesión; no hay nada que configurar a mano. Consulta [Abrir al iniciar sesión](#launch-at-login).

## Linux

RoamKey todavía no está empaquetado en los repositorios de las distribuciones (Arch, Fedora, nixpkgs). Compílalo desde el código fuente o usa el flake de Nix, descrito en el [README del flake](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md). Los pasos están en [Compilar RoamKey desde el código fuente](/docs/building-from-source/).

Después de compilar, los comandos opcionales de abajo instalan el programa, el icono de la aplicación, la entrada de escritorio y una regla para firewalld. La regla cubre solo UDP; para el texto largo, permite también tú mismo el mismo número de puerto por TCP.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Abrir al iniciar sesión

RoamKey se inicia en segundo plano cuando inicias sesión, así que un equipo que solo se controla está listo tras reiniciar sin que nadie abra la aplicación. Se inicia con `--hidden`: sin ventana principal, solo el icono de la barra de menús o de la bandeja. En macOS, la ventana **Configurar RoamKey** sigue apareciendo si falta un permiso del sistema.

Está activado de forma predeterminada. Desactívalo con **Abrir al iniciar sesión** en la sección General de la ventana de configuración, o con `launch_at_login = false` en `config.toml`. En cada inicio, el servicio en segundo plano compara el elemento de inicio de sesión con el ajuste y con la ruta actual del programa, y corrige el elemento si la aplicación se movió.

![El grupo “General” de la ventana “Configuración”: idioma, nombre de host y puerto, huella digital del certificado y “Abrir al iniciar sesión”](/media/window-general.en.webp)

| Sistema | Dónde está el elemento de inicio de sesión |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, que abre el paquete `.app` con `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Valor `RoamKey` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, que ejecuta `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (de forma predeterminada `~/.config/autostart/`), que ejecuta `roamkey --hidden` |

Límites:

- La compilación Flatpak no se registra para iniciarse al iniciar sesión, porque el entorno aislado oculta al escritorio su directorio de configuración y la ruta del programa. Usa los ajustes de inicio automático de tu entorno de escritorio si lo quieres.
- Si pones `launch_at_login` en `false` en `config.toml` a mano, el elemento de inicio de sesión se elimina solo la próxima vez que se inicie RoamKey. El interruptor de la ventana de configuración surte efecto de inmediato.
- En Windows, cuando la ruta del programa contiene caracteres no ASCII (por ejemplo, un nombre de usuario en chino), RoamKey no puede leer de forma fiable la salida de `reg` y `netsh`. Entonces reescribe el elemento de inicio de sesión en cada inicio, y el aviso único del firewall puede aparecer de nuevo aunque la regla exista. Todo sigue funcionando.
- Una compilación ejecutada desde una copia del código fuente (una ruta del programa bajo un directorio `target`, o, en macOS, en cualquier lugar fuera de un paquete `.app`) nunca se registra.

`--hidden` funciona en cualquier inicio (`roamkey --hidden`), y la variable de entorno `ROAMKEY_HIDDEN` tiene el mismo efecto. En Windows, si no se puede crear el icono de la bandeja, se muestra la ventana principal de todos modos, para que la aplicación siga siendo accesible. El servicio en segundo plano ignora la opción.

## Actualizar a una versión nueva

RoamKey no se actualiza solo. Sal de RoamKey, instala la nueva versión sobre la anterior y haz lo mismo en tus otros equipos. Usa la misma versión en todos los equipos.

### Desde una versión con conexiones configuradas a mano

Las conexiones y autorizaciones que ya tienes siguen funcionando y no hay que configurar nada de nuevo. RoamKey elige la pantalla según lo que contiene la configuración:

- Un equipo con conexiones salientes se abre como **equipo principal**, aunque también tenga equipos entrantes autorizados.
- Un equipo con solo autorizaciones entrantes se abre como **controlado**.
- Un equipo sin ninguna de las dos se abre en la pantalla de inicio.

Un equipo autorizado cuenta como un equipo principal al que este equipo ya pertenece: se reconecta sin preguntar, y cualquier otro equipo principal tiene que preguntarte antes. Cuando uno de ellos aparece, se conecta y se anuncia como equipo principal, RoamKey lo registra como el equipo principal de este equipo.

Ahora un equipo principal mantiene activamente una conexión con cada conexión habilitada, incluidas las que añadiste a mano. Antes, la conexión se establecía cuando el puntero se movía por primera vez hacia ese lado. Por eso cada ficha muestra con exactitud si está conectada o sin conexión. Un equipo que no es el equipo principal se comporta como antes.

Se puede volver a una versión anterior. La versión anterior ignora las nuevas claves de configuración y lee el archivo como de costumbre, pero en cuanto guarda la configuración las descarta. Si después actualizas de nuevo, el papel se vuelve a calcular a partir del contenido, y las huellas digitales registradas en las conexiones se aprenden de nuevo. Las claves se describen en [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md).

### Desde una versión sin el lienzo de disposición

No hay que configurar nada de nuevo. La primera vez que se inicia un equipo principal, RoamKey construye la disposición a partir de lo que hay: el equipo principal queda en el centro y cada conexión va a la celda del lado que tenía (`position`). Si dos conexiones tenían el mismo lado, la segunda se coloca automáticamente. La disposición se guarda de inmediato.

Las conexiones que ya existen cuentan como añadidas, así que se conectan sin que tengas que arrastrarlas. Por los equipos que habías descartado pero no añadido se vuelve a preguntar una vez, porque antes esa elección se conservaba solo mientras RoamKey estaba en ejecución.

RoamKey sigue escribiendo `position` como el lado junto al equipo principal, y lo deja sin cambios para un equipo que no está junto al equipo principal. Así, una versión sin el lienzo sigue encontrando los equipos que tocan al equipo principal en los lados en que estaban. Volver a una versión así tiene estas consecuencias:

- Los equipos que no tocan al equipo principal no se pueden colocar allí. Cada uno aparece en el lado donde tocó por última vez al equipo principal, posiblemente encima de otro equipo, y solo uno de dos equipos del mismo lado queda activado.
- La tabla `[arrangement]` y las demás claves nuevas se ignoran y se pierden en cuanto la versión anterior guarda la configuración. Cuando actualizas de nuevo, la disposición se construye otra vez a partir de `position` como se indicó, así que los equipos que estaban más lejos hay que volver a moverlos.
- Si vuelves a una versión que preguntaba por los equipos nuevos con **Permitir** e **Ignorar** pero no tenía el lienzo, se vuelve a preguntar tras reiniciar por los equipos que descartaste. Los equipos que vinieron con un cambio de equipo principal y todavía no se habían conectado muestran allí “Esperando tu permiso”.

## Actualizar desde Mousehop

RoamKey y Mousehop usan identificadores de protocolo distintos y no pueden conectarse entre sí. Sustituye Mousehop por RoamKey en todos tus equipos a la vez.

RoamKey guarda su configuración en `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` en Windows). Mousehop, la versión anterior, usaba el directorio `mousehop`. Al iniciarse, RoamKey importa la configuración de Mousehop si se cumplen dos condiciones:

- RoamKey todavía no tiene configuración propia: no hay `roamkey.pem`, y `config.toml` no existe o está vacío.
- El directorio de Mousehop existe.

RoamKey copia entonces el `config.toml` de Mousehop y su certificado, renombrado a `roamkey.pem`. El directorio de Mousehop no se toca. Si la copia falla, se eliminan los archivos parciales y la importación se intenta de nuevo en el siguiente inicio. No se importa nada cuando pasas `--config`, o cuando RoamKey ya tiene un certificado o un `config.toml` que no está vacío.

Como el certificado se traslada, la huella digital sigue siendo la misma, y las conexiones y autorizaciones conservan los ajustes que tenían. Consulta [Valores predeterminados de uso compartido](/docs/configuration/#sharing-defaults).

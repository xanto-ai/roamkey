# Spanish: settings window, release shortcut and language setting.

language-save-failed = No se pudo guardar el idioma elegido
language-title = Idioma
language-follow-system = Igual que el sistema

## Settings window, warnings at the top

settings-capture-status-title = Estado de lectura y ejecución de entrada
settings-capture-disabled-title = Lectura de entrada de este equipo desactivada
settings-capture-disabled-hint = Necesaria para las conexiones salientes (este equipo controla a otro) y entrantes (otro controla este).
settings-emulation-disabled-title = Ejecución de entrada en este equipo desactivada
settings-emulation-disabled-hint = Necesaria para las conexiones entrantes (otro equipo controla este).
settings-reenable = Reactivar
settings-relaunch-required-title = Hay que reiniciar
settings-relaunch-required-hint = Permiso “Accesibilidad” concedido: reinicia para activar la lectura y la ejecución de entrada.
settings-relaunch = Reiniciar
settings-grant-hint = Concede el permiso de “Accesibilidad” para activarlo.
settings-grant = Conceder
settings-relaunch-manually = Cierra RoamKey y ábrelo de nuevo.

## Settings window, "General" group

settings-general-title = General
settings-hostname-port-title = Nombre de host y puerto
settings-hostname-unknown = No se pudo determinar el nombre de host
settings-fingerprint-title = Huella digital del certificado
settings-launch-at-login = Abrir al iniciar sesión
settings-launch-at-login-hint = Inicia RoamKey en segundo plano al iniciar sesión
settings-port-failed = No se cambió el puerto: { $detail }

## Settings window, "Outgoing Auto-Release" group
##
## While this computer controls another one, the pointer comes back when it is pushed against
## the edge of the other screen for a while.

settings-auto-release-title = Liberación automática al controlar otro equipo
settings-auto-release-hint = Liberación de respaldo para cuando el otro equipo no puede avisar de que el puntero llegó al borde de su pantalla, normalmente porque esa pantalla está bloqueada. No afecta a los equipos que liberan el puntero por sí mismos; el atajo para liberar el puntero sigue funcionando en ambos casos.
settings-release-threshold-title = Umbral de liberación
settings-release-threshold-hint = Píxeles que hay que seguir empujando contra el borde de entrada antes de que se active la liberación automática.
settings-threshold-disabled = Desactivado
settings-threshold-px = { $n } px
settings-threshold-off = Apagado

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Conexiones salientes
settings-add = Añadir
settings-no-connections-title = Sin conexiones
settings-no-connections-hint = Añade un equipo nuevo con el botón +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Conexiones entrantes
settings-authorize = Autorizar
settings-no-devices-title = Ningún equipo registrado
settings-no-devices-hint = Autoriza un equipo nuevo con el botón “Autorizar”.

## Settings window, "Network Discovery" group

settings-discovery-title = Detección en la red
settings-discovery-hint = Anuncia (y consume) registros de Bonjour para que los equipos puedan elegir la interfaz preferida del sistema en equipos con varias conexiones de red. Desactívalo en redes donde un firewall bloquee el multicast de mDNS.
settings-mdns-title = Detección mDNS
settings-mdns-hint = Usa _roamkey._udp.local. para sugerir el orden de los servicios.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Privacidad del portapapeles
settings-clipboard-privacy-hint = Las aplicaciones de esta lista nunca comparten su portapapeles con otros equipos; es útil para gestores de contraseñas y otras herramientas cuyo portapapeles no quieres sincronizar.
settings-suppressed-apps = Aplicaciones excluidas
settings-apps-count =
    { $n ->
        [one] { $n } aplicación
       *[other] { $n } aplicaciones
    }
settings-manage = Administrar

## Settings window, "Release Shortcut" group

shortcut-title = Atajo de liberación
shortcut-hint = Mantén presionado este atajo para liberar el puntero y devolverlo a este equipo mientras otro equipo lo tiene capturado. Haz clic en el botón que muestra las teclas y presiona una nueva combinación para cambiarlo.
shortcut-release-title = Liberar el ratón
shortcut-release-hint = Predeterminado: Ctrl + Mayús + Alt + Super.
shortcut-button-tooltip = Haz clic y presiona una combinación de teclas para definir el atajo de liberación. Esc cancela.
shortcut-click-to-set = Haz clic para definir
shortcut-press = Presiona un atajo…

## Settings window, "About" group

settings-about-title = Acerca de
settings-version-title = Versión
settings-version-value = { $version } · compilación { $commit }
settings-copy-version-tooltip = Copiar los detalles completos de la versión
settings-built-title = Fecha de compilación
settings-source-title = Código fuente

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac desbloqueado. Cruza el borde de pantalla configurado para reanudar el reenvío.
settings-local-unsupported = { $name } copió archivos, pero este equipo aún no admite la transferencia de archivos.
settings-local-unsupported-no-name = Otro equipo copió archivos, pero este equipo aún no admite la transferencia de archivos.

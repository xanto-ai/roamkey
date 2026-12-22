# Spanish: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = Configurar RoamKey
perm-accessibility-title = Accesibilidad
perm-accessibility-hint = Permite que RoamKey mueva el puntero y escriba en este Mac mientras lo controlas desde otro equipo.
perm-open-settings = Abrir Ajustes
perm-input-monitoring-title = Monitorización de los dispositivos de entrada
perm-input-monitoring-hint = Permite que RoamKey siga el teclado y el ratón de este Mac para poder pasarlos a tus otros equipos.
perm-restart-explain = El permiso “Accesibilidad” está activado y es todo lo que RoamKey necesita para funcionar. Haz clic en “Reiniciar RoamKey” para empezar a usarlo; podrás activar “Monitorización de los dispositivos de entrada” más tarde.
perm-restart = Reiniciar RoamKey
perm-headline-missing =
    { $n ->
        [one] RoamKey necesita { $n } permiso más
       *[other] RoamKey necesita { $n } permisos más
    }
perm-summary-waiting = macOS solo permite activarlos manualmente. En cada elemento que aún no esté permitido, haz clic en “Abrir Ajustes” y activa RoamKey.
perm-footer-waiting = Esta ventana se actualiza sola. Cuando todo esté permitido, RoamKey se reinicia automáticamente.
perm-headline-all-allowed = Todo está permitido
perm-summary-checking = Comprobando de nuevo…
perm-headline-all-set = Todo listo
perm-summary-relaunching = Todos los permisos están concedidos. RoamKey se está reiniciando para que surtan efecto…
perm-headline-restarting = Reiniciando RoamKey
perm-summary-relaunching-ax = El permiso “Accesibilidad” está activado. RoamKey se está reiniciando para que surta efecto…
perm-summary-reopen-all = Todos los permisos están concedidos. Cierra RoamKey y ábrelo de nuevo para que surtan efecto.
perm-footer-cannot-restart = Esta copia de RoamKey no puede reiniciarse sola.
perm-headline-almost-done = Casi listo
perm-summary-reopen-ax = El permiso “Accesibilidad” está activado. Cierra RoamKey y ábrelo de nuevo para que surta efecto.
perm-allowed = Permitido
perm-not-allowed = No permitido

## Lock recovery window (macOS only)

lock-hide = Ocultar
lock-hide-tooltip = Oculta esta guía; no cambia el estado de bloqueo del Mac
lock-locked-title = El Mac está bloqueado
lock-locked-instructions = RoamKey pausó el reenvío y devolvió el teclado al Mac. Usa el teclado conectado físicamente al Mac: presiona Mayús una vez para reactivar la pantalla sin escribir ningún carácter y espera. Si esta ventana sigue indicando que está bloqueado, escribe la contraseña de tu Mac en ese mismo teclado y presiona Retorno.
lock-locked-assurance = Aquí no se escribe nada. RoamKey nunca lee, guarda ni envía tu contraseña.
lock-locked-status = Esperando la confirmación del desbloqueo…
lock-unavailable-title = Estado del Mac no disponible
lock-unavailable-instructions = RoamKey ya no puede confirmar el estado de bloqueo del Mac. No escribas tu contraseña mientras se muestre este mensaje. Cambia el monitor al Mac, usa Touch ID o Apple Watch, o usa tu conmutador de entrada por hardware.
lock-unavailable-assurance = RoamKey nunca te pedirá ni transmitirá la contraseña de tu Mac.
lock-unavailable-status = Esperando a que el Mac se vuelva a conectar…
lock-unlocked-title = El Mac está desbloqueado
lock-unlocked-instructions = Mueve el puntero a través del borde de pantalla configurado para iniciar una nueva sesión de reenvío.
lock-unlocked-assurance = La captura anterior no se reanudó automáticamente.
lock-unlocked-status = Desbloqueo confirmado
lock-peer-source = Estado autenticado desde { $addr }

## Windows for adding and confirming a computer

authorize-title = Equipo no autorizado
authorize-explain = Un equipo no autorizado intenta conectarse. ¿Quieres autorizarlo?
fingerprint-sha256 = Huella digital SHA-256
fingerprint-title = Añadir huella digital del certificado
fingerprint-explain = La huella digital del certificado identifica de forma única a cada equipo.
fingerprint-where = Puedes encontrarla en la sección `General` del equipo que quieres conectar.
fingerprint-description = Descripción
fingerprint-confirm = Confirmar

## Clipboard privacy window

privacy-suppressed-hint = Cuando la aplicación en primer plano de este equipo coincida con una entrada de abajo, el contenido de su portapapeles no se enviará a los demás equipos.
privacy-empty = Aún no hay aplicaciones excluidas — añade una abajo.
privacy-add-title = Añadir una aplicación
privacy-add-button = Añadir a la lista de exclusión
privacy-app-picker-title = Aplicación
privacy-pick-hint = Elige una aplicación en ejecución para excluirla.
privacy-remove-tooltip = Quitar de la lista de exclusión

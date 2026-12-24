# Spanish: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Usar como equipo principal
home-hint = El equipo principal es el que tiene el teclado y el ratón
home-status-waiting = Esperando al equipo principal…
home-no-network = Sin conexión a una red
home-discovering = Buscando equipos cercanos…
home-found-count =
    { $n ->
        [one] Se encontró { $n } equipo
       *[other] Se encontraron { $n } equipos
    }
home-found-awaiting =
    { $n ->
        [one] Se encontró { $n } equipo nuevo; arrástralo a la disposición para añadirlo
       *[other] Se encontraron { $n } equipos nuevos; arrástralos a la disposición para añadirlos
    }
home-found-some-awaiting =
    { $m ->
        [one] Se encontraron { $n } equipos nuevos; { $m } pendiente de añadir
       *[other] Se encontraron { $n } equipos nuevos; { $m } pendientes de añadir
    }
home-none-new = No hay equipos nuevos cerca
home-troubleshoot-title = No se encontraron otros equipos
home-troubleshoot-1 = Comprueba que estén en la misma red que este equipo
home-troubleshoot-2 = Comprueba que RoamKey esté abierto en ellos
home-troubleshoot-3 = También puedes añadir uno con su dirección IP
home-discover-button = Buscar

## Host screen

host-pending-title = Equipos pendientes de añadir
host-pending-admit = Añadir
host-pending-dismiss = No añadir
host-pending-card-label = { $name }, pendiente de añadir. Arrástralo a la disposición para añadirlo, o pulsa Intro para abrir el menú
host-pending-drag-hint = Suéltalo sobre la disposición de arriba para añadirlo; suéltalo en cualquier otro sitio para cancelar
host-pending-drop-hint = Suelta para añadirlo donde está el contorno punteado
host-connected-count =
    { $n ->
        [one] { $n } conectado
       *[other] { $n } conectados
    }
host-stop = Dejar de ser el equipo principal
host-badge = Equipo principal
host-owner-line = { $name } · { $addr }
host-details = Detalles…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Conectado al equipo principal
controlled-hint = Se comparten el teclado, el ratón, el portapapeles y los archivos
controlled-host-offline = El equipo principal está sin conexión
controlled-disconnect = Desconectar

## Choosing and joining a host

choose-host-prompt = Hay varios equipos principales cerca. Elige uno
choose-join = Unirse
stranger-host-prompt = “{ $name }” quiere controlar este equipo. ¿Prefieres unirte a él?
stranger-host-decline = No unirse
reconnect-host = Volver a conectar con “{ $name }”

## Settings

settings-open = Configuración
settings-ask-before-join = Preguntar antes de unirse a un equipo principal
settings-ask-before-join-hint = Si está activado, este equipo te pregunta antes de que un equipo principal pueda controlarlo

## Main window and computer status

app-title = RoamKey
device-status-connected = Conectado
device-status-connecting = Conectando…
device-status-offline = Sin conexión
device-status-disconnected = Desconectado
device-status-waiting-confirm = Esperando que acepte
controlled-connecting = Esperando a que el equipo principal se conecte
controlled-approve-hint = En “{ $name }”, arrastra este equipo a la disposición
device-status-waiting-approval = Pendiente de añadir
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Arrastra los equipos para que coincidan con su posición real sobre tu mesa
arrange-step-left = Mover a la izquierda
arrange-step-right = Mover a la derecha
arrange-step-up = Subir
arrange-step-down = Bajar
arrange-identify = Identificar
arrange-remove = Eliminar
arrange-no-room = No hay espacio en ese lado
arrange-fit = Ajustar a la ventana
arrange-remove-title = ¿Eliminar “{ $name }”?
arrange-remove-explain = Vuelve a su pantalla de inicio. Cuando hagas clic en “Buscar”, aparecerá de nuevo y podrás arrastrarlo a la disposición para añadirlo otra vez.
arrange-remove-cancel = Cancelar
device-unreachable = Hay un equipo sin conexión en medio; ahora no se puede llegar a este

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, equipo principal
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } posición a la derecha y { $m } posición por debajo del equipo principal
           *[other] { $n } posición a la derecha y { $m } posiciones por debajo del equipo principal
        }
       *[other] { $m ->
            [one] { $n } posiciones a la derecha y { $m } posición por debajo del equipo principal
           *[other] { $n } posiciones a la derecha y { $m } posiciones por debajo del equipo principal
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } posición a la derecha y { $m } posición por encima del equipo principal
           *[other] { $n } posición a la derecha y { $m } posiciones por encima del equipo principal
        }
       *[other] { $m ->
            [one] { $n } posiciones a la derecha y { $m } posición por encima del equipo principal
           *[other] { $n } posiciones a la derecha y { $m } posiciones por encima del equipo principal
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } posición a la izquierda y { $m } posición por debajo del equipo principal
           *[other] { $n } posición a la izquierda y { $m } posiciones por debajo del equipo principal
        }
       *[other] { $m ->
            [one] { $n } posiciones a la izquierda y { $m } posición por debajo del equipo principal
           *[other] { $n } posiciones a la izquierda y { $m } posiciones por debajo del equipo principal
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } posición a la izquierda y { $m } posición por encima del equipo principal
           *[other] { $n } posición a la izquierda y { $m } posiciones por encima del equipo principal
        }
       *[other] { $m ->
            [one] { $n } posiciones a la izquierda y { $m } posición por encima del equipo principal
           *[other] { $n } posiciones a la izquierda y { $m } posiciones por encima del equipo principal
        }
    }
tile-position-right =
    { $n ->
        [1] a la derecha del equipo principal
       *[other] { $n } posiciones a la derecha del equipo principal
    }
tile-position-left =
    { $n ->
        [1] a la izquierda del equipo principal
       *[other] { $n } posiciones a la izquierda del equipo principal
    }
tile-position-below =
    { $n ->
        [1] debajo del equipo principal
       *[other] { $n } posiciones debajo del equipo principal
    }
tile-position-above =
    { $n ->
        [1] encima del equipo principal
       *[other] { $n } posiciones encima del equipo principal
    }

## Taking over as host

takeover-button = Convertir este equipo en el principal
takeover-in-progress = Tomando el control…
takeover-failed-no-answer = No se pudo tomar el control: el equipo principal no respondió
takeover-failed-denied = No se pudo tomar el control: el equipo principal lo rechazó
takeover-host-offline = El equipo principal está sin conexión. Primero desconéctate de él y luego haz que este equipo sea el principal
takeover-host-too-old = El equipo principal usa una versión anterior de RoamKey que no puede ceder el control
takeover-busy = El equipo principal está cediendo el control a otro equipo
follow-host-prompt = El equipo principal ha cedido el control a “{ $name }”. ¿Quieres unirte?

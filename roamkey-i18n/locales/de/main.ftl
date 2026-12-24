# German: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Als Hauptcomputer festlegen
home-hint = Der Hauptcomputer ist der Computer mit Tastatur und Maus
home-status-waiting = Warten auf einen Hauptcomputer…
home-no-network = Nicht mit einem Netzwerk verbunden
home-discovering = Suche nach Computern in der Nähe…
home-found-count =
    { $n ->
        [one] { $n } Computer gefunden
       *[other] { $n } Computer gefunden
    }
home-found-awaiting =
    { $n ->
        [one] { $n } neuer Computer gefunden; ziehen Sie ihn in die Anordnung, um ihn hinzuzufügen
       *[other] { $n } neue Computer gefunden; ziehen Sie sie in die Anordnung, um sie hinzuzufügen
    }
home-found-some-awaiting =
    { $m ->
        [one] { $n } neue Computer gefunden, { $m } wartet aufs Hinzufügen
       *[other] { $n } neue Computer gefunden, { $m } warten aufs Hinzufügen
    }
home-none-new = Keine neuen Computer in der Nähe
home-troubleshoot-title = Keine anderen Computer gefunden
home-troubleshoot-1 = Stellen Sie sicher, dass sie im selben Netzwerk sind wie dieser Computer
home-troubleshoot-2 = Stellen Sie sicher, dass RoamKey auf ihnen geöffnet ist
home-troubleshoot-3 = Sie können auch einen per IP-Adresse hinzufügen
home-discover-button = Suchen

## Host screen

host-pending-title = Computer, die aufs Hinzufügen warten
host-pending-admit = Hinzufügen
host-pending-dismiss = Nicht hinzufügen
host-pending-card-label = { $name }, wartet aufs Hinzufügen. Ziehen Sie den Computer in die Anordnung, um ihn hinzuzufügen, oder drücken Sie die Eingabetaste für das Menü
host-pending-drag-hint = Lassen Sie ihn über der Anordnung oben los, um ihn hinzuzufügen; an anderer Stelle losgelassen wird abgebrochen
host-pending-drop-hint = Loslassen, um ihn an der gestrichelten Stelle hinzuzufügen
host-connected-count =
    { $n ->
        [one] { $n } verbunden
       *[other] { $n } verbunden
    }
host-stop = Nicht mehr Hauptcomputer sein
host-badge = Hauptcomputer
host-owner-line = { $name } · { $addr }
host-details = Einzelheiten…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Mit dem Hauptcomputer verbunden
controlled-hint = Tastatur, Maus, Zwischenablage und Dateien werden geteilt
controlled-host-offline = Der Hauptcomputer ist offline
controlled-disconnect = Trennen

## Choosing and joining a host

choose-host-prompt = In der Nähe gibt es mehrere Hauptcomputer. Wählen Sie einen aus
choose-join = Verbinden
stranger-host-prompt = „{ $name }“ möchte diesen Computer steuern. Stattdessen mit ihm verbinden?
stranger-host-decline = Nicht verbinden
reconnect-host = Erneut mit „{ $name }“ verbinden

## Settings

settings-open = Einstellungen
settings-ask-before-join = Vor dem Verbinden nachfragen
settings-ask-before-join-hint = Wenn aktiviert, fragt dieser Computer Sie, bevor ein Hauptcomputer ihn steuern darf

## Main window and computer status

app-title = RoamKey
device-status-connected = Verbunden
device-status-connecting = Verbinden…
device-status-offline = Offline
device-status-disconnected = Getrennt
device-status-waiting-confirm = Wartet auf Bestätigung
controlled-connecting = Warten auf die Verbindung des Hauptcomputers
controlled-approve-hint = Ziehen Sie auf „{ $name }“ diesen Computer in die Anordnung
device-status-waiting-approval = Wartet aufs Hinzufügen
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Ziehen Sie die Computer so, wie sie auf Ihrem Schreibtisch stehen
arrange-step-left = Nach links bewegen
arrange-step-right = Nach rechts bewegen
arrange-step-up = Nach oben bewegen
arrange-step-down = Nach unten bewegen
arrange-identify = Identifizieren
arrange-remove = Entfernen
arrange-no-room = Auf dieser Seite ist kein Platz mehr
arrange-fit = An Fenstergröße anpassen
arrange-remove-title = „{ $name }“ entfernen?
arrange-remove-explain = Der Computer kehrt zu seinem Startbildschirm zurück. Wenn Sie auf „Suchen“ klicken, erscheint er wieder, und Sie können ihn in die Anordnung ziehen, um ihn erneut hinzuzufügen.
arrange-remove-cancel = Abbrechen
device-unreachable = Ein Computer dazwischen ist offline, dieser ist gerade nicht erreichbar

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, Hauptcomputer
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } Platz rechts und { $m } Platz unterhalb des Hauptcomputers
           *[other] { $n } Platz rechts und { $m } Plätze unterhalb des Hauptcomputers
        }
       *[other] { $m ->
            [one] { $n } Plätze rechts und { $m } Platz unterhalb des Hauptcomputers
           *[other] { $n } Plätze rechts und { $m } Plätze unterhalb des Hauptcomputers
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } Platz rechts und { $m } Platz oberhalb des Hauptcomputers
           *[other] { $n } Platz rechts und { $m } Plätze oberhalb des Hauptcomputers
        }
       *[other] { $m ->
            [one] { $n } Plätze rechts und { $m } Platz oberhalb des Hauptcomputers
           *[other] { $n } Plätze rechts und { $m } Plätze oberhalb des Hauptcomputers
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } Platz links und { $m } Platz unterhalb des Hauptcomputers
           *[other] { $n } Platz links und { $m } Plätze unterhalb des Hauptcomputers
        }
       *[other] { $m ->
            [one] { $n } Plätze links und { $m } Platz unterhalb des Hauptcomputers
           *[other] { $n } Plätze links und { $m } Plätze unterhalb des Hauptcomputers
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } Platz links und { $m } Platz oberhalb des Hauptcomputers
           *[other] { $n } Platz links und { $m } Plätze oberhalb des Hauptcomputers
        }
       *[other] { $m ->
            [one] { $n } Plätze links und { $m } Platz oberhalb des Hauptcomputers
           *[other] { $n } Plätze links und { $m } Plätze oberhalb des Hauptcomputers
        }
    }
tile-position-right =
    { $n ->
        [1] rechts neben dem Hauptcomputer
       *[other] { $n } Plätze rechts vom Hauptcomputer
    }
tile-position-left =
    { $n ->
        [1] links neben dem Hauptcomputer
       *[other] { $n } Plätze links vom Hauptcomputer
    }
tile-position-below =
    { $n ->
        [1] direkt unterhalb des Hauptcomputers
       *[other] { $n } Plätze unterhalb des Hauptcomputers
    }
tile-position-above =
    { $n ->
        [1] direkt oberhalb des Hauptcomputers
       *[other] { $n } Plätze oberhalb des Hauptcomputers
    }

## Taking over as host

takeover-button = Selbst Hauptcomputer werden
takeover-in-progress = Übernahme läuft…
takeover-failed-no-answer = Übernahme nicht möglich: Der Hauptcomputer hat nicht geantwortet
takeover-failed-denied = Übernahme nicht möglich: Der Hauptcomputer hat abgelehnt
takeover-host-offline = Der Hauptcomputer ist offline. Trennen Sie zuerst die Verbindung und machen Sie dann diesen Computer zum Hauptcomputer
takeover-host-too-old = Der Hauptcomputer verwendet eine ältere Version von RoamKey, die keine Übergabe unterstützt
takeover-busy = Der Hauptcomputer übergibt gerade an einen anderen Computer
follow-host-prompt = Der Hauptcomputer hat die Rolle an „{ $name }“ übergeben. Mit diesem verbinden?

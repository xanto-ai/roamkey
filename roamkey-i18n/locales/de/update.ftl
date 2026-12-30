# German: new versions of RoamKey.

## Card in the main window: titles
update-available = RoamKey { $version } ist verfügbar
update-behind = Einige Computer haben eine ältere Version
update-preparing = RoamKey { $version } wird vorbereitet…
update-waiting-files = Es werden noch Dateien übertragen
update-blocked-one = „{ $name }“ ist nicht bereit
update-blocked-here = Dieser Computer ist nicht bereit
update-blocked-some =
    { $n ->
        [one] { $n } Computer ist nicht bereit
       *[other] { $n } Computer sind nicht bereit
    }
update-countdown =
    { $n ->
        [one] Installation in { $n } Sekunde
       *[other] Installation in { $n } Sekunden
    }
update-installing = RoamKey { $version } wird installiert…
update-done = Auf RoamKey { $version } aktualisiert
update-one-more-step = Aktualisiert, ein Schritt fehlt noch
update-not-all = Einige Computer wurden nicht aktualisiert
update-not-done = Die Aktualisierung hat nicht funktioniert

## Card in the main window: explanations below the title
update-this-has = Dieser Computer hat Version { $version }
update-this-is-new = Dieser Computer hat bereits Version { $version }
update-count =
    { $n ->
        [one] { $n } von { $m } Computern wird aktualisiert
       *[other] { $n } von { $m } Computern werden aktualisiert
    }
update-on-host = Starten Sie die Aktualisierung auf dem Hauptcomputer „{ $name }“
update-by-hand = Für Computer, die Sie manuell aktualisieren, finden Sie das Installationsprogramm über „Downloadseite“
update-keep-working = Sie können weiterarbeiten. Installiert wird, sobald alles bereit ist
update-keep-working-all = Sie können weiterarbeiten. Installiert wird erst, wenn alle Computer bereit sind
update-files-moving = Die Aktualisierung geht weiter, sobald alle Dateien angekommen sind
update-nothing-installed = Es wurde noch nichts installiert
update-will-reopen = RoamKey wird automatisch beendet und wieder geöffnet; Tastatur und Maus setzen kurz aus
update-started-by = Auf dem Hauptcomputer „{ $name }“ gestartet
update-all-done =
    { $n ->
        [2] Beide Computer sind auf dem neuesten Stand
        [one] { $n } Computer ist auf dem neuesten Stand
       *[other] Alle { $n } Computer sind auf dem neuesten Stand
    }

## Card in the main window: list of computers
update-this-computer = Dieser Computer
update-plan-update = Wird aktualisiert
update-plan-current = Auf dem neuesten Stand
update-plan-offline = Offline, wird diesmal nicht aktualisiert
update-plan-too-old = Version zu alt, um sich selbst zu aktualisieren; bitte manuell aktualisieren
update-plan-platform = Auf diesem System bitte manuell aktualisieren; die Anleitung finden Sie über „Downloadseite“
update-plan-disk-image = Bewegen Sie RoamKey zuerst in den Ordner „Programme“ und öffnen Sie es dann von dort
update-plan-not-writable = RoamKey kann am jetzigen Ort nicht ersetzt werden; bitte manuell aktualisieren
update-plan-not-installed = Nicht mit dem Installationsprogramm eingerichtet; bitte manuell aktualisieren
update-plan-there = Bitte am Computer selbst aktualisieren
update-stage-idle = Wartet
update-stage-downloading = Wird geladen, { $n } %
update-stage-checking = Download wird geprüft
update-stage-ready = Bereit
update-stage-installing = Wird installiert
update-stage-done = Aktualisiert
update-rolled-back = Nicht aktualisiert; es läuft wieder die alte Version
update-needs-permission = Aktualisiert, aber Tastatur und Maus funktionieren noch nicht. Folgen Sie auf dem betreffenden Computer den Schritten, die RoamKey anzeigt, um den Zugriff wieder zu erlauben
update-needs-permission-here = Aktualisiert, aber Tastatur und Maus funktionieren noch nicht. Folgen Sie den Schritten, die RoamKey anzeigt, um den Zugriff wieder zu erlauben

## Why something did not work
update-error-no-info = Keine Antwort von GitHub, Gitee oder roamkey.ai. Prüfen Sie die Internetverbindung
update-error-bad-info = Die Angaben zu neuen Versionen sind nicht vertrauenswürdig und wurden nicht verwendet. Versuchen Sie es später erneut
update-error-not-offered = Diese Version wurde zurückgezogen und kann nicht mehr installiert werden
update-error-download = Der Download wurde nicht abgeschlossen. Prüfen Sie die Internetverbindung
update-error-corrupt = Die geladene Datei ist nicht die richtige und wurde deshalb nicht installiert
update-error-publisher = Die geladene App stammt nicht von den Entwicklern von RoamKey und wurde deshalb nicht installiert
update-error-no-space = Nicht genug freier Speicherplatz
update-error-not-writable = Keine Berechtigung, RoamKey zu ersetzen; bitte manuell aktualisieren
update-error-system-too-old = Das Betriebssystem ist zu alt für diese Version
update-error-install = Installation nicht möglich; die alte Version wird weiter verwendet
update-error-did-not-start = Die neue Version ließ sich nicht öffnen; es läuft wieder die alte
update-error-busy = Es läuft bereits eine andere Aktualisierung
update-error-interrupted = RoamKey wurde während der Aktualisierung beendet oder der Computer ausgeschaltet
update-error-offline = Der Computer ist offline gegangen
update-error-missing = Seit der Aktualisierung nicht wieder verbunden. Prüfen Sie, ob der Computer eingeschaltet und RoamKey geöffnet ist
update-error-other = Ein unerwartetes Problem ist aufgetreten. Versuchen Sie es erneut

## Card in the main window: buttons
update-start = Aktualisieren
update-start-all = Alle aktualisieren
update-skip = Diese Version überspringen
update-whats-new = Neuerungen
update-details = Einzelheiten
update-less = Weniger anzeigen
update-page = Downloadseite
update-retry = Erneut versuchen
update-without-failed = Andere zuerst aktualisieren
update-cancel = Abbrechen
update-dismiss = Verstanden

## Settings window, "About" group
update-auto-title = Automatisch nach neuen Versionen suchen
update-auto-hint = Ruft einmal am Tag GitHub, Gitee und roamkey.ai auf. Über Sie wird dabei nichts gesendet.
update-check-title = Neue Version
update-check-button = Jetzt suchen
update-view = Anzeigen
update-check-never = Noch nicht gesucht
update-checking = Wird gesucht…
update-up-to-date = Sie haben die neueste Version
update-check-failed = Suche nach einer neuen Version nicht möglich

## System notifications, once per version while the window is closed
update-notify-available = RoamKey { $version } ist verfügbar. Öffnen Sie RoamKey, um es zu aktualisieren.
update-notify-on-host = RoamKey { $version } ist verfügbar. Starten Sie die Aktualisierung auf dem Hauptcomputer „{ $name }“.

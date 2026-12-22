# German: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = RoamKey einrichten
perm-accessibility-title = Bedienungshilfen
perm-accessibility-hint = Ermöglicht RoamKey, den Zeiger zu bewegen und auf diesem Mac zu tippen, während Sie ihn von einem anderen Computer aus steuern.
perm-open-settings = Einstellungen öffnen
perm-input-monitoring-title = Eingabeüberwachung
perm-input-monitoring-hint = Ermöglicht RoamKey, Tastatur und Maus von diesem Mac zu verfolgen, damit sie zu Ihren anderen Computern wechseln können.
perm-restart-explain = „Bedienungshilfen“ ist aktiviert, mehr braucht RoamKey nicht. Klicken Sie auf „RoamKey neu starten“, um es zu verwenden; „Eingabeüberwachung“ können Sie später aktivieren.
perm-restart = RoamKey neu starten
perm-headline-missing =
    { $n ->
        [one] RoamKey benötigt { $n } weitere Berechtigung
       *[other] RoamKey benötigt { $n } weitere Berechtigungen
    }
perm-summary-waiting = macOS erlaubt nur Ihnen selbst, diese zu aktivieren. Klicken Sie bei jedem Eintrag, der noch nicht erlaubt ist, auf „Einstellungen öffnen“ und schalten Sie RoamKey ein.
perm-footer-waiting = Dieses Fenster aktualisiert sich selbst. Sobald alles erlaubt ist, startet RoamKey automatisch neu.
perm-headline-all-allowed = Alles erlaubt
perm-summary-checking = Wird erneut geprüft…
perm-headline-all-set = Alles bereit
perm-summary-relaunching = Alle Berechtigungen wurden erteilt. RoamKey startet neu, damit sie wirksam werden…
perm-headline-restarting = RoamKey wird neu gestartet
perm-summary-relaunching-ax = „Bedienungshilfen“ ist aktiviert. RoamKey startet neu, damit es wirksam wird…
perm-summary-reopen-all = Alle Berechtigungen wurden erteilt. Beenden Sie RoamKey und öffnen Sie es erneut, damit sie wirksam werden.
perm-footer-cannot-restart = Diese Kopie von RoamKey kann sich nicht selbst neu starten.
perm-headline-almost-done = Fast fertig
perm-summary-reopen-ax = „Bedienungshilfen“ ist aktiviert. Beenden Sie RoamKey und öffnen Sie es erneut, damit es wirksam wird.
perm-allowed = Erlaubt
perm-not-allowed = Nicht erlaubt

## Lock recovery window (macOS only)

lock-hide = Ausblenden
lock-hide-tooltip = Diesen Hinweis ausblenden; der Sperrstatus des Mac ändert sich dadurch nicht
lock-locked-title = Mac ist gesperrt
lock-locked-instructions = RoamKey hat die Weiterleitung angehalten und die Tastatur an den Mac zurückgegeben. Verwenden Sie die Tastatur, die direkt am Mac angeschlossen ist: Drücken Sie einmal die Umschalttaste, um den Mac aufzuwecken, ohne ein Zeichen einzugeben, und warten Sie dann. Wenn dieses Fenster weiterhin „Mac ist gesperrt“ anzeigt, geben Sie Ihr Mac-Passwort ein und drücken Sie die Eingabetaste.
lock-locked-assurance = Hier wird nichts eingegeben. RoamKey liest, speichert oder sendet Ihr Passwort niemals.
lock-locked-status = Warten auf bestätigte Entsperrung…
lock-unavailable-title = Mac-Status nicht verfügbar
lock-unavailable-instructions = RoamKey kann den Sperrstatus des Mac nicht mehr bestätigen. Geben Sie Ihr Passwort nicht ein, solange diese Meldung angezeigt wird. Schalten Sie den Monitor auf den Mac um, verwenden Sie Touch ID oder Apple Watch oder nutzen Sie Ihren Hardware-Eingabeumschalter.
lock-unavailable-assurance = RoamKey fragt Ihr Mac-Passwort niemals ab und überträgt es nie.
lock-unavailable-status = Warten, bis sich der Mac erneut verbindet…
lock-unlocked-title = Mac ist entsperrt
lock-unlocked-instructions = Bewegen Sie den Zeiger über den eingestellten Bildschirmrand, um eine neue Weiterleitungssitzung zu starten.
lock-unlocked-assurance = Die vorherige Weiterleitung wurde nicht automatisch fortgesetzt.
lock-unlocked-status = Entsperrung bestätigt
lock-peer-source = Authentifizierter Status von { $addr }

## Windows for adding and confirming a computer

authorize-title = Nicht autorisierter Computer
authorize-explain = Ein nicht autorisierter Computer versucht, eine Verbindung herzustellen. Möchten Sie diesen Computer autorisieren?
fingerprint-sha256 = SHA-256-Fingerabdruck
fingerprint-title = Fingerabdruck des Zertifikats hinzufügen
fingerprint-explain = Der Fingerabdruck des Zertifikats dient als eindeutige Kennung eines Computers.
fingerprint-where = Sie finden ihn im Bereich `Allgemein` des Computers, mit dem Sie sich verbinden möchten.
fingerprint-description = Beschreibung
fingerprint-confirm = Bestätigen

## Clipboard privacy window

privacy-suppressed-hint = Wenn die vorderste App auf diesem Computer einem Eintrag unten entspricht, wird der Inhalt ihrer Zwischenablage nicht an andere Computer gesendet.
privacy-empty = Noch keine Apps ausgeschlossen — unten kann eine hinzugefügt werden.
privacy-add-title = App hinzufügen
privacy-add-button = Zur Ausschlussliste hinzufügen
privacy-app-picker-title = App
privacy-pick-hint = Wählen Sie eine laufende App zum Ausschließen aus.
privacy-remove-tooltip = Aus der Ausschlussliste entfernen

# German: settings window, release shortcut and language setting.

language-save-failed = Die Spracheinstellung konnte nicht gespeichert werden
language-title = Sprache
language-follow-system = Wie das System

## Settings window, warnings at the top

settings-capture-status-title = Status: Eingaben lesen / ausführen
settings-capture-disabled-title = Eingaben werden nicht gelesen
settings-capture-disabled-hint = Nötig für Verbindungen zu und von anderen Computern.
settings-emulation-disabled-title = Eingaben werden nicht ausgeführt
settings-emulation-disabled-hint = Nötig für Verbindungen von anderen Computern.
settings-reenable = Erneut aktivieren
settings-relaunch-required-title = Neustart erforderlich
settings-relaunch-required-hint = Die Berechtigung „Bedienungshilfen“ ist erteilt — starten Sie neu, um das Lesen und Ausführen von Eingaben zu aktivieren.
settings-relaunch = Neu starten
settings-grant-hint = Erteilen Sie die Berechtigung „Bedienungshilfen“, um dies zu aktivieren.
settings-grant = Erteilen
settings-relaunch-manually = Beenden Sie RoamKey und öffnen Sie es erneut.

## Settings window, "General" group

settings-general-title = Allgemein
settings-hostname-port-title = Hostname und Port
settings-hostname-unknown = Hostname konnte nicht ermittelt werden
settings-fingerprint-title = Fingerabdruck des Zertifikats
settings-launch-at-login = Beim Anmelden starten
settings-launch-at-login-hint = RoamKey beim Anmelden im Hintergrund starten
settings-port-failed = Der Port wurde nicht geändert: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Automatische Freigabe beim Steuern
settings-auto-release-hint = Ersatz-Freigabe, falls der andere Computer nicht melden kann, dass der Zeiger seinen Rand erreicht hat — meist weil dessen Bildschirm gesperrt ist. Ohne Wirkung bei Computern, die selbst freigeben; die Tastenkombination zum Freigeben funktioniert in beiden Fällen weiterhin.
settings-release-threshold-title = Schwellenwert für die Freigabe
settings-release-threshold-hint = Wie viele Pixel der Zeiger über den Eintrittsrand hinaus gegen den Bildschirmrand gedrückt werden muss, bevor die automatische Freigabe auslöst.
settings-threshold-disabled = Deaktiviert
settings-threshold-px = { $n } px
settings-threshold-off = aus

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Verbindungen zu anderen Computern
settings-add = Hinzufügen
settings-no-connections-title = Keine Verbindungen
settings-no-connections-hint = Fügen Sie über die Schaltfläche + einen neuen Computer hinzu.

## Settings window, "Incoming Connections" group

settings-incoming-title = Verbindungen von anderen Computern
settings-authorize = Autorisieren
settings-no-devices-title = Keine Computer registriert
settings-no-devices-hint = Autorisieren Sie über die Schaltfläche „Autorisieren“ einen neuen Computer.

## Settings window, "Network Discovery" group

settings-discovery-title = Netzwerkerkennung
settings-discovery-hint = Bonjour-Einträge bekannt machen (und auswerten), damit andere Computer bei Computern mit mehreren Netzwerkverbindungen die vom Betriebssystem bevorzugte Schnittstelle wählen können. Ausschalten in Netzwerken, in denen mDNS-Multicast durch eine Firewall blockiert wird.
settings-mdns-title = mDNS-Erkennung
settings-mdns-hint = _roamkey._udp.local. für Hinweise zur Dienstreihenfolge verwenden.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Datenschutz der Zwischenablage
settings-clipboard-privacy-hint = Apps in dieser Liste teilen ihre Zwischenablage nie mit anderen Computern — nützlich für Passwortmanager und andere Programme, deren Zwischenablage nicht synchronisiert werden soll.
settings-suppressed-apps = Ausgeschlossene Apps
settings-apps-count =
    { $n ->
        [one] { $n } App
       *[other] { $n } Apps
    }
settings-manage = Verwalten

## Settings window, "Release Shortcut" group

shortcut-title = Tastenkombination zum Freigeben
shortcut-hint = Halten Sie diese Tastenkombination gedrückt, um den Zeiger wieder an diesen Computer freizugeben, während ein anderer Computer ihn übernommen hat. Klicken Sie auf das Feld und drücken Sie eine neue Kombination, um sie zu ändern.
shortcut-release-title = Maus freigeben
shortcut-release-hint = Standard: Strg + Umschalt + Alt + Super.
shortcut-button-tooltip = Klicken und eine Tastenkombination drücken, um die Freigabe festzulegen. Esc bricht ab.
shortcut-click-to-set = Zum Festlegen klicken
shortcut-press = Tastenkombination drücken…

## Settings window, "About" group

settings-about-title = Info
settings-version-title = Version
settings-version-value = { $version } · Build { $commit }
settings-copy-version-tooltip = Vollständige Versionsdetails kopieren
settings-built-title = Erstellt am
settings-source-title = Quellcode

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac entsperrt. Bewegen Sie den Zeiger über den eingestellten Bildschirmrand, um die Weiterleitung fortzusetzen.
settings-local-unsupported = „{ $name }“ hat Dateien kopiert, aber dieser Computer unterstützt die Dateiübertragung noch nicht.
settings-local-unsupported-no-name = Ein anderer Computer hat Dateien kopiert, aber dieser Computer unterstützt die Dateiübertragung noch nicht.

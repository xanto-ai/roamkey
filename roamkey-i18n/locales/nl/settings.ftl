# Dutch: settings window, release shortcut and language setting.

language-save-failed = De taalinstelling kon niet worden bewaard
language-title = Taal
language-follow-system = Zoals het systeem

## Settings window, warnings at the top

settings-capture-status-title = Status: invoer lezen / uitvoeren
settings-capture-disabled-title = Invoer wordt niet gelezen
settings-capture-disabled-hint = Nodig voor verbindingen naar en van andere computers.
settings-emulation-disabled-title = Invoer wordt niet uitgevoerd
settings-emulation-disabled-hint = Nodig voor verbindingen van andere computers.
settings-reenable = Opnieuw inschakelen
settings-relaunch-required-title = Opnieuw starten nodig
settings-relaunch-required-hint = “Toegankelijkheid” is toegestaan — start opnieuw om het lezen en uitvoeren van invoer te activeren.
settings-relaunch = Opnieuw starten
settings-grant-hint = Geef toestemming voor “Toegankelijkheid” om dit in te schakelen.
settings-grant = Toestemming geven
settings-relaunch-manually = Stop RoamKey en open het opnieuw.

## Settings window, "General" group

settings-general-title = Algemeen
settings-hostname-port-title = Hostnaam en poort
settings-hostname-unknown = Hostnaam kon niet worden bepaald
settings-fingerprint-title = Vingerafdruk van certificaat
settings-launch-at-login = Openen bij inloggen
settings-launch-at-login-hint = RoamKey op de achtergrond starten wanneer je inlogt
settings-port-failed = De poort is niet gewijzigd: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Automatisch vrijgeven bij besturen
settings-auto-release-hint = Terugvaloptie voor vrijgeven als de andere computer niet kan melden dat de aanwijzer zijn rand heeft bereikt — meestal omdat het scherm van die computer vergrendeld is. Geen effect op computers die zelf vrijgeven; de toetscombinatie voor vrijgeven werkt in beide gevallen nog.
settings-release-threshold-title = Drempel voor vrijgeven
settings-release-threshold-hint = Aantal pixels waarmee de aanwijzer tegen de schermrand moet blijven duwen, voorbij de rand waar hij binnenkwam, voordat automatisch wordt vrijgegeven.
settings-threshold-disabled = Uitgeschakeld
settings-threshold-px = { $n } px
settings-threshold-off = uit

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Verbindingen naar andere computers
settings-add = Toevoegen
settings-no-connections-title = Geen verbindingen
settings-no-connections-hint = Voeg een nieuwe computer toe via de knop +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Verbindingen van andere computers
settings-authorize = Autoriseren
settings-no-devices-title = Geen computers geregistreerd
settings-no-devices-hint = Autoriseer een nieuwe computer via de knop “Autoriseren”.

## Settings window, "Network Discovery" group

settings-discovery-title = Netwerkdetectie
settings-discovery-hint = Bonjour-records bekendmaken (en gebruiken) zodat andere computers bij computers met meerdere netwerkverbindingen de interface kunnen kiezen die het besturingssysteem verkiest. Zet dit uit op netwerken waar mDNS-multicast door een firewall wordt geblokkeerd.
settings-mdns-title = mDNS-detectie
settings-mdns-hint = _roamkey._udp.local. gebruiken voor aanwijzingen over de volgorde van services.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Privacy van het klembord
settings-clipboard-privacy-hint = Apps in deze lijst delen hun klembord nooit met andere computers — handig voor wachtwoordbeheerders en andere programma’s waarvan je het klembord niet wilt synchroniseren.
settings-suppressed-apps = Uitgesloten apps
settings-apps-count =
    { $n ->
        [one] { $n } app
       *[other] { $n } apps
    }
settings-manage = Beheren

## Settings window, "Release Shortcut" group

shortcut-title = Toetscombinatie voor vrijgeven
shortcut-hint = Houd deze toetscombinatie ingedrukt om de aanwijzer weer vrij te geven aan deze computer terwijl een andere computer hem heeft overgenomen. Klik op de knop en druk op een nieuwe combinatie om hem te wijzigen.
shortcut-release-title = Muis vrijgeven
shortcut-release-hint = Standaard: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Klik en druk op een toetscombinatie om de toetscombinatie voor vrijgeven in te stellen. Esc annuleert.
shortcut-click-to-set = Klik om in te stellen
shortcut-press = Druk op een toetscombinatie…

## Settings window, "About" group

settings-about-title = Over
settings-version-title = Versie
settings-version-value = { $version } · build { $commit }
settings-copy-version-tooltip = Volledige versiegegevens kopiëren
settings-built-title = Builddatum
settings-source-title = Broncode

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac ontgrendeld. Beweeg over de ingestelde schermrand om het doorsturen te hervatten.
settings-local-unsupported = “{ $name }” heeft bestanden gekopieerd, maar deze computer ondersteunt bestandsoverdracht nog niet.
settings-local-unsupported-no-name = Een andere computer heeft bestanden gekopieerd, maar deze computer ondersteunt bestandsoverdracht nog niet.

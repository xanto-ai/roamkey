# Dutch: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = RoamKey instellen
perm-accessibility-title = Toegankelijkheid
perm-accessibility-hint = Laat RoamKey de aanwijzer bewegen en typen op deze Mac terwijl je hem vanaf een andere computer bestuurt.
perm-open-settings = Instellingen openen
perm-input-monitoring-title = Invoer vastleggen
perm-input-monitoring-hint = Laat RoamKey het toetsenbord en de muis van deze Mac volgen, zodat ze naar je andere computers kunnen overschakelen.
perm-restart-explain = “Toegankelijkheid” staat aan, en meer heeft RoamKey niet nodig. Klik op “RoamKey opnieuw starten” om het te gebruiken; “Invoer vastleggen” kun je later aanzetten.
perm-restart = RoamKey opnieuw starten
perm-headline-missing =
    { $n ->
        [one] RoamKey heeft nog { $n } toestemming nodig
       *[other] RoamKey heeft nog { $n } toestemmingen nodig
    }
perm-summary-waiting = macOS laat alleen jou zelf deze toestemmingen aanzetten. Klik bij elk onderdeel dat nog niet is toegestaan op “Instellingen openen” en schakel RoamKey in.
perm-footer-waiting = Dit venster wordt automatisch bijgewerkt. Zodra alles is toegestaan, start RoamKey vanzelf opnieuw.
perm-headline-all-allowed = Alles is toegestaan
perm-summary-checking = Opnieuw controleren…
perm-headline-all-set = Klaar
perm-summary-relaunching = Alle toestemmingen zijn verleend. RoamKey start opnieuw zodat ze van kracht worden…
perm-headline-restarting = RoamKey wordt opnieuw gestart
perm-summary-relaunching-ax = “Toegankelijkheid” staat aan. RoamKey start opnieuw zodat dit van kracht wordt…
perm-summary-reopen-all = Alle toestemmingen zijn verleend. Stop RoamKey en open het opnieuw zodat ze van kracht worden.
perm-footer-cannot-restart = Deze kopie van RoamKey kan zichzelf niet opnieuw starten.
perm-headline-almost-done = Bijna klaar
perm-summary-reopen-ax = “Toegankelijkheid” staat aan. Stop RoamKey en open het opnieuw zodat dit van kracht wordt.
perm-allowed = Toegestaan
perm-not-allowed = Niet toegestaan

## Lock recovery window (macOS only)

lock-hide = Verbergen
lock-hide-tooltip = Deze uitleg verbergen; de vergrendelstatus van de Mac verandert niet
lock-locked-title = Mac is vergrendeld
lock-locked-instructions = RoamKey heeft het doorsturen gepauzeerd en het toetsenbord teruggegeven aan de Mac. Gebruik het toetsenbord dat fysiek op de Mac is aangesloten: druk één keer op Shift om de Mac te activeren zonder een teken in te voeren en wacht daarna. Als dit venster nog steeds “Mac is vergrendeld” toont, typ dan het wachtwoord van je Mac en druk op Return.
lock-locked-assurance = Hier wordt niets ingevoerd. RoamKey leest, bewaart of verstuurt je wachtwoord nooit.
lock-locked-status = Wachten op bevestigde ontgrendeling…
lock-unavailable-title = Status van Mac niet beschikbaar
lock-unavailable-instructions = RoamKey kan de vergrendelstatus van de Mac niet meer bevestigen. Typ je wachtwoord niet zolang dit bericht wordt getoond. Schakel de monitor om naar de Mac, gebruik Touch ID of Apple Watch, of gebruik je hardwareschakelaar voor invoer.
lock-unavailable-assurance = RoamKey zal nooit om het wachtwoord van je Mac vragen of dat versturen.
lock-unavailable-status = Wachten tot de Mac opnieuw verbinding maakt…
lock-unlocked-title = Mac is ontgrendeld
lock-unlocked-instructions = Beweeg de aanwijzer over de ingestelde schermrand om een nieuwe doorstuursessie te starten.
lock-unlocked-assurance = Het eerdere doorsturen is niet automatisch hervat.
lock-unlocked-status = Ontgrendeling bevestigd
lock-peer-source = Geverifieerde status van { $addr }

## Windows for adding and confirming a computer

authorize-title = Niet-geautoriseerde computer
authorize-explain = Een niet-geautoriseerde computer probeert verbinding te maken. Wil je deze computer autoriseren?
fingerprint-sha256 = SHA-256-vingerafdruk
fingerprint-title = Vingerafdruk van certificaat toevoegen
fingerprint-explain = De vingerafdruk van het certificaat dient als unieke identificatie van een computer.
fingerprint-where = Je vindt hem onder het onderdeel `Algemeen` van de computer waarmee je wilt verbinden.
fingerprint-description = Beschrijving
fingerprint-confirm = Bevestigen

## Clipboard privacy window

privacy-suppressed-hint = Wanneer de voorste app op deze computer overeenkomt met een onderstaand item, wordt de inhoud van het klembord ervan niet naar andere computers gestuurd.
privacy-empty = Nog geen apps uitgesloten — voeg er hieronder een toe.
privacy-add-title = App toevoegen
privacy-add-button = Toevoegen aan uitsluitingslijst
privacy-app-picker-title = App
privacy-pick-hint = Kies een geopende app om uit te sluiten.
privacy-remove-tooltip = Verwijderen uit uitsluitingslijst

# Dutch: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Instellen als hoofdcomputer
home-hint = De hoofdcomputer is de computer met het toetsenbord en de muis
home-status-waiting = Wachten op een hoofdcomputer…
home-no-network = Niet verbonden met een netwerk
home-discovering = Zoeken naar computers in de buurt…
home-found-count =
    { $n ->
        [one] { $n } computer gevonden
       *[other] { $n } computers gevonden
    }
home-found-awaiting =
    { $n ->
        [one] { $n } nieuwe computer gevonden; sleep hem naar de opstelling om hem toe te voegen
       *[other] { $n } nieuwe computers gevonden; sleep ze naar de opstelling om ze toe te voegen
    }
home-found-some-awaiting =
    { $m ->
        [one] { $n } nieuwe computers gevonden, { $m } wacht om toegevoegd te worden
       *[other] { $n } nieuwe computers gevonden, { $m } wachten om toegevoegd te worden
    }
home-none-new = Geen nieuwe computers in de buurt
home-troubleshoot-title = Geen andere computers gevonden
home-troubleshoot-1 = Controleer of ze op hetzelfde netwerk zitten als deze computer
home-troubleshoot-2 = Controleer of RoamKey op die computers is geopend
home-troubleshoot-3 = Je kunt er ook een toevoegen via het IP-adres
home-discover-button = Zoeken

## Host screen

host-pending-title = Computers die wachten om toegevoegd te worden
host-pending-admit = Toevoegen
host-pending-dismiss = Niet toevoegen
host-pending-card-label = { $name }, wacht om toegevoegd te worden. Sleep de computer naar de opstelling om hem toe te voegen, of druk op Enter voor het menu
host-pending-drag-hint = Laat hem los op de opstelling hierboven om hem toe te voegen; laat hem ergens anders los om te annuleren
host-pending-drop-hint = Laat los om hem toe te voegen waar de stippellijn staat
host-connected-count =
    { $n ->
        [one] { $n } verbonden
       *[other] { $n } verbonden
    }
host-stop = Niet langer hoofdcomputer zijn
host-badge = Hoofdcomputer
host-owner-line = { $name } · { $addr }
host-details = Details…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Verbonden met de hoofdcomputer
controlled-hint = Toetsenbord, muis, klembord en bestanden worden gedeeld
controlled-host-offline = De hoofdcomputer is offline
controlled-disconnect = Verbreken

## Choosing and joining a host

choose-host-prompt = Er zijn meerdere hoofdcomputers in de buurt. Kies er een
choose-join = Verbinden
stranger-host-prompt = “{ $name }” wil deze computer besturen. Liever daarmee verbinden?
stranger-host-decline = Niet verbinden
reconnect-host = Opnieuw verbinden met “{ $name }”

## Settings

settings-open = Instellingen
settings-ask-before-join = Vragen voordat je verbindt
settings-ask-before-join-hint = Indien ingeschakeld vraagt deze computer eerst jou voordat een hoofdcomputer hem kan besturen

## Main window and computer status

app-title = RoamKey
device-status-connected = Verbonden
device-status-connecting = Verbinden…
device-status-offline = Offline
device-status-disconnected = Verbinding verbroken
device-status-waiting-confirm = Wacht op bevestiging
controlled-connecting = Wachten tot de hoofdcomputer verbinding maakt
controlled-approve-hint = Sleep op “{ $name }” deze computer naar de opstelling
device-status-waiting-approval = Wacht op toevoeging
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Sleep de computers zo dat ze overeenkomen met hoe ze op je bureau staan
arrange-step-left = Naar links verplaatsen
arrange-step-right = Naar rechts verplaatsen
arrange-step-up = Omhoog verplaatsen
arrange-step-down = Omlaag verplaatsen
arrange-identify = Identificeren
arrange-remove = Verwijderen
arrange-no-room = Aan die kant is geen ruimte meer
arrange-fit = Aanpassen aan venster
arrange-remove-title = “{ $name }” verwijderen?
arrange-remove-explain = De computer gaat terug naar zijn beginscherm. Als je op “Zoeken” klikt, verschijnt hij weer en kun je hem naar de opstelling slepen om hem opnieuw toe te voegen.
arrange-remove-cancel = Annuleren
device-unreachable = Een computer ertussen is offline, dus deze is nu niet bereikbaar

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, hoofdcomputer
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } plaats rechts en { $m } plaats onder de hoofdcomputer
           *[other] { $n } plaats rechts en { $m } plaatsen onder de hoofdcomputer
        }
       *[other] { $m ->
            [one] { $n } plaatsen rechts en { $m } plaats onder de hoofdcomputer
           *[other] { $n } plaatsen rechts en { $m } plaatsen onder de hoofdcomputer
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } plaats rechts en { $m } plaats boven de hoofdcomputer
           *[other] { $n } plaats rechts en { $m } plaatsen boven de hoofdcomputer
        }
       *[other] { $m ->
            [one] { $n } plaatsen rechts en { $m } plaats boven de hoofdcomputer
           *[other] { $n } plaatsen rechts en { $m } plaatsen boven de hoofdcomputer
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } plaats links en { $m } plaats onder de hoofdcomputer
           *[other] { $n } plaats links en { $m } plaatsen onder de hoofdcomputer
        }
       *[other] { $m ->
            [one] { $n } plaatsen links en { $m } plaats onder de hoofdcomputer
           *[other] { $n } plaatsen links en { $m } plaatsen onder de hoofdcomputer
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } plaats links en { $m } plaats boven de hoofdcomputer
           *[other] { $n } plaats links en { $m } plaatsen boven de hoofdcomputer
        }
       *[other] { $m ->
            [one] { $n } plaatsen links en { $m } plaats boven de hoofdcomputer
           *[other] { $n } plaatsen links en { $m } plaatsen boven de hoofdcomputer
        }
    }
tile-position-right =
    { $n ->
        [1] direct rechts van de hoofdcomputer
       *[other] { $n } plaatsen rechts van de hoofdcomputer
    }
tile-position-left =
    { $n ->
        [1] direct links van de hoofdcomputer
       *[other] { $n } plaatsen links van de hoofdcomputer
    }
tile-position-below =
    { $n ->
        [1] direct onder de hoofdcomputer
       *[other] { $n } plaatsen onder de hoofdcomputer
    }
tile-position-above =
    { $n ->
        [1] direct boven de hoofdcomputer
       *[other] { $n } plaatsen boven de hoofdcomputer
    }

## Taking over as host

takeover-button = Zelf hoofdcomputer worden
takeover-in-progress = Overnemen…
takeover-failed-no-answer = Overnemen mislukt: de hoofdcomputer antwoordde niet
takeover-failed-denied = Overnemen mislukt: de hoofdcomputer weigerde
takeover-host-offline = De hoofdcomputer is offline. Verbreek eerst de verbinding en maak deze computer dan de hoofdcomputer
takeover-host-too-old = De hoofdcomputer draait een oudere versie van RoamKey die niet kan overdragen
takeover-busy = De hoofdcomputer draagt over aan een andere computer
follow-host-prompt = De hoofdcomputer heeft overgedragen aan “{ $name }”. Verbinden met die computer?

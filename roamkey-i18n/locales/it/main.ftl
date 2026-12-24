# Italian: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Usa come computer principale
home-hint = Il computer principale è quello con la tastiera e il mouse
home-status-waiting = In attesa di un computer principale…
home-no-network = Non connesso a una rete
home-discovering = Ricerca di computer nelle vicinanze…
home-found-count =
    { $n ->
        [one] Trovato { $n } computer
       *[other] Trovati { $n } computer
    }
home-found-awaiting =
    { $n ->
        [one] Trovato { $n } nuovo computer; trascinalo nella disposizione per aggiungerlo
       *[other] Trovati { $n } nuovi computer; trascinali nella disposizione per aggiungerli
    }
home-found-some-awaiting =
    { $m ->
        [one] Trovati { $n } nuovi computer, { $m } in attesa di essere aggiunto
       *[other] Trovati { $n } nuovi computer, { $m } in attesa di essere aggiunti
    }
home-none-new = Nessun nuovo computer nelle vicinanze
home-troubleshoot-title = Nessun altro computer trovato
home-troubleshoot-1 = Assicurati che siano sulla stessa rete di questo computer
home-troubleshoot-2 = Assicurati che RoamKey sia aperto su di essi
home-troubleshoot-3 = Puoi anche aggiungerne uno tramite indirizzo IP
home-discover-button = Cerca

## Host screen

host-pending-title = Computer in attesa di essere aggiunti
host-pending-admit = Aggiungi
host-pending-dismiss = Non aggiungere
host-pending-card-label = { $name }, in attesa di essere aggiunto. Trascinalo nella disposizione per aggiungerlo, oppure premi Invio per aprire il menu
host-pending-drag-hint = Rilascialo sulla disposizione qui sopra per aggiungerlo; rilascialo altrove per annullare
host-pending-drop-hint = Rilascia per aggiungerlo dove si trova il contorno tratteggiato
host-connected-count =
    { $n ->
        [one] { $n } connesso
       *[other] { $n } connessi
    }
host-stop = Lascia il ruolo di computer principale
host-badge = Computer principale
host-owner-line = { $name } · { $addr }
host-details = Dettagli…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Connesso al computer principale
controlled-hint = Tastiera, mouse, appunti e file sono condivisi
controlled-host-offline = Il computer principale è offline
controlled-disconnect = Disconnetti

## Choosing and joining a host

choose-host-prompt = Ci sono più computer principali nelle vicinanze. Scegline uno
choose-join = Unisciti
stranger-host-prompt = “{ $name }” vuole controllare questo computer. Preferisci unirti a quel computer?
stranger-host-decline = Non unirti
reconnect-host = Riconnettiti a “{ $name }”

## Settings

settings-open = Impostazioni
settings-ask-before-join = Chiedi prima di unirti a un computer principale
settings-ask-before-join-hint = Se attivo, questo computer ti chiede conferma prima che un computer principale possa controllarlo

## Main window and computer status

app-title = RoamKey
device-status-connected = Connesso
device-status-connecting = Connessione…
device-status-offline = Offline
device-status-disconnected = Disconnesso
device-status-waiting-confirm = In attesa che accetti
controlled-connecting = In attesa che il computer principale si connetta
controlled-approve-hint = Su “{ $name }”, trascina questo computer nella disposizione
device-status-waiting-approval = In attesa di aggiunta
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Trascina i computer per rispecchiare la loro disposizione reale sul tuo tavolo
arrange-step-left = Sposta a sinistra
arrange-step-right = Sposta a destra
arrange-step-up = Sposta in alto
arrange-step-down = Sposta in basso
arrange-identify = Identifica
arrange-remove = Rimuovi
arrange-no-room = Non c’è spazio su quel lato
arrange-fit = Adatta alla finestra
arrange-remove-title = Vuoi rimuovere “{ $name }”?
arrange-remove-explain = Tornerà alla sua schermata iniziale. Dopo aver fatto clic su “Cerca”, riapparirà e potrai trascinarlo nella disposizione per aggiungerlo di nuovo.
arrange-remove-cancel = Annulla
device-unreachable = Un computer intermedio è offline: questo non è raggiungibile ora

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, computer principale
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } posizione a destra e { $m } posizione più in basso rispetto al computer principale
           *[other] { $n } posizione a destra e { $m } posizioni più in basso rispetto al computer principale
        }
       *[other] { $m ->
            [one] { $n } posizioni a destra e { $m } posizione più in basso rispetto al computer principale
           *[other] { $n } posizioni a destra e { $m } posizioni più in basso rispetto al computer principale
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } posizione a destra e { $m } posizione più in alto rispetto al computer principale
           *[other] { $n } posizione a destra e { $m } posizioni più in alto rispetto al computer principale
        }
       *[other] { $m ->
            [one] { $n } posizioni a destra e { $m } posizione più in alto rispetto al computer principale
           *[other] { $n } posizioni a destra e { $m } posizioni più in alto rispetto al computer principale
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } posizione a sinistra e { $m } posizione più in basso rispetto al computer principale
           *[other] { $n } posizione a sinistra e { $m } posizioni più in basso rispetto al computer principale
        }
       *[other] { $m ->
            [one] { $n } posizioni a sinistra e { $m } posizione più in basso rispetto al computer principale
           *[other] { $n } posizioni a sinistra e { $m } posizioni più in basso rispetto al computer principale
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } posizione a sinistra e { $m } posizione più in alto rispetto al computer principale
           *[other] { $n } posizione a sinistra e { $m } posizioni più in alto rispetto al computer principale
        }
       *[other] { $m ->
            [one] { $n } posizioni a sinistra e { $m } posizione più in alto rispetto al computer principale
           *[other] { $n } posizioni a sinistra e { $m } posizioni più in alto rispetto al computer principale
        }
    }
tile-position-right =
    { $n ->
        [1] a destra del computer principale
       *[other] { $n } posizioni a destra del computer principale
    }
tile-position-left =
    { $n ->
        [1] a sinistra del computer principale
       *[other] { $n } posizioni a sinistra del computer principale
    }
tile-position-below =
    { $n ->
        [1] sotto il computer principale
       *[other] { $n } posizioni sotto il computer principale
    }
tile-position-above =
    { $n ->
        [1] sopra il computer principale
       *[other] { $n } posizioni sopra il computer principale
    }

## Taking over as host

takeover-button = Rendi questo il computer principale
takeover-in-progress = Subentro in corso…
takeover-failed-no-answer = Subentro non riuscito: il computer principale non ha risposto
takeover-failed-denied = Subentro non riuscito: il computer principale ha rifiutato
takeover-host-offline = Il computer principale è offline. Prima disconnettiti, poi rendi questo il computer principale
takeover-host-too-old = Il computer principale usa una versione di RoamKey più vecchia, che non può cedere il ruolo
takeover-busy = Il computer principale sta passando il ruolo a un altro computer
follow-host-prompt = Il computer principale ha passato il ruolo a “{ $name }”. Vuoi unirti?

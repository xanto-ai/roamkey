# French: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Devenir l’ordinateur principal
home-hint = L’ordinateur principal est celui qui a le clavier et la souris
home-status-waiting = En attente d’un ordinateur principal…
home-no-network = Non connecté à un réseau
home-discovering = Recherche d’ordinateurs à proximité…
home-found-count =
    { $n ->
        [one] { $n } ordinateur trouvé
       *[other] { $n } ordinateurs trouvés
    }
home-found-awaiting =
    { $n ->
        [one] { $n } nouvel ordinateur trouvé ; faites-le glisser dans la disposition pour l’ajouter
       *[other] { $n } nouveaux ordinateurs trouvés ; faites-les glisser dans la disposition pour les ajouter
    }
home-found-some-awaiting =
    { $m ->
        [one] { $n } nouveaux ordinateurs trouvés, dont { $m } en attente d’ajout
       *[other] { $n } nouveaux ordinateurs trouvés, dont { $m } en attente d’ajout
    }
home-none-new = Aucun nouvel ordinateur à proximité
home-troubleshoot-title = Aucun autre ordinateur trouvé
home-troubleshoot-1 = Vérifiez qu’ils sont sur le même réseau que cet ordinateur
home-troubleshoot-2 = Vérifiez que RoamKey est ouvert sur ces ordinateurs
home-troubleshoot-3 = Vous pouvez aussi en ajouter un par adresse IP
home-discover-button = Rechercher

## Host screen

host-pending-title = Ordinateurs en attente d’ajout
host-pending-admit = Ajouter
host-pending-dismiss = Ne pas ajouter
host-pending-card-label = { $name }, en attente d’ajout. Faites-le glisser dans la disposition pour l’ajouter, ou appuyez sur Entrée pour ouvrir le menu
host-pending-drag-hint = Déposez-le sur la disposition ci-dessus pour l’ajouter ; déposez-le ailleurs pour annuler
host-pending-drop-hint = Relâchez pour l’ajouter à l’emplacement du contour en pointillés
host-connected-count =
    { $n ->
        [one] { $n } connecté
       *[other] { $n } connectés
    }
host-stop = Ne plus être l’ordinateur principal
host-badge = Ordinateur principal
host-owner-line = { $name } · { $addr }
host-details = Détails…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Connecté à l’ordinateur principal
controlled-hint = Le clavier, la souris, le presse-papiers et les fichiers sont partagés
controlled-host-offline = L’ordinateur principal est hors ligne
controlled-disconnect = Déconnecter

## Choosing and joining a host

choose-host-prompt = Plusieurs ordinateurs principaux sont à proximité. Choisissez-en un
choose-join = Rejoindre
stranger-host-prompt = « { $name } » veut contrôler cet ordinateur. Le rejoindre à la place ?
stranger-host-decline = Ne pas rejoindre
reconnect-host = Se reconnecter à « { $name } »

## Settings

settings-open = Réglages
settings-ask-before-join = Demander avant de rejoindre un ordinateur principal
settings-ask-before-join-hint = Si activé, cet ordinateur vous demande votre accord avant qu’un ordinateur principal puisse le contrôler

## Main window and computer status

app-title = RoamKey
device-status-connected = Connecté
device-status-connecting = Connexion en cours…
device-status-offline = Hors ligne
device-status-disconnected = Déconnecté
device-status-waiting-confirm = En attente de son accord
controlled-connecting = En attente de la connexion de l’ordinateur principal
controlled-approve-hint = Sur « { $name } », faites glisser cet ordinateur dans la disposition
device-status-waiting-approval = En attente d’ajout
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Faites glisser les ordinateurs pour reproduire leur disposition réelle sur votre table
arrange-step-left = Déplacer vers la gauche
arrange-step-right = Déplacer vers la droite
arrange-step-up = Déplacer vers le haut
arrange-step-down = Déplacer vers le bas
arrange-identify = Identifier
arrange-remove = Supprimer
arrange-no-room = Il n’y a pas de place de ce côté
arrange-fit = Adapter à la fenêtre
arrange-remove-title = Supprimer « { $name } » ?
arrange-remove-explain = Il revient à son écran d’accueil. Après un clic sur « Rechercher », il réapparaît et vous pouvez le faire glisser dans la disposition pour l’ajouter de nouveau.
arrange-remove-cancel = Annuler
device-unreachable = Un ordinateur intermédiaire est hors ligne : celui-ci est injoignable

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, ordinateur principal
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } place à droite et { $m } place au-dessous de l’ordinateur principal
           *[other] { $n } place à droite et { $m } places au-dessous de l’ordinateur principal
        }
       *[other] { $m ->
            [one] { $n } places à droite et { $m } place au-dessous de l’ordinateur principal
           *[other] { $n } places à droite et { $m } places au-dessous de l’ordinateur principal
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } place à droite et { $m } place au-dessus de l’ordinateur principal
           *[other] { $n } place à droite et { $m } places au-dessus de l’ordinateur principal
        }
       *[other] { $m ->
            [one] { $n } places à droite et { $m } place au-dessus de l’ordinateur principal
           *[other] { $n } places à droite et { $m } places au-dessus de l’ordinateur principal
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } place à gauche et { $m } place au-dessous de l’ordinateur principal
           *[other] { $n } place à gauche et { $m } places au-dessous de l’ordinateur principal
        }
       *[other] { $m ->
            [one] { $n } places à gauche et { $m } place au-dessous de l’ordinateur principal
           *[other] { $n } places à gauche et { $m } places au-dessous de l’ordinateur principal
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } place à gauche et { $m } place au-dessus de l’ordinateur principal
           *[other] { $n } place à gauche et { $m } places au-dessus de l’ordinateur principal
        }
       *[other] { $m ->
            [one] { $n } places à gauche et { $m } place au-dessus de l’ordinateur principal
           *[other] { $n } places à gauche et { $m } places au-dessus de l’ordinateur principal
        }
    }
tile-position-right =
    { $n ->
        [1] à droite de l’ordinateur principal
        [one] { $n } place à droite de l’ordinateur principal
       *[other] { $n } places à droite de l’ordinateur principal
    }
tile-position-left =
    { $n ->
        [1] à gauche de l’ordinateur principal
        [one] { $n } place à gauche de l’ordinateur principal
       *[other] { $n } places à gauche de l’ordinateur principal
    }
tile-position-below =
    { $n ->
        [1] sous l’ordinateur principal
        [one] { $n } place sous l’ordinateur principal
       *[other] { $n } places sous l’ordinateur principal
    }
tile-position-above =
    { $n ->
        [1] au-dessus de l’ordinateur principal
        [one] { $n } place au-dessus de l’ordinateur principal
       *[other] { $n } places au-dessus de l’ordinateur principal
    }

## Taking over as host

takeover-button = Prendre le rôle d’ordinateur principal
takeover-in-progress = Prise de relais en cours…
takeover-failed-no-answer = Impossible de prendre le relais : l’ordinateur principal n’a pas répondu
takeover-failed-denied = Impossible de prendre le relais : l’ordinateur principal a refusé
takeover-host-offline = L’ordinateur principal est hors ligne. Déconnectez-vous d’abord, puis faites de cet ordinateur le principal
takeover-host-too-old = RoamKey est trop ancien sur l’ordinateur principal pour céder son rôle
takeover-busy = L’ordinateur principal passe la main à un autre ordinateur
follow-host-prompt = L’ordinateur principal a passé la main à « { $name } ». Le rejoindre ?

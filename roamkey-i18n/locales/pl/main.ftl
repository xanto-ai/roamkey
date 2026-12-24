# Polish: main window, arrangement canvas, choosing and joining a host.

## Home screen
home-make-host = Ustaw jako komputer główny
home-hint = Komputer główny to ten, do którego podłączono klawiaturę i mysz
home-status-waiting = Oczekiwanie na komputer główny…
home-no-network = Brak połączenia z siecią
home-discovering = Szukanie komputerów w pobliżu…
home-found-count =
    { $n ->
        [one] Znaleziono { $n } komputer
        [few] Znaleziono { $n } komputery
       *[many] Znaleziono { $n } komputerów
    }
home-found-awaiting =
    { $n ->
        [one] Znaleziono { $n } nowy komputer; przeciągnij go do układu, aby go dodać
        [few] Znaleziono { $n } nowe komputery; przeciągnij je do układu, aby je dodać
       *[many] Znaleziono { $n } nowych komputerów; przeciągnij je do układu, aby je dodać
    }
home-found-some-awaiting =
    { $n ->
        [one] { $m ->
            [one] Znaleziono { $n } nowy komputer, z czego { $m } czeka na dodanie
            [few] Znaleziono { $n } nowy komputer, z czego { $m } czekają na dodanie
           *[many] Znaleziono { $n } nowy komputer, z czego { $m } czeka na dodanie
        }
        [few] { $m ->
            [one] Znaleziono { $n } nowe komputery, z czego { $m } czeka na dodanie
            [few] Znaleziono { $n } nowe komputery, z czego { $m } czekają na dodanie
           *[many] Znaleziono { $n } nowe komputery, z czego { $m } czeka na dodanie
        }
       *[many] { $m ->
            [one] Znaleziono { $n } nowych komputerów, z czego { $m } czeka na dodanie
            [few] Znaleziono { $n } nowych komputerów, z czego { $m } czekają na dodanie
           *[many] Znaleziono { $n } nowych komputerów, z czego { $m } czeka na dodanie
        }
    }
home-none-new = Brak nowych komputerów w pobliżu
home-troubleshoot-title = Nie znaleziono innych komputerów
home-troubleshoot-1 = Sprawdź, czy są w tej samej sieci co ten komputer
home-troubleshoot-2 = Sprawdź, czy jest na nich otwarta aplikacja RoamKey
home-troubleshoot-3 = Możesz też dodać komputer, podając jego adres IP
home-discover-button = Wyszukaj

## Host screen
host-pending-title = Komputery czekające na dodanie
host-pending-admit = Dodaj
host-pending-dismiss = Nie dodawaj
host-pending-card-label = { $name }, czeka na dodanie. Przeciągnij go do układu, aby go dodać, lub naciśnij Enter, aby otworzyć menu
host-pending-drag-hint = Upuść go na układzie powyżej, aby go dodać; upuszczenie gdzie indziej anuluje
host-pending-drop-hint = Puść, aby dodać go w miejscu zaznaczonym linią przerywaną
host-connected-count =
    { $n ->
        [one] Połączono z { $n } komputerem
        [few] Połączono z { $n } komputerami
       *[many] Połączono z { $n } komputerami
    }
host-stop = Przestań używać jako komputera głównego
host-badge = Komputer główny
host-owner-line = { $name } · { $addr }
host-details = Szczegóły…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen
controlled-status = Połączono z komputerem głównym
controlled-hint = Klawiatura, mysz, schowek i pliki są współdzielone
controlled-host-offline = Komputer główny jest offline
controlled-disconnect = Rozłącz

## Choosing and joining a host
choose-host-prompt = W pobliżu jest kilka komputerów głównych. Wybierz jeden
choose-join = Dołącz
stranger-host-prompt = Komputer „{ $name }” chce sterować tym komputerem. Dołączyć do niego zamiast do dotychczasowego?
stranger-host-decline = Nie dołączaj
reconnect-host = Połącz ponownie z komputerem „{ $name }”

## Settings
settings-open = Ustawienia
settings-ask-before-join = Pytaj przed dołączeniem do komputera głównego
settings-ask-before-join-hint = Gdy ta opcja jest włączona, ten komputer zapyta Cię, zanim komputer główny będzie mógł nim sterować

## Main window and computer status
app-title = RoamKey
device-status-connected = Połączono
device-status-connecting = Łączenie…
device-status-offline = Offline
device-status-disconnected = Rozłączono
device-status-waiting-confirm = Trzeba potwierdzić na nim
controlled-connecting = Oczekiwanie na połączenie z komputerem głównym
controlled-approve-hint = Na komputerze „{ $name }” przeciągnij ten komputer do układu
device-status-waiting-approval = Czeka na dodanie
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas
arrange-hint = Przeciągnij komputery, aby ułożyć je tak, jak stoją na biurku
arrange-step-left = Przesuń w lewo
arrange-step-right = Przesuń w prawo
arrange-step-up = Przesuń w górę
arrange-step-down = Przesuń w dół
arrange-identify = Identyfikuj
arrange-remove = Usuń
arrange-no-room = Po tej stronie nie ma miejsca
arrange-fit = Dopasuj do okna
arrange-remove-title = Usunąć komputer „{ $name }”?
arrange-remove-explain = Wróci on do swojego ekranu początkowego. Gdy klikniesz „Wyszukaj”, pojawi się ponownie i będzie można przeciągnąć go do układu, aby dodać go z powrotem.
arrange-remove-cancel = Anuluj
device-unreachable = Teraz nieosiągalny: komputer na drodze do niego jest offline

## Canvas tiles, for screen readers
tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, komputer główny
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } miejsce w prawo i { $m } miejsce w dół od komputera głównego
            [few] { $n } miejsce w prawo i { $m } miejsca w dół od komputera głównego
           *[many] { $n } miejsce w prawo i { $m } miejsc w dół od komputera głównego
        }
        [few] { $m ->
            [one] { $n } miejsca w prawo i { $m } miejsce w dół od komputera głównego
            [few] { $n } miejsca w prawo i { $m } miejsca w dół od komputera głównego
           *[many] { $n } miejsca w prawo i { $m } miejsc w dół od komputera głównego
        }
       *[many] { $m ->
            [one] { $n } miejsc w prawo i { $m } miejsce w dół od komputera głównego
            [few] { $n } miejsc w prawo i { $m } miejsca w dół od komputera głównego
           *[many] { $n } miejsc w prawo i { $m } miejsc w dół od komputera głównego
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } miejsce w prawo i { $m } miejsce w górę od komputera głównego
            [few] { $n } miejsce w prawo i { $m } miejsca w górę od komputera głównego
           *[many] { $n } miejsce w prawo i { $m } miejsc w górę od komputera głównego
        }
        [few] { $m ->
            [one] { $n } miejsca w prawo i { $m } miejsce w górę od komputera głównego
            [few] { $n } miejsca w prawo i { $m } miejsca w górę od komputera głównego
           *[many] { $n } miejsca w prawo i { $m } miejsc w górę od komputera głównego
        }
       *[many] { $m ->
            [one] { $n } miejsc w prawo i { $m } miejsce w górę od komputera głównego
            [few] { $n } miejsc w prawo i { $m } miejsca w górę od komputera głównego
           *[many] { $n } miejsc w prawo i { $m } miejsc w górę od komputera głównego
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } miejsce w lewo i { $m } miejsce w dół od komputera głównego
            [few] { $n } miejsce w lewo i { $m } miejsca w dół od komputera głównego
           *[many] { $n } miejsce w lewo i { $m } miejsc w dół od komputera głównego
        }
        [few] { $m ->
            [one] { $n } miejsca w lewo i { $m } miejsce w dół od komputera głównego
            [few] { $n } miejsca w lewo i { $m } miejsca w dół od komputera głównego
           *[many] { $n } miejsca w lewo i { $m } miejsc w dół od komputera głównego
        }
       *[many] { $m ->
            [one] { $n } miejsc w lewo i { $m } miejsce w dół od komputera głównego
            [few] { $n } miejsc w lewo i { $m } miejsca w dół od komputera głównego
           *[many] { $n } miejsc w lewo i { $m } miejsc w dół od komputera głównego
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } miejsce w lewo i { $m } miejsce w górę od komputera głównego
            [few] { $n } miejsce w lewo i { $m } miejsca w górę od komputera głównego
           *[many] { $n } miejsce w lewo i { $m } miejsc w górę od komputera głównego
        }
        [few] { $m ->
            [one] { $n } miejsca w lewo i { $m } miejsce w górę od komputera głównego
            [few] { $n } miejsca w lewo i { $m } miejsca w górę od komputera głównego
           *[many] { $n } miejsca w lewo i { $m } miejsc w górę od komputera głównego
        }
       *[many] { $m ->
            [one] { $n } miejsc w lewo i { $m } miejsce w górę od komputera głównego
            [few] { $n } miejsc w lewo i { $m } miejsca w górę od komputera głównego
           *[many] { $n } miejsc w lewo i { $m } miejsc w górę od komputera głównego
        }
    }
tile-position-right =
    { $n ->
        [1] na prawo od komputera głównego
        [few] { $n } miejsca w prawo od komputera głównego
       *[many] { $n } miejsc w prawo od komputera głównego
    }
tile-position-left =
    { $n ->
        [1] na lewo od komputera głównego
        [few] { $n } miejsca w lewo od komputera głównego
       *[many] { $n } miejsc w lewo od komputera głównego
    }
tile-position-below =
    { $n ->
        [1] poniżej komputera głównego
        [few] { $n } miejsca w dół od komputera głównego
       *[many] { $n } miejsc w dół od komputera głównego
    }
tile-position-above =
    { $n ->
        [1] powyżej komputera głównego
        [few] { $n } miejsca w górę od komputera głównego
       *[many] { $n } miejsc w górę od komputera głównego
    }

## Taking over as host
takeover-button = Ustaw ten komputer jako główny
takeover-in-progress = Przejmowanie roli komputera głównego…
takeover-failed-no-answer = Nie udało się przejąć roli: komputer główny nie odpowiedział
takeover-failed-denied = Nie udało się przejąć roli: komputer główny odmówił
takeover-host-offline = Komputer główny jest offline. Najpierw się rozłącz, a potem ustaw ten komputer jako główny
takeover-host-too-old = Na komputerze głównym działa starsza wersja RoamKey, która nie potrafi przekazać roli
takeover-busy = Komputer główny przekazuje rolę innemu komputerowi
follow-host-prompt = Komputer główny przekazał rolę komputerowi „{ $name }”. Dołączyć do niego?

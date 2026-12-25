# Polish: system notifications sent by the background service.

## While files arrive
notify-receiving =
    { $count ->
        [0] Odbieranie plików z komputera „{ $name }”…
        [1] Odbieranie „{ $what }” z komputera „{ $name }”…
        [few] Odbieranie { $count } plików z komputera „{ $name }”…
       *[many] Odbieranie { $count } plików z komputera „{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Odbieranie plików z innego komputera…
        [1] Odbieranie „{ $what }” z innego komputera…
        [few] Odbieranie { $count } plików z innego komputera…
       *[many] Odbieranie { $count } plików z innego komputera…
    }
notify-receiving-sized =
    { $count ->
        [0] Odbieranie plików z komputera „{ $name }” ({ $size })…
        [1] Odbieranie „{ $what }” z komputera „{ $name }” ({ $size })…
        [few] Odbieranie { $count } plików z komputera „{ $name }” ({ $size })…
       *[many] Odbieranie { $count } plików z komputera „{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Odbieranie plików z innego komputera ({ $size })…
        [1] Odbieranie „{ $what }” z innego komputera ({ $size })…
        [few] Odbieranie { $count } plików z innego komputera ({ $size })…
       *[many] Odbieranie { $count } plików z innego komputera ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Pliki są gotowe. Naciśnij ponownie skrót wklejania, aby je wkleić
        [1] Gotowe do wklejenia: „{ $what }”. Naciśnij ponownie skrót wklejania
        [few] Gotowe do wklejenia: { $count } pliki. Naciśnij ponownie skrót wklejania
       *[many] Gotowe do wklejenia: { $count } plików. Naciśnij ponownie skrót wklejania
    }

## Files that did not arrive
notify-failed-connection-lost =
    { $count ->
        [0] Nie odebrano plików: utracono połączenie z komputerem „{ $name }”
        [1] Nie odebrano „{ $what }”: utracono połączenie z komputerem „{ $name }”
        [few] Nie odebrano { $count } plików: utracono połączenie z komputerem „{ $name }”
       *[many] Nie odebrano { $count } plików: utracono połączenie z komputerem „{ $name }”
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Nie odebrano plików: utracono połączenie z innym komputerem
        [1] Nie odebrano „{ $what }”: utracono połączenie z innym komputerem
        [few] Nie odebrano { $count } plików: utracono połączenie z innym komputerem
       *[many] Nie odebrano { $count } plików: utracono połączenie z innym komputerem
    }
notify-failed-no-space =
    { $count ->
        [0] Nie odebrano plików: na tym komputerze brakuje miejsca
        [1] Nie odebrano „{ $what }”: na tym komputerze brakuje miejsca
        [few] Nie odebrano { $count } plików: na tym komputerze brakuje miejsca
       *[many] Nie odebrano { $count } plików: na tym komputerze brakuje miejsca
    }
notify-failed-not-writable = Nie można upuścić plików w tym folderze: brak uprawnień do zapisu
notify-failed-path-too-long =
    { $count ->
        [0] Nie odebrano plików: ścieżka docelowa jest zbyt długa
        [1] Nie odebrano „{ $what }”: ścieżka docelowa jest zbyt długa
        [few] Nie odebrano { $count } plików: ścieżka docelowa jest zbyt długa
       *[many] Nie odebrano { $count } plików: ścieżka docelowa jest zbyt długa
    }
notify-failed-contains-link =
    { $count ->
        [0] Nie przesłano plików: zawierają dowiązania symboliczne, których nie można przesłać przez przeciąganie. Użyj kopiowania i wklejania
        [1] Nie przesłano „{ $what }”: zawiera dowiązania symboliczne, których nie można przesłać przez przeciąganie. Użyj kopiowania i wklejania
        [few] Nie przesłano { $count } plików: zawierają dowiązania symboliczne, których nie można przesłać przez przeciąganie. Użyj kopiowania i wklejania
       *[many] Nie przesłano { $count } plików: zawierają dowiązania symboliczne, których nie można przesłać przez przeciąganie. Użyj kopiowania i wklejania
    }
notify-failed-return-lost =
    { $count ->
        [0] Nie odebrano plików podczas przeciągania z powrotem na ten komputer. Przeciągnij ponownie albo użyj kopiowania i wklejania
        [1] Nie odebrano „{ $what }” podczas przeciągania z powrotem na ten komputer. Przeciągnij ponownie albo użyj kopiowania i wklejania
        [few] Nie odebrano { $count } plików podczas przeciągania z powrotem na ten komputer. Przeciągnij ponownie albo użyj kopiowania i wklejania
       *[many] Nie odebrano { $count } plików podczas przeciągania z powrotem na ten komputer. Przeciągnij ponownie albo użyj kopiowania i wklejania
    }
notify-failed-not-sent =
    { $count ->
        [0] Nie wysłano plików do komputera „{ $name }”: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
        [1] Nie wysłano „{ $what }” do komputera „{ $name }”: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
        [few] Nie wysłano { $count } plików do komputera „{ $name }”: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
       *[many] Nie wysłano { $count } plików do komputera „{ $name }”: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Nie wysłano plików do innego komputera: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
        [1] Nie wysłano „{ $what }” do innego komputera: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
        [few] Nie wysłano { $count } plików do innego komputera: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
       *[many] Nie wysłano { $count } plików do innego komputera: nie jest on połączony albo wysyłanie do niego plików jest wyłączone
    }
notify-send-failed =
    { $count ->
        [0] Nie wysłano plików: jednego z plików nie udało się odczytać albo zmienił się podczas wysyłania
        [1] Nie wysłano „{ $what }”: pliku nie udało się odczytać albo zmienił się podczas wysyłania
        [few] Nie wysłano { $count } plików: jednego z plików nie udało się odczytać albo zmienił się podczas wysyłania
       *[many] Nie wysłano { $count } plików: jednego z plików nie udało się odczytać albo zmienił się podczas wysyłania
    }
notify-failed-other =
    { $count ->
        [0] Nie odebrano plików: szczegóły znajdziesz w dzienniku RoamKey
        [1] Nie odebrano „{ $what }”: szczegóły znajdziesz w dzienniku RoamKey
        [few] Nie odebrano { $count } plików: szczegóły znajdziesz w dzienniku RoamKey
       *[many] Nie odebrano { $count } plików: szczegóły znajdziesz w dzienniku RoamKey
    }

## Files dropped on an app that did not take them; they are kept
notify-failed-cannot-drop = Tutaj nie można upuścić plików. Pliki zapisano w folderze odebranych plików
notify-failed-moved-away = Kursor opuścił miejsce upuszczenia, więc niczego nie umieszczono w aplikacji. Pliki zapisano w folderze odebranych plików
notify-failed-input-changed = Podczas przesyłania nastąpiło kliknięcie, naciśnięcie klawisza lub zmiana okna, więc niczego nie umieszczono w aplikacji. Pliki zapisano w folderze odebranych plików
notify-failed-not-accepted = Aplikacja nie potwierdziła odebrania plików. Zapisano je w folderze odebranych plików. Sprawdź aplikację i w razie potrzeby przeciągnij je do niej ponownie
notify-failed-elevated = To okno działa z uprawnieniami administratora i nie można w nim upuszczać plików. Pliki zapisano w folderze odebranych plików
notify-failed-folder-gone = Pierwotny folder już nie istnieje, więc niczego w nim nie umieszczono. Pliki zapisano w folderze odebranych plików
notify-failed-not-placed = Nie udało się umieścić plików w pierwotnym folderze. Zapisano je w folderze odebranych plików
notify-failed-no-room = Na dysku z tym folderem brakuje miejsca, więc nie udało się umieścić w nim plików. Zapisano je w folderze odebranych plików

## The transfer window (macOS)
notify-window-waiting = Oczekiwanie na wysłanie z drugiego komputera…
notify-window-received = Odebrano: { $done }
notify-window-received-of = Odebrano: { $done } z { $total }
notify-window-placing = Umieszczanie w folderze „{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] Pliki umieszczono w folderze „{ $folder }”
        [1] „{ $what }” umieszczono w folderze „{ $folder }”
        [few] Umieszczono { $count } pliki w folderze „{ $folder }”
       *[many] Umieszczono { $count } plików w folderze „{ $folder }”
    }
notify-window-done-app =
    { $count ->
        [0] Pliki umieszczono w aplikacji
        [1] „{ $what }” umieszczono w aplikacji
        [few] Umieszczono { $count } pliki w aplikacji
       *[many] Umieszczono { $count } plików w aplikacji
    }
notify-window-pasted =
    { $count ->
        [0] Pliki odebrano i wklejono
        [1] „{ $what }” odebrano i wklejono
        [few] Odebrano i wklejono { $count } pliki
       *[many] Odebrano i wklejono { $count } plików
    }
notify-window-cancelled =
    { $count ->
        [0] Anulowano odbieranie plików
        [1] Anulowano odbieranie „{ $what }”
        [few] Anulowano odbieranie { $count } plików
       *[many] Anulowano odbieranie { $count } plików
    }
notify-window-cancel = Anuluj
notify-window-reveal = Pokaż w Finderze
notify-window-close = Zamknij

## Links that were left out
notify-links-skipped =
    { $count ->
        [one] Nie przesłano { $count } dowiązania (dowiązań symbolicznych nie można przesłać do systemu Windows)
        [few] Nie przesłano { $count } dowiązań (dowiązań symbolicznych nie można przesłać do systemu Windows)
       *[many] Nie przesłano { $count } dowiązań (dowiązań symbolicznych nie można przesłać do systemu Windows)
    }
notify-links-skipped-rest =
    { $count ->
        [one] Nie przesłano { $count } dowiązania (dowiązań symbolicznych nie można przesłać do systemu Windows); pozostałe pliki odebrano
        [few] Nie przesłano { $count } dowiązań (dowiązań symbolicznych nie można przesłać do systemu Windows); pozostałe pliki odebrano
       *[many] Nie przesłano { $count } dowiązań (dowiązań symbolicznych nie można przesłać do systemu Windows); pozostałe pliki odebrano
    }
notify-links-not-sent =
    { $count ->
        [one] Nie wysłano { $count } dowiązania (dowiązań symbolicznych i połączeń katalogów nie można wysłać do innych komputerów)
        [few] Nie wysłano { $count } dowiązań (dowiązań symbolicznych i połączeń katalogów nie można wysłać do innych komputerów)
       *[many] Nie wysłano { $count } dowiązań (dowiązań symbolicznych i połączeń katalogów nie można wysłać do innych komputerów)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] Nie wysłano { $count } dowiązania (dowiązań symbolicznych i połączeń katalogów nie można wysłać do innych komputerów); pozostałe pliki wysłano
        [few] Nie wysłano { $count } dowiązań (dowiązań symbolicznych i połączeń katalogów nie można wysłać do innych komputerów); pozostałe pliki wysłano
       *[many] Nie wysłano { $count } dowiązań (dowiązań symbolicznych i połączeń katalogów nie można wysłać do innych komputerów); pozostałe pliki wysłano
    }

## Files that were renamed
notify-renamed-head =
    { $count ->
        [one] Zmieniono { $count } nazwę niedozwoloną na tym komputerze:
        [few] Zmieniono { $count } nazwy niedozwolone na tym komputerze:
       *[many] Zmieniono { $count } nazw niedozwolonych na tym komputerze:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] i jeszcze { $count } plik; pełna lista: dziennik RoamKey
        [few] i jeszcze { $count } pliki; pełna lista: dziennik RoamKey
       *[many] i jeszcze { $count } plików; pełna lista: dziennik RoamKey
    }
notify-renamed-more-short =
    { $count ->
        [one] i jeszcze { $count } plik
        [few] i jeszcze { $count } pliki
       *[many] i jeszcze { $count } plików
    }

## Long text
notify-text-too-long = Ten tekst jest za długi, aby skopiować go na pozostałe komputery ({ $size }, limit to { $limit }). Zapisz go jako plik i skopiuj plik.
notify-text-peer-outdated = Komputer „{ $name }” potrzebuje nowszej wersji RoamKey, aby odbierać długie teksty. Krótkie teksty nadal działają.
notify-text-peer-outdated-no-name = Drugi komputer potrzebuje nowszej wersji RoamKey, aby odbierać długie teksty. Krótkie teksty nadal działają.
notify-text-failed = Długi tekst skopiowany na komputerze „{ $name }” nie dotarł. Skopiuj go ponownie.
notify-text-failed-no-name = Długi tekst skopiowany na innym komputerze nie dotarł. Skopiuj go ponownie.
notify-text-receiving = Odbieranie długiego tekstu z komputera „{ $name }” ({ $size })…
notify-text-receiving-no-name = Odbieranie długiego tekstu z innego komputera ({ $size })…
notify-text-ready = Długi tekst dotarł. Możesz go teraz wkleić.

## Other
notify-peer-unsupported = Komputer „{ $name }” nie obsługuje jeszcze przesyłania plików. Klawiatura, mysz i schowek tekstowy nadal działają.
notify-peer-unsupported-no-name = Drugi komputer nie obsługuje jeszcze przesyłania plików. Klawiatura, mysz i schowek tekstowy nadal działają.
notify-unnamed-files = Plik

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } naciśnięcie klawisza nie dotarło do komputera „{ $name }”. Sprawdź wpisany tam tekst.
        [few] { $count } naciśnięcia klawiszy nie dotarły do komputera „{ $name }”. Sprawdź wpisany tam tekst.
       *[many] { $count } naciśnięć klawiszy nie dotarło do komputera „{ $name }”. Sprawdź wpisany tam tekst.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } naciśnięcie klawisza nie dotarło do drugiego komputera. Sprawdź wpisany tam tekst.
        [few] { $count } naciśnięcia klawiszy nie dotarły do drugiego komputera. Sprawdź wpisany tam tekst.
       *[many] { $count } naciśnięć klawiszy nie dotarło do drugiego komputera. Sprawdź wpisany tam tekst.
    }

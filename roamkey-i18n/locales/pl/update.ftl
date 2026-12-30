# Polish: new versions of RoamKey.

## Card in the main window: titles
update-available = Dostępna jest nowa wersja: RoamKey { $version }
update-behind = Niektóre komputery mają starszą wersję
update-preparing = Przygotowywanie RoamKey { $version }…
update-waiting-files = Oczekiwanie na przesłanie plików
update-blocked-one = Komputer „{ $name }” nie jest gotowy
update-blocked-here = Ten komputer nie jest gotowy
update-blocked-some =
    { $n ->
        [one] { $n } komputer nie jest gotowy
        [few] { $n } komputery nie są gotowe
       *[many] { $n } komputerów nie jest gotowych
    }
update-countdown =
    { $n ->
        [one] Instalacja za { $n } sekundę
        [few] Instalacja za { $n } sekundy
       *[many] Instalacja za { $n } sekund
    }
update-installing = Instalowanie RoamKey { $version }…
update-done = Zaktualizowano do RoamKey { $version }
update-one-more-step = Zaktualizowano, został jeszcze jeden krok
update-not-all = Niektórych komputerów nie zaktualizowano
update-not-done = Aktualizacja się nie udała

## Card in the main window: explanations below the title
update-this-has = Ten komputer ma wersję { $version }
update-this-is-new = Ten komputer ma już wersję { $version }
update-count = Do aktualizacji: { $n } z { $m } komputerów
update-on-host = Zaktualizuj z komputera głównego „{ $name }”
update-by-hand = Instalator dla komputerów aktualizowanych ręcznie znajdziesz, klikając „Strona pobierania”
update-keep-working = Możesz pracować dalej. Instalacja zacznie się, gdy wszystko będzie gotowe
update-keep-working-all = Możesz pracować dalej. Instalacja zacznie się dopiero, gdy wszystkie komputery będą gotowe
update-files-moving = Aktualizacja ruszy dalej, gdy dotrą wszystkie pliki
update-nothing-installed = Nic jeszcze nie zainstalowano
update-will-reopen = RoamKey sam się zamknie i otworzy ponownie; klawiatura i mysz na chwilę przestaną działać
update-started-by = Rozpoczęto na komputerze głównym „{ $name }”
update-all-done =
    { $n ->
        [2] Oba komputery mają najnowszą wersję
        [one] { $n } komputer ma najnowszą wersję
        [few] Wszystkie { $n } komputery mają najnowszą wersję
       *[many] Wszystkie { $n } komputerów ma najnowszą wersję
    }

## Card in the main window: list of computers
update-this-computer = Ten komputer
update-plan-update = Zostanie zaktualizowany
update-plan-current = Ma już nową wersję
update-plan-offline = Offline, tym razem bez aktualizacji
update-plan-too-old = Zbyt stara wersja, aby zaktualizować się sama; zaktualizuj ręcznie
update-plan-platform = W tym systemie zaktualizuj ręcznie; instrukcję znajdziesz, klikając „Strona pobierania”
update-plan-disk-image = Najpierw przenieś RoamKey do folderu „Aplikacje”, a potem otwórz go stamtąd
update-plan-not-writable = Nie można zastąpić RoamKey w obecnym miejscu; zaktualizuj ręcznie
update-plan-not-installed = Nie zainstalowano za pomocą instalatora; zaktualizuj ręcznie
update-plan-there = Zaktualizuj na tamtym komputerze
update-stage-idle = Oczekuje
update-stage-downloading = Pobieranie, { $n }%
update-stage-checking = Sprawdzanie pobranego pliku
update-stage-ready = Gotowy
update-stage-installing = Instalowanie
update-stage-done = Zaktualizowany
update-rolled-back = Nie zaktualizowano; przywrócono starą wersję
update-needs-permission = Zaktualizowano, ale klawiatura i mysz jeszcze nie działają. Na tamtym komputerze wykonaj kroki pokazane przez RoamKey, aby ponownie na to zezwolić
update-needs-permission-here = Zaktualizowano, ale klawiatura i mysz jeszcze nie działają. Wykonaj kroki pokazane przez RoamKey, aby ponownie na to zezwolić

## Why something did not work
update-error-no-info = GitHub, Gitee i roamkey.ai nie odpowiadają. Sprawdź połączenie z internetem
update-error-bad-info = Otrzymane informacje o nowych wersjach nie są wiarygodne, więc ich nie użyto. Spróbuj ponownie później
update-error-not-offered = Tę wersję wycofano i nie można jej już zainstalować
update-error-download = Nie udało się dokończyć pobierania. Sprawdź połączenie z internetem
update-error-corrupt = Pobrano niewłaściwy plik, więc go nie zainstalowano
update-error-publisher = Pobrana aplikacja nie pochodzi od twórców RoamKey, więc jej nie zainstalowano
update-error-no-space = Za mało wolnego miejsca
update-error-not-writable = Brak uprawnień do zastąpienia RoamKey; zaktualizuj ręcznie
update-error-system-too-old = System operacyjny jest za stary dla tej wersji
update-error-install = Nie udało się zainstalować; nadal używana jest stara wersja
update-error-did-not-start = Nowa wersja się nie otworzyła, więc przywrócono starą
update-error-busy = Trwa już inna aktualizacja
update-error-interrupted = W trakcie aktualizacji zamknięto RoamKey lub wyłączono komputer
update-error-offline = Komputer przeszedł w tryb offline
update-error-missing = Po aktualizacji nie połączył się ponownie. Sprawdź, czy jest włączony i czy RoamKey jest otwarty
update-error-other = Wystąpił nieoczekiwany problem. Spróbuj ponownie

## Card in the main window: buttons
update-start = Zaktualizuj
update-start-all = Zaktualizuj wszystkie
update-skip = Pomiń tę wersję
update-whats-new = Co nowego
update-details = Szczegóły
update-less = Pokaż mniej
update-page = Strona pobierania
update-retry = Spróbuj ponownie
update-without-failed = Najpierw zaktualizuj pozostałe
update-cancel = Anuluj
update-dismiss = Rozumiem

## Settings window, "About" group
update-auto-title = Automatycznie sprawdzaj, czy są nowe wersje
update-auto-hint = Raz dziennie łączy się z serwisami GitHub, Gitee i roamkey.ai. Żadne informacje o Tobie nie są wysyłane.
update-check-title = Nowa wersja
update-check-button = Sprawdź teraz
update-view = Pokaż
update-check-never = Jeszcze nie sprawdzano
update-checking = Sprawdzanie…
update-up-to-date = Masz najnowszą wersję
update-check-failed = Nie udało się sprawdzić, czy jest nowa wersja

## System notifications, once per version while the window is closed
update-notify-available = Dostępna jest nowa wersja: RoamKey { $version }. Otwórz RoamKey, aby zaktualizować.
update-notify-on-host = Dostępna jest nowa wersja: RoamKey { $version }. Zaktualizuj z komputera głównego „{ $name }”.

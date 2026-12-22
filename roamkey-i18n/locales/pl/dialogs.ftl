# Polish: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)
perm-title = Konfiguracja RoamKey
perm-accessibility-title = Dostępność
perm-accessibility-hint = Pozwala RoamKey przesuwać wskaźnik i pisać na tym Macu, gdy sterujesz nim z innego komputera.
perm-open-settings = Otwórz ustawienia
perm-input-monitoring-title = Monitorowanie wprowadzania
perm-input-monitoring-hint = Pozwala RoamKey śledzić klawiaturę i mysz tego Maca, aby można było przechodzić z nimi na inne Twoje komputery.
perm-restart-explain = Uprawnienie „Dostępność” jest włączone, a to wystarczy do działania RoamKey. Uruchom ponownie RoamKey, aby zacząć z niego korzystać; uprawnienie „Monitorowanie wprowadzania” możesz włączyć później.
perm-restart = Uruchom ponownie RoamKey
perm-headline-missing =
    { $n ->
        [one] RoamKey potrzebuje jeszcze { $n } uprawnienia
        [few] RoamKey potrzebuje jeszcze { $n } uprawnień
       *[many] RoamKey potrzebuje jeszcze { $n } uprawnień
    }
perm-summary-waiting = W systemie macOS tylko Ty możesz je włączyć. Przy każdej pozycji, która nie jest jeszcze dozwolona, kliknij „Otwórz ustawienia” i włącz RoamKey.
perm-footer-waiting = To okno odświeża się samo. Gdy wszystko będzie dozwolone, RoamKey samodzielnie uruchomi się ponownie.
perm-headline-all-allowed = Wszystko jest dozwolone
perm-summary-checking = Ponowne sprawdzanie…
perm-headline-all-set = Wszystko gotowe
perm-summary-relaunching = Przyznano wszystkie uprawnienia. RoamKey uruchamia się ponownie, aby zaczęły działać…
perm-headline-restarting = Ponowne uruchamianie RoamKey
perm-summary-relaunching-ax = Uprawnienie „Dostępność” jest włączone. RoamKey uruchamia się ponownie, aby zaczęło działać…
perm-summary-reopen-all = Przyznano wszystkie uprawnienia. Zakończ RoamKey i otwórz ponownie, aby zaczęły działać.
perm-footer-cannot-restart = Ta kopia RoamKey nie może sama uruchomić się ponownie.
perm-headline-almost-done = Prawie gotowe
perm-summary-reopen-ax = Uprawnienie „Dostępność” jest włączone. Zakończ RoamKey i otwórz ponownie, aby zaczęło działać.
perm-allowed = Dozwolone
perm-not-allowed = Niedozwolone

## Lock recovery window (macOS only)
lock-hide = Ukryj
lock-hide-tooltip = Ukryj tę wskazówkę; nie zmienia to stanu blokady Maca
lock-locked-title = Mac jest zablokowany
lock-locked-instructions = RoamKey wstrzymał przekazywanie i oddał klawiaturę Macowi. Użyj klawiatury fizycznie podłączonej do samego Maca: naciśnij raz Shift, aby go wybudzić bez wpisywania znaku, i zaczekaj. Jeśli to okno nadal pokazuje, że Mac jest zablokowany, wpisz na tej samej klawiaturze swoje hasło do Maca i naciśnij Return.
lock-locked-assurance = Tutaj niczego się nie wpisuje. RoamKey nigdy nie odczytuje, nie zapisuje ani nie wysyła Twojego hasła.
lock-locked-status = Oczekiwanie na potwierdzenie odblokowania…
lock-unavailable-title = Stan Maca jest nieznany
lock-unavailable-instructions = RoamKey nie może już potwierdzić, czy Mac jest zablokowany. Nie wpisuj hasła, dopóki widać ten komunikat. Przełącz monitor na Maca, użyj Touch ID lub Apple Watch albo swojego sprzętowego przełącznika wejścia.
lock-unavailable-assurance = RoamKey nigdy nie poprosi o hasło do Twojego Maca ani go nie prześle.
lock-unavailable-status = Oczekiwanie na ponowne połączenie z Makiem…
lock-unlocked-title = Mac jest odblokowany
lock-unlocked-instructions = Aby rozpocząć nową sesję przekazywania, przejdź wskaźnikiem przez skonfigurowaną krawędź ekranu.
lock-unlocked-assurance = Poprzednia sesja sterowania nie została wznowiona automatycznie.
lock-unlocked-status = Odblokowanie potwierdzone
lock-peer-source = Uwierzytelniona informacja o stanie z { $addr }

## Windows for adding and confirming a computer
authorize-title = Nieautoryzowany komputer
authorize-explain = Nieautoryzowany komputer próbuje się połączyć. Czy chcesz go autoryzować?
fingerprint-sha256 = Odcisk SHA-256
fingerprint-title = Dodawanie odcisku certyfikatu
fingerprint-explain = Odcisk certyfikatu to unikatowy identyfikator komputera.
fingerprint-where = Znajdziesz go w sekcji `Ogólne` na komputerze, z którym chcesz się połączyć.
fingerprint-description = Opis
fingerprint-confirm = Potwierdź

## Clipboard privacy window
privacy-suppressed-hint = Gdy aplikacja na pierwszym planie na tym komputerze jest na poniższej liście, zawartość jej schowka nie jest wysyłana do innych komputerów.
privacy-empty = Nie ma jeszcze wykluczonych aplikacji — dodaj aplikację poniżej.
privacy-add-title = Dodaj aplikację
privacy-add-button = Dodaj do listy wykluczeń
privacy-app-picker-title = Aplikacja
privacy-pick-hint = Wybierz działającą aplikację, którą chcesz wykluczyć.
privacy-remove-tooltip = Usuń z listy wykluczeń

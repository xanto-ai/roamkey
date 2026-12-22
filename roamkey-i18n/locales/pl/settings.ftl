# Polish: settings window, release shortcut and language setting.

language-save-failed = Nie udało się zapisać ustawienia języka
language-title = Język
language-follow-system = Taki jak w systemie

## Settings window, warnings at the top
settings-capture-status-title = Stan odczytu i odtwarzania działań klawiatury i myszy
settings-capture-disabled-title = Odczyt klawiatury i myszy jest wyłączony
settings-capture-disabled-hint = Wymagany do połączeń wychodzących i przychodzących.
settings-emulation-disabled-title = Odtwarzanie odebranych działań klawiatury i myszy jest wyłączone
settings-emulation-disabled-hint = Wymagane do połączeń przychodzących.
settings-reenable = Włącz ponownie
settings-relaunch-required-title = Wymagane ponowne uruchomienie
settings-relaunch-required-hint = Przyznano uprawnienie „Dostępność”. Uruchom aplikację ponownie, aby włączyć odczyt i odtwarzanie działań klawiatury i myszy.
settings-relaunch = Uruchom ponownie
settings-grant-hint = Aby włączyć, przyznaj uprawnienie „Dostępność”.
settings-grant = Przyznaj
settings-relaunch-manually = Zakończ RoamKey i otwórz ponownie.

## Settings window, "General" group
settings-general-title = Ogólne
settings-hostname-port-title = Nazwa w sieci i port
settings-hostname-unknown = Nie udało się ustalić nazwy w sieci
settings-fingerprint-title = Odcisk certyfikatu
settings-launch-at-login = Uruchamiaj przy logowaniu
settings-launch-at-login-hint = RoamKey będzie uruchamiać się w tle, gdy się zalogujesz
settings-port-failed = Port nie został zmieniony: { $detail }

## Settings window, "Outgoing Auto-Release" group
settings-auto-release-title = Automatyczne zwalnianie wskaźnika
settings-auto-release-hint = Zapasowy sposób zwolnienia wskaźnika, gdy sterowany komputer nie może poinformować, że wskaźnik dotarł do krawędzi jego ekranu — zwykle dlatego, że tamten ekran jest zablokowany. Nie wpływa na komputery, które same zwalniają wskaźnik. Skrót zwalniania wskaźnika działa w każdym przypadku.
settings-release-threshold-title = Próg zwolnienia
settings-release-threshold-hint = O ile pikseli trzeba dalej przesuwać mysz poza krawędź, przez którą wszedł wskaźnik, aby został on automatycznie zwolniony.
settings-threshold-disabled = Wyłączone
settings-threshold-px = { $n } px
settings-threshold-off = wył.

## Settings window, "Outgoing Connections" group
settings-outgoing-title = Połączenia wychodzące
settings-add = Dodaj
settings-no-connections-title = Brak połączeń
settings-no-connections-hint = Dodaj nowy komputer przyciskiem „+”.

## Settings window, "Incoming Connections" group
settings-incoming-title = Połączenia przychodzące
settings-authorize = Autoryzuj
settings-no-devices-title = Brak zarejestrowanych komputerów
settings-no-devices-hint = Aby autoryzować nowy komputer, kliknij przycisk „Autoryzuj”.

## Settings window, "Network Discovery" group
settings-discovery-title = Wykrywanie w sieci
settings-discovery-hint = Ogłaszaj i odczytuj rekordy Bonjour, aby w przypadku komputera z kilkoma połączeniami sieciowymi inne komputery mogły wybrać to, które preferuje jego system. Wyłącz w sieciach, w których zapora blokuje multicast mDNS.
settings-mdns-title = Wykrywanie przez mDNS
settings-mdns-hint = Używaj _roamkey._udp.local. do wskazówek o kolejności usług sieciowych.

## Settings window, "Clipboard Privacy" group
settings-clipboard-privacy-title = Prywatność schowka
settings-clipboard-privacy-hint = Aplikacje z tej listy nigdy nie udostępniają swojego schowka innym komputerom. Przydaje się to w przypadku menedżerów haseł i innych narzędzi, których schowka nie chcesz synchronizować.
settings-suppressed-apps = Wykluczone aplikacje
settings-apps-count =
    { $n ->
        [one] { $n } aplikacja
        [few] { $n } aplikacje
       *[many] { $n } aplikacji
    }
settings-manage = Zarządzaj

## Settings window, "Release Shortcut" group
shortcut-title = Skrót zwalniania
shortcut-hint = Przytrzymaj ten skrót, aby zwolnić kursor i przywrócić go na ten komputer, gdy przejął go inny komputer. Aby zmienić skrót, kliknij przycisk z klawiszami i naciśnij nową kombinację.
shortcut-release-title = Zwolnij mysz
shortcut-release-hint = Domyślnie: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Kliknij i naciśnij skrót, który ma zwalniać mysz. Esc anuluje.
shortcut-click-to-set = Kliknij, aby ustawić
shortcut-press = Naciśnij skrót…

## Settings window, "About" group
settings-about-title = Informacje
settings-version-title = Wersja
settings-version-value = { $version } · kompilacja { $commit }
settings-copy-version-tooltip = Skopiuj pełne informacje o wersji
settings-built-title = Data kompilacji
settings-source-title = Kod źródłowy

## Messages shown for a few seconds in the settings window or the main window
settings-mac-unlocked = Mac został odblokowany. Aby wznowić przekazywanie działań klawiatury i myszy, przejdź wskaźnikiem przez skonfigurowaną krawędź ekranu.
settings-local-unsupported = Na komputerze „{ $name }” skopiowano pliki, ale ten komputer nie obsługuje jeszcze przesyłania plików.
settings-local-unsupported-no-name = Na innym komputerze skopiowano pliki, ale ten komputer nie obsługuje jeszcze przesyłania plików.

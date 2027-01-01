---
title: Jak działa synchronizacja schowka między komputerami
description: Co wysyła synchronizacja schowka RoamKey, przełącznik dla każdego kierunku i każdego komputera, jak wykluczyć menedżery haseł oraz jakie są jej ograniczenia.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o synchronizacji schowka obok logo RoamKey na ciemnym tle
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Skopiuj tekst na jednym komputerze i wklej go na innym: RoamKey synchronizuje schowek w obu kierunkach między połączonymi komputerami. Obejmuje zwykły tekst do 100 MiB na jedno skopiowanie, a na macOS i Windows także pliki i foldery. Nowe połączenia mają ją włączoną, a każdy kierunek można wyłączyć osobno dla każdej pary komputerów.

![Tekst skopiowany na Macu zostaje wklejony do okna na komputerze z Windows](/media/clipboard.en.webp)

## Co jest synchronizowane

- **Tekst** na macOS, Windows i Linuksie. Jest wysyłany od razu po skopiowaniu.
- **Pliki i foldery** na macOS i Windows. Są wysyłane dopiero przy wklejaniu; zobacz [Kopiowanie i przeciąganie plików](/docs/copying-files/).

Tekst ze schowka dociera też do komputerów, które nie sąsiadują z komputerem głównym w układzie. Komputer, który nadal czeka na dodanie, nie dostaje niczego; zobacz [Dodaj komputer](/docs/adding-a-computer/).

## Jeden przełącznik na każdy kierunek

Każdy kierunek ma własną bramkę i oba końce muszą go dopuszczać, aby tekst ze schowka płynął w tę stronę.

| Kierunek | Klucz w `config.toml` | Gdzie | W oknie ustawień |
| --- | --- | --- | --- |
| Wychodzący | `clipboard_send` | każdy wpis `[[clients]]` | **Udostępniaj schowek tamtemu komputerowi** |
| Przychodzący | `clipboard_receive` | każdy wpis `[authorized_fingerprints]` | **Przyjmuj schowek z tamtego komputera** |

Gdy `clipboard_send` jest włączony, to, co kopiujesz na tym komputerze, trafia do tamtego komputera. Gdy `clipboard_receive` jest włączony, tekst ze schowka tamtego komputera jest wstawiany do schowka tego komputera.

![Każdy kierunek schowka ma własny przełącznik: gdy jeden z nich jest wyłączony, skopiowana treść przestaje przechodzić w tym kierunku, a w drugim nadal dociera](/media/clipboard-direction.webp)

Pliki mają własną parę przełączników, `file_send` i `file_receive`, w tych samych dwóch miejscach. Tekst oceniają klucze `clipboard_*`, a pliki klucze `file_*`, więc wyłączenie plików nie zatrzymuje synchronizacji tekstu i odwrotnie. W każdym kierunku sprawdzane są oba końce.

W ręcznie napisanym `config.toml` brakujący klucz schowka oznacza „wyłączone”, a brakujący klucz plików podąża za kluczem schowka. Domyślne wartości nowych połączeń opisuje sekcja [Domyślne ustawienia udostępniania](/docs/configuration/#sharing-defaults).

## Schowek ze sterowanego komputera

Komputer, który jest tylko sterowany, nie ma wpisu `[[clients]]` dla komputera, który nim steruje. Nadal może jednak wysyłać swój schowek: jego skopiowane dane wracają istniejącym połączeniem przychodzącym sterującego. Jeden komputer pośrodku może więc sterować pozostałymi i nie trzeba konfigurować każdego komputera jako klienta każdego innego. Oba końce muszą na to zezwolić:

- **Sterowany komputer**: `clipboard_send = true` we wpisie `[authorized_fingerprints]` sterującego (w oknie ustawień: **Odsyłaj schowek do tamtego komputera**).
- **Sterujący**: `clipboard_receive = true` we wpisie `[[clients]]` tamtego komputera (w oknie ustawień: **Przyjmuj schowek z tamtego komputera**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Sterujący wstawia tekst i przekazuje go dalej do pozostałych komputerów, z którymi wymienia schowek, więc wszystkie komputery kończą z tym samym schowkiem. Dane skopiowane na sterowanym komputerze są wysyłane tylko wtedy, gdy sterujący jest połączony. Skopiowanie wykonane podczas rozłączenia nie trafia do kolejki.

## Wyklucz aplikacje ze schowka

Lista wykluczeń oznacza aplikacje, których zawartość schowka nigdy nie może być wysyłana dalej, takie jak menedżery haseł, wrażliwe edytory czy Wiadomości Apple. RoamKey sprawdza aplikację, która jest na pierwszym planie w chwili kopiowania.

W oknie ustawień otwórz **Prywatność schowka → Zarządzaj**. Znajdziesz tam przeszukiwalny wybór aplikacji aktualnie działających na tym komputerze, z nazwą i ikoną, oraz listę aktualnie wykluczonych aplikacji, z których każdą można usunąć jednym kliknięciem.

![Okno „Prywatność schowka” z dwiema wykluczonymi aplikacjami i listą wyboru do dodania kolejnej](/media/window-clipboard-privacy.en.webp)

W `config.toml` lista nazywa się `clipboard_suppress_apps` i ma osobne miejsce dla każdego systemu:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Każdy komputer czyta i zapisuje tylko miejsce swojego systemu, a pozostałych nie rusza. Jeden plik konfiguracji można więc używać na kilku komputerach, na przykład przez repozytorium z plikami dotfiles, bez ryzyka, że jeden komputer zapisze swoje identyfikatory w niewłaściwym miejscu.

## Automatyczne wykluczanie na macOS

Oprócz Twojej listy RoamKey na macOS pomija zawartość schowka, która ma typ [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). To konwencja społeczności stosowana przez 1Password, Bitwarden, KeePassXC i większość nowoczesnych menedżerów haseł, więc ich skopiowane dane są wykluczane bez wpisu na liście.

## Trzy lub więcej komputerów

Każde skopiowanie, które wysyła RoamKey, niesie odcisk certyfikatu komputera, z którego pochodzi. RoamKey pamięta pochodzenie i zawartość każdego skopiowania przez 1 sekundę i nie przekazuje tego samego dalej ponownie. Przy trzech lub więcej komputerach skopiowane dane nie wracają więc tam, skąd wyszły: z A do B i do C nie wracają do A.

## Długie teksty

Kopiowanie długich tekstów jest nowe. Jak dotąd przetestowano je tylko na macOS, jeszcze nie w Windows ani na Linuksie.

Krótki tekst jest wysyłany razem z ogłoszeniem skopiowania. Tekst dłuższy niż kilka kilobajtów drugi komputer pobiera od razu, przez to samo szyfrowane połączenie TCP, którego używają pliki. Działa to pod tymi warunkami:

- **Oba komputery potrzebują wersji z obsługą długich tekstów.** Komputer ze starszą wersją nadal dostaje krótkie teksty.
- **Port TCP musi być osiągalny.** Ma ten sam numer co port UDP dla danych wejściowych, domyślnie `4252`; zobacz [Zapora i porty](/docs/command-line/#firewall-and-ports).
- **Liczą się tylko przełączniki schowka.** Długie teksty podlegają `clipboard_send` i `clipboard_receive`, a nie przełącznikom dla plików.

Powiadomienie informuje, gdy tekst przekracza limit, gdy połączony komputer ma wersję zbyt starą dla długich tekstów i gdy długi tekst nie dotarł. Podczas powolnego przesyłania jedno powiadomienie mówi, że tekst jest odbierany, a następne, że można go już wkleić. W Windows i na Linuksie te powiadomienia wymagają działającego procesu okna RoamKey; gdy działa tylko usługa w tle, nie są pokazywane, a dziennik mówi tylko, że komunikat nie został pokazany, bez jego treści.

Na Linuksie długie teksty mają też kilka własnych ograniczeń:

- Dopóki w schowku jest długi tekst, schowek jest odczytywany w całości dwa razy na sekundę, ponieważ Linux nie daje taniego sposobu na zauważenie zmiany.
- Ponowne skopiowanie tego samego długiego tekstu nie wysyła go jeszcze raz. Skopiuj w międzyczasie coś innego.
- Lista wykluczeń jest sprawdzana dopiero po odczytaniu tekstu, więc nie przełączaj się z aplikacji z listy zaraz po skopiowaniu długiego tekstu.
- W X11 niektóre programy mogą nie być w stanie wkleić bardzo długiego tekstu. Decyduje maksymalny rozmiar żądania serwera X, często około 16 MiB.

## Ograniczenia

- **Tylko tekst i pliki**, a pliki tylko na macOS i Windows. Obrazy i tekst sformatowany (RTF, HTML) nie są synchronizowane, podobnie jak schowek zawierający kilka formatów naraz.
- **Tekst do 100 MiB na jedno skopiowanie.** Dłuższy tekst nie jest wysyłany, a powiadomienie o tym informuje. Schowek komputera, na którym skopiowano, pozostaje nienaruszony.
- **Tylko UTF-8.** Nieprawidłowe sekwencje bajtów są odrzucane.
- **Bardzo szybkie kopiowania mogą się policzyć jako jedno.** RoamKey zauważa zmianę, sprawdzając schowek w odstępach czasu, ponieważ macOS nie ma do tego własnego zdarzenia. Dwa skopiowania wykonane w bardzo szybkim następstwie, w obrębie jednego sprawdzenia, mogą zostać połączone.
- **Połączenia z wcześniejszej wersji.** Połączenie, które komputer główny utworzył automatycznie w wersji, która nie pytała jeszcze o nowe komputery, nie dostaje tekstu ze schowka, dopóki wskaźnik raz nie przejdzie na ten komputer. Zobacz [Jak RoamKey szyfruje połączenie](/docs/encryption/#connections-from-earlier-versions).

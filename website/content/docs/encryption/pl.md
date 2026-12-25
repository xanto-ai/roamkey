---
title: Jak RoamKey szyfruje połączenie
description: Co RoamKey szyfruje, co sprawdza komputer główny przed połączeniem, przed czym chroni Zezwól i jakie ryzyko zostaje w sieci, której nie ufasz.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o szyfrowaniu obok logo RoamKey na ciemnym tle
product: 0.19.0
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey szyfruje dane z klawiatury i myszy przez DTLS, a pliki przez TLS, i każdy komputer ma własny certyfikat. Każde połączenie jest szyfrowane. Nowo znaleziony komputer nic nie dostaje, dopóki nie klikniesz **Zezwól** na komputerze głównym. Ogłoszenia w sieci lokalnej nie są uwierzytelniane, więc używaj RoamKey tylko w sieci, której ufasz.

## Co jest szyfrowane

RoamKey używa implementacji DTLS z [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Obecnie nie ma zabezpieczeń przed atakami z kanałów bocznych opartymi na pomiarze czasu.

Komputer, który dołączył do komputera głównego automatycznie, jest chroniony dokładnie tak samo jak ten, który autoryzowano ręcznie: tym samym szyfrowaniem DTLS dla klawiatury i myszy i tym samym TLS dla plików. Dołączenie decyduje tylko o tym, jaki odcisk trafia na listę autoryzowanych. Ustawienia szyfrowania są takie same.

![Naciśnięcia klawiszy i zawartość schowka przesyłane są między komputerem głównym a pozostałymi komputerami szyfrowanymi połączeniami w sieci lokalnej; żadna linia nie prowadzi do chmury na zewnątrz](/media/local-only.webp)

Gdy komputer główny łączy się z komputerem, który do niego dołączył, sprawdza, czy odcisk certyfikatu tego komputera jest tym, który on ogłosił. Rozbieżność zamyka połączenie, kafelek pokazuje Offline, a ostrzeżenie trafia do dziennika. Połączenia bez zapisanego odcisku, czyli dodane przez adres IP, nie są sprawdzane.

## Co chroni Zezwól

Komputer główny nie łączy się z nowym komputerem sam. Komputer, który ogłasza „należę do ciebie”, jest tylko wymieniony w sekcji **Znaleziono nowe komputery**, dopóki nie naciśniesz **Zezwól**. Wcześniej komputer główny nie łączy się z nim, nie przydziela mu strony, nie wysyła mu danych z klawiatury i myszy, tekstu ze schowka ani powiadomień o plikach i nie pozwala mu zmieniać swojego schowka. To główna ochrona przed urządzeniem, które tylko twierdzi, że należy do komputera głównego.

**Zezwól** oznacza zgodę na udostępnianie. Komputer, na którym naciśniesz **Zezwól**, łączy się od razu i od pierwszej chwili udostępnia tekst ze schowka i pliki zgodnie ze zwykłymi przełącznikami; komputer główny nie czeka, aż wskaźnik na niego wejdzie. Jest to zapamiętane w konfiguracji komputera głównego (`entered = true`). Nie ma to wpływu na przekazywanie klawiatury i myszy ani na przeciąganie plików między Makami.

**Ignoruj**, podobnie jak **Usuń**, jest zapisywane w konfiguracji, więc pytanie nie wraca także po restarcie. **Wyszukaj** albo ponowne zostanie komputerem głównym przywraca je. Okno komputera głównego nie wysyła powiadomienia, gdy nie jest widoczne, więc oczekujące pytanie można przeoczyć. Kroki opisano w [Dodaj komputer](/docs/adding-a-computer/).

![Okno komputera głównego z jednym połączonym komputerem i dwoma nowymi na liście poniżej, każdy z przyciskami „Ignoruj” i „Zezwól”](/media/window-allow.en.webp)

## Jak komputer decyduje o dołączeniu

- Komputer, który już należy do komputera głównego, nigdy nie pozwala innemu komputerowi głównemu sobą sterować bez Twojej odpowiedzi na tym komputerze.
- Komputer, który nie należy do żadnego komputera głównego, dołącza sam tylko wtedy, gdy od uruchomienia RoamKey widział dokładnie jeden komputer główny. Zapamiętuje każdy komputer główny, który zobaczy podczas działania (do 32; powyżej tego liczy się, jakby widział kilka). Gdy zobaczy dwa lub więcej, pyta, nawet jeśli został tylko jeden: pytanie z przyciskami **Dołącz** i **Nie dołączaj**, gdy w sieci jest jeden komputer główny, albo lista do wyboru, gdy jest ich kilka.
- Ta pamięć jest czyszczona po restarcie RoamKey. Ręczne naciśnięcie **Dołącz** lub **Połącz ponownie** nigdy nie jest przez nią blokowane.

Wszystkie sytuacje wymieniono w [Kto może sterować komputerem](/docs/who-may-control/).

## Ogłoszenia nie są uwierzytelniane

Ogłoszenia w sieci lokalnej nie są uwierzytelniane, więc RoamKey nie ufa im ślepo. Jeśli kilka ogłoszeń podaje ten sam odcisk certyfikatu i sobie przeczy, komputer główny traktuje ten komputer jako sporny. Dopóki ogłoszenia znów się nie zgadzają, nie tworzy dla niego połączenia, nie wyłącza go, nie zmienia jego adresu ani nie przejmuje starszego połączenia na podstawie tych ogłoszeń. Komputer jest pokazywany jako offline dopiero wtedy, gdy znikną wszystkie ogłoszenia podające jego odcisk.

To chroni tylko przed niezdarnymi zakłóceniami. Urządzenie, które dokładnie skopiuje ogłoszenie innego komputera albo wycofa je w jego imieniu, nadal może sprawić, że będzie on pokazywany na komputerze głównym jako offline, wyłączony lub nieosiągalny. Nie może w ten sposób przejąć kontroli nad niczym, bo komputer główny przy łączeniu nadal sprawdza odcisk certyfikatu.

## Połączenia z wcześniejszych wersji

Połączenia, które komputer główny utworzył automatycznie w wersji sprzed pojawienia się **Zezwól**, są traktowane jako już dozwolone i o nic nie pytają. Zachowują starszą regułę: taki komputer nie dostaje tekstu ze schowka ani plików, dopóki raz nie przesuniesz na niego wskaźnika, gdy połączenie działa i zakończyło się uzgadnianie wersji. Pierwsze przejście na niego otwiera oba kierunki, a komputer główny wysyła mu raz ostatni zapisany tekst ze schowka.

Komputery dodane przez adres IP i starsze połączenia, które komputer główny przejął, gdy komputer się ogłosił, nie są wstrzymywane. Tę regułę egzekwuje komputer główny; sterowany komputer jej nie sprawdza.

## Zmiana komputera głównego

Przekazanie roli komputera głównego ogłasza stary komputer główny przez swoje szyfrowane połączenie i tylko komputerom, które do niego należą. Sterowany komputer podąża tylko za nowym komputerem głównym, który jest w zapisanym przez niego układzie, i nie po tym, jak naciśniesz **Rozłącz**. Komputery, które były w przekazywanym układzie, liczą się na nowym komputerze głównym jako dozwolone. Komputery, które pojawią się później, nadal wymagają **Zezwól**, tak samo jak każdy komputer po **Rozłącz** i następnie **Ustaw jako komputer główny**. Zobacz [Ustaw inny komputer jako główny](/docs/changing-the-host/).

## Tapeta i lista autoryzowanych

Tapeta komputera opuszcza go w dwóch postaciach. 40 średnich kolorów w ogłoszeniu sieciowym może odczytać każde urządzenie w sieci lokalnej. Ostra pomniejszona wersja (dłuższy bok 640 pikseli) idzie tylko szyfrowanym połączeniem do komputera głównego, z którym ten komputer jest połączony, i zostaje w pamięci. Szczegóły w [Ułóż swoje komputery](/docs/arranging-computers/#wallpaper-on-the-tiles).

Usunięcie komputera z listy autoryzowanych, w **Ustawieniach** (Połączenia przychodzące) albo przez edycję pliku konfiguracji, od razu zamyka otwarte połączenie tego komputera z tym i zatrzymuje jego trwające przesyłanie plików.

## Znane zagrożenia

Dołączanie po stronie sterowanej jest automatyczne, a wykrywanie opiera się na ogłoszeniach, które może wysłać każde urządzenie w sieci lokalnej. RoamKey ogranicza to, co takie urządzenie może zrobić, ale nie usuwa ryzyka.

- **Na komputerze głównym.** Komputer główny nadal wierzy ogłoszeniu, które mówi „należę do ciebie”, więc niezaufane urządzenie może pojawić się w sekcji **Znaleziono nowe komputery**. Dopóki nie naciśniesz **Zezwól**, nic nie dostaje. Pozostałe ryzyko polega na tym, że naciśniesz **Zezwól** przy oszuście. Nazwę i adres w pytaniu można sfałszować: oszust może użyć tej samej nazwy co jeden z Twoich komputerów. Odcisku certyfikatu sfałszować nie można, ale pytanie go nie pokazuje. Po **Zezwól** urządzenie jest traktowane jak każdy sterowany komputer: od razu dostaje dane z Twojej klawiatury i myszy oraz udostępnia schowek i pliki, a może też sprawić, że Twój wskaźnik utknie na nim, dopóki nie naciśniesz skrótu zwalniania albo nie odepchniesz wskaźnika. Zezwalaj tylko komputerom, które rozpoznajesz.
- **Połączenia z pominięciem pytania.** Połączenia dodane przez adres IP we wcześniejszej wersji nie przechodzą przez to pytanie. Nie przechodzi też wcześniejsze połączenie ręczne, które wykrywanie przejmuje, gdy komputer ogłosi się po raz pierwszy, ani połączenie utworzone przez komputer główny, zanim pojawiło się **Zezwól**. Komputer, do którego ten komputer wcześniej dołączył jako do swojego komputera głównego, to osobny przypadek; zobacz [Komputery, o które nie pytamy](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Na komputerze, który nie należy do żadnego komputera głównego.** Komputer, który nigdy nie dołączył do komputera głównego, dołącza do jedynego, który widzi po uruchomieniu. Jeśli pierwszy pojawi się komputer główny atakującego albo prawdziwy nie będzie mógł się pojawić, ten komputer dołączy do komputera atakującego. Zobaczenie dwóch lub więcej komputerów głównych sprawia, że pyta, ale chroni to tylko wtedy, gdy zauważysz pytanie. Włącz na tym komputerze **Pytaj przed dołączeniem do komputera głównego** (**Ustawienia**, Połączenia przychodzące), aby zamknąć tę lukę.
- **W niezaufanej sieci**, takiej jak Wi-Fi dla gości albo sieć publiczna. Powyższe zabezpieczenia zmniejszają szkody, ale nie czynią tych sieci bezpiecznymi. Urządzenie nadal może zakłócać wykrywanie, na przykład sprawiając, że komputer wygląda na offline, albo zalewając sekcję **Znaleziono nowe komputery** pytaniami. To odmowa usługi, nie przejęcie kontroli. Używaj RoamKey tylko w sieci, której ufasz. Jeśli to niemożliwe, włącz **Pytaj przed dołączeniem do komputera głównego**, naciskaj **Ignoruj** przy komputerach, których nie rozpoznajesz, i usuń komputer w **Ustawieniach** (Połączenia wychodzące), jeśli zezwolono mu przez pomyłkę.

Usunięcie nie jest trwałe i cofa **Zezwól**. Komputer główny zapomina, że usunięto komputer, gdy naciśniesz **Wyszukaj**, gdy ponownie ustawisz ten komputer jako główny oraz po restarcie RoamKey. Jeśli to urządzenie nadal ogłasza, że należy do Ciebie, pojawia się znów w sekcji **Znaleziono nowe komputery** i trzeba mu ponownie zezwolić.

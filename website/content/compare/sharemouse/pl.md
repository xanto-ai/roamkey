---
title: Porównanie RoamKey i ShareMouse
description: ShareMouse to komercyjny program dla Windows i macOS z darmową edycją do użytku osobistego. Jak jego edycje wypadają na tle RoamKey, ze źródłami.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse to komercyjny program dla Windows i macOS, dostępny w edycjach Free, Standard i Professional[^shop][^dl]. RoamKey to darmowy program z otwartym kodem dla macOS, Windows i Linuksa, z jedną edycją. ShareMouse jest dla osób z Windows i macOS, które chcą bogatszego schowka, funkcji dla monitorów i konfiguracji bez komputera głównego i godzą się na płatną edycję. RoamKey jest dla osób, które chcą jednego darmowego programu z szyfrowaniem zawsze włączonym, także w pracy i na Linuksie.

![RoamKey: Trzy komputery z trzema klawiaturami i trzema myszami; dwa zestawy znikają z biurka, a jeden wystarcza dla wszystkich trzech komputerów](/media/one-desk.webp)

## Zestawienie

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Cena i licencja | Za darmo. GPL-3.0-or-later. Bez płatnej wersji i bez limitu liczby komputerów. | Oprogramowanie komercyjne w trzech edycjach: Free, Standard i Professional. Edycje płatne to jednorazowa opłata za licencję ważną bezterminowo, obejmującą 12 miesięcy wsparcia; nie ma zasad zwrotów[^shop]. Ceny edycji Standard i Professional: Niezweryfikowane. Edycja Free jest do użytku osobistego[^home]. Liczba komputerów: Free 2, Standard 2, Professional do 9[^shop]. Pobrany program pozwala wypróbować wszystkie funkcje przez 30 minut, a po ponownym uruchomieniu przez kolejne 30[^dl]. |
| Systemy operacyjne | Instalatory dla macOS 15 lub nowszego na Apple silicon i dla 64-bitowego Windows 10 lub nowszego. Linuksa buduje się ze źródeł, dla pulpitów z Waylandem; w X11 komputer z Linuksem może być sterowany, ale nie może sterować innymi komputerami. | „ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27”[^dl]. Niezgodny z Linuksem, bez planów na ten moment; brak iPhone'a, iPada i Androida[^faq]. |
| Konto lub specjalny sprzęt | Bez konta i bez klucza licencyjnego. Komputerem głównym jest komputer z podłączoną klawiaturą i myszą. | Czy potrzebne jest konto: Niezweryfikowane; przeczytane przez nas strony go nie wspominają. Edycje płatne wymagają krótkiego połączenia z internetem przy aktywacji licencji. ShareMouse jest przeznaczony do sieci lokalnej i nie można go używać przez internet[^faq]. |
| Schowek i pliki | Zwykły tekst do 4 KiB na jedno skopiowanie. Pliki i foldery na macOS i Windows (w Windows nowość, wymaga dalszych testów; na Linuksie jeszcze nie). Obrazy i tekst sformatowany nie są synchronizowane. | W edycjach płatnych schowek przenosi „formatted text, bitmaps, files and folders containing multiple files”[^features]. Pliki i foldery można przeciągać i upuszczać[^drag], także między Makiem a Windows[^shop]. Schowek jest przesyłany po naciśnięciu osobnego skrótu wklejania na komputerze docelowym, a nie w chwili kopiowania[^clip]. Edycja Free nie ma udostępniania schowka ani przeciągania plików[^shop]. |
| Szyfrowanie | Zawsze włączone: DTLS dla danych z klawiatury i myszy, TLS dla plików. | Szyfrowanie jest częścią opcjonalnej ochrony hasłem[^features]. Ustawienie hasła włącza szyfrowanie danych sieciowych AES 128 (tryb CBC): danych z klawiatury, współrzędnych myszy, przesyłania schowka i plików[^net]. Ochrona hasłem jest tylko w edycjach Standard i Professional[^shop]. |
| Konfiguracja | Otwórz RoamKey na każdym komputerze i kliknij **Ustaw jako komputer główny** na tym z klawiaturą i myszą. Pozostałe znajdują się same; kliknij **Zezwól** przy każdym, a potem przeciągnij kafelki tak, aby odpowiadały Twojemu biurku. | Domyślnie ShareMouse sam dodaje do konfiguracji każdą inną instalację ShareMouse w sieci lokalnej[^net]. Opisuje się jako „Zero configuration” i sam ustala położenie monitorów. Nie ma stałego komputera głównego: każdy komputer może sterować pozostałymi[^features]. Ręczne układanie monitorów: Niezweryfikowane. |
| Utrzymanie | Wersja 0.19.0, wydana 2026-12-22, jest pierwszym wydaniem publicznym. RoamKey nie aktualizuje się sam. | Strona pobierania pokazuje wersję 7.0.33 dla Windows i dla Maca, obie wydane 12/15/2026[^dl]. |

## Kiedy lepszy jest ShareMouse

- **Chcesz mieć w schowku tekst sformatowany, obrazy i foldery.** Edycje płatne ShareMouse przenoszą tekst sformatowany, bitmapy, pliki i foldery[^features]. RoamKey synchronizuje zwykły tekst i pliki, a nie obrazy ani tekst sformatowany.
- **Chcesz sterować z dowolnej klawiatury.** ShareMouse nie ma stałego komputera głównego, więc każdy komputer może sterować pozostałymi[^features]. W RoamKey na inne komputery przechodzą tylko klawiatura i mysz komputera głównego; inny komputer przejmuje rolę przez **Ustaw ten komputer jako główny**.
- **Chcesz, żeby skonfigurował się sam.** ShareMouse sam dodaje inne instalacje w sieci lokalnej[^net] i ustala położenie monitorów[^features].
- **Potrzebujesz jego funkcji dla monitorów.** Tabela edycji wymienia w edycji Professional udostępnianie jednego monitora kilku komputerom, blokowanie komputerów i wspólne uruchamianie ich wygaszaczy ekranu oraz wysyłanie CTRL-ALT-DEL do zdalnego komputera z Windows[^shop].
- **Twój Mac działa pod macOS 14.** ShareMouse wymienia macOS 14-15 i 26-27[^dl]. Instalator RoamKey wymaga macOS 15 lub nowszego na Apple silicon.
- **Chcesz wersję przenośną.** Strona pobierania ShareMouse oferuje Portable Edition dla Windows i dla Maca[^dl].

## Kiedy lepszy jest RoamKey

- **Używasz go w pracy.** RoamKey ma jedną licencję dla wszystkich. Edycja Free programu ShareMouse jest dla użytkowników prywatnych[^home]; edycja płatna jest potrzebna, gdy łącznie jest więcej niż dwa ekrany, w firmie lub organizacji, gdy używa się funkcji płatnej albo gdy z pracy czerpie się dochód[^freeware].
- **Chcesz szyfrowania w każdym przypadku.** RoamKey zawsze szyfruje dane z klawiatury i myszy przez DTLS, a pliki przez TLS. W ShareMouse szyfrowanie zaczyna działać po ustawieniu hasła[^net], a ochrona hasłem należy do edycji płatnych[^shop].
- **Na biurku stoi komputer z Linuksem.** RoamKey buduje się ze źródeł na Linuksie i obsługuje pulpity z Waylandem. ShareMouse nie jest zgodny z Linuksem[^faq].
- **Masz wiele komputerów.** RoamKey nie ogranicza liczby komputerów. ShareMouse Professional pozwala na do 9, a pozostałe dwie edycje na 2[^shop].
- **Chcesz czytać kod źródłowy.** RoamKey to wolne oprogramowanie na licencji GPL-3.0-or-later, a jego kod jest publiczny.

RoamKey ma własne ograniczenia: tekst w schowku kończy się na 4 KiB na jedno skopiowanie, a kopiowanie plików do i z Windows jest nowością.

## Jak przejść na RoamKey

RoamKey ma komputer główny, więc najpierw zdecyduj, który komputer ma klawiaturę i mysz.

1. Zainstaluj RoamKey na każdym komputerze ze [strony pobierania](/download/).
2. Kliknij **Ustaw jako komputer główny** na komputerze z klawiaturą i myszą.
3. Kliknij **Zezwól** przy każdym komputerze, który rozpoznajesz. Nowy komputer nie dostaje niczego przed tym kliknięciem.
4. Przeciągaj kafelki, aż odpowiadają Twojemu biurku.

Aby później pracować z innej klawiatury, kliknij tam **Ustaw ten komputer jako główny**; układ pozostaje taki sam. Zobacz [Zmiana komputera głównego](/docs/changing-the-host/) i [Synchronizacja schowka](/docs/clipboard-sync/). Pozostałe programy opisano w [przeglądzie](/compare/software-kvm-overview/).

![RoamKey: Okno sterowanego komputera: połączonego ze swoim komputerem głównym, z przyciskami „Rozłącz” i „Ustaw ten komputer jako główny”](/media/window-member.en.webp)

[^home]: Strona ShareMouse, strona główna, <https://www.sharemouse.com/>.
[^shop]: Strona ShareMouse, sklep z tabelą edycji, <https://www.sharemouse.com/shop/>.
[^freeware]: Strona ShareMouse, warunki edycji Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Strona ShareMouse, strona pobierania, <https://www.sharemouse.com/download/>.
[^faq]: Strona ShareMouse, najczęściej zadawane pytania, <https://www.sharemouse.com/faq/>.
[^features]: Strona ShareMouse, funkcje, <https://www.sharemouse.com/features/>.
[^clip]: Strona ShareMouse, udostępnianie schowka, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Dokumentacja ShareMouse, przeciąganie i upuszczanie, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Dokumentacja ShareMouse, ustawienia sieci, <https://www.sharemouse.com/doc/settings/network/>.

---
title: Darmowe programy KVM między Makiem a komputerem z Windows
description: Które darmowe programy współdzielą klawiaturę i mysz między Makiem a komputerem z Windows, co kopiują i szyfrują oraz które nazwy odpadają, wraz ze źródłami.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego porównania obok logo RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] i Lan Mouse[^lmreadme] są darmowe, mają otwarty kod i działają zarówno w macOS, jak i w Windows. ShareMouse ma dla tej pary również darmową edycję do użytku osobistego, bez wspólnego schowka[^smshop]. RoamKey kopiuje zwykły tekst i pliki między dwoma komputerami; jego instalator dla Maca wymaga Apple silicon i macOS 15 lub nowszego. Deskflow też udostępnia schowek i obsługuje także Maki z procesorem Intel[^dreadme]. Lan Mouse nie udostępnia jeszcze schowka[^lmreadme].

![RoamKey: Wskaźnik przechodzi z komputera Mac na komputer z Windows, tam wpisywany jest tekst na tej samej klawiaturze, a potem wskaźnik wraca](/media/mac-windows.webp)

## Darmowe programy dla tej pary

Tabela uwzględnia tylko to, co ma znaczenie przy jednym Macu i jednym komputerze z Windows na tym samym biurku. „Niezweryfikowane” oznacza, że strony, które przeczytaliśmy 2026-12-24, nie odpowiedziały na pytanie.

| Program | Co znaczy darmowy | Na Macu | Na PC | Kopiowanie i wklejanie | Szyfrowanie |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Całość, na licencji GPL-3.0-or-later, w domu i w pracy | macOS 15 lub nowszy na Apple silicon; podpisany i poświadczony (notarized) instalator | 64-bitowy Windows 10 lub nowszy; podpisany instalator | Zwykły tekst do 100 MiB na jedno kopiowanie oraz pliki; bez obrazów | Zawsze włączone[^rk] |
| [Deskflow](/compare/deskflow/) | Całość, na licencji GPL-2.0 z wyjątkiem OpenSSL[^dreadme] | macOS 13 lub nowszy na Apple silicon, macOS 12 lub nowszy na Intelu; aplikacja nie jest poświadczona (notarized)[^dreadme] | Windows 10 v1809 lub nowszy oraz Visual C++ Redistributable[^dreadme] | Udostępnianie schowka[^dreadme]; pliki: Niezweryfikowane | TLS, domyślnie włączone[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Całość, na licencji GNU GPL w wersji 3[^lmlicense] | Pakiety dla Intela i ARM; aplikacja nie jest poświadczona (notarized)[^lmreadme]; najniższa wersja macOS: Niezweryfikowane | Instalator albo `winget install lan-mouse`[^lmreadme]; najniższa wersja Windows: Niezweryfikowane | Jeszcze nie[^lmreadme] | Cały ruch, z DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), edycja Free | Użytek osobisty, 2 komputery z jednym ekranem każdy[^smshop] | macOS 14-15 i 26-27[^smdl] | Windows 10 i 11[^smdl] | Nie w edycji Free[^smshop] | Nie w edycji Free: szyfrowanie włącza się po ustawieniu hasła[^smnet], a ochronę hasłem mają tylko edycje płatne[^smshop] |

Input Leap i Barrier są darmowe[^illicense][^blicense] i również wymieniają oba systemy[^ilreadme][^breadme], ale żaden nie jest już rozwijany: repozytorium Input Leap zostało zarchiwizowane 26 lipca 2026[^ilreadme], a ostatnie uwagi do wydania Barrier nazywają go już nieutrzymywanym[^b240]. Nie zaczynalibyśmy z nimi nowej konfiguracji. [Ich strona](/compare/input-leap-and-barrier/) opisuje, co zrobić, jeśli już używasz jednego z nich.

## Nazwy, które się pojawiają, ale nie pasują

Te cztery nazwy możesz spotkać w tym samym wyszukiwaniu. Każda służy do własnego zadania, ale żadna nie jest darmowym programem łączącym Maca z komputerem z Windows przy dowolnej myszy.

- **Mouse Without Borders** jest darmowy[^ptlicense], ale jego wymagania systemowe wymieniają tylko Windows[^ptinstall]. Dla dwóch komputerów z Windows jest [dobrym kandydatem](/compare/mouse-without-borders/).
- **Universal Control** łączy Maki i iPady[^uc]. Komputer z Windows nie może w tym uczestniczyć.
- **Synergy** działa w obu systemach i można go wypróbować za darmo przez 30 dni; potem jest to produkt płatny. Synergy 3 Lite kosztuje na przykład $49, płatne jednorazowo[^spurchase].
- **Logitech Flow** działa między Windows a macOS, ale wymaga myszy obsługującej Flow[^flow]. Jeśli już ją masz, zacznij od niego.

## Który dla twoich dwóch komputerów

- **Mac z Apple silicon i kopiujesz pliki między oboma komputerami:** RoamKey. Kopiuje pliki i foldery w obu kierunkach zwykłym kopiowaniem i wklejaniem. W Windows jest to nowość i wymaga więcej testów.
- **Mac z procesorem Intel albo macOS starszy niż 15:** Deskflow, od macOS 12 na Intelu i macOS 13 na Apple silicon[^dreadme]. RoamKey nie ma instalatora dla tych Maców. Lan Mouse ma też pakiet dla Maców z procesorem Intel[^lmreadme].
- **Często kopiujesz długie fragmenty tekstu:** Deskflow. Jego limit schowka to ustawienie liczone w megabajtach[^dconfig]. RoamKey przyjmuje zwykły tekst do 100 MiB na jedno kopiowanie, ale kopiowanie długich tekstów jest w nim nowe i nie zostało jeszcze przetestowane w Windows.
- **Liczą się tylko wskaźnik i klawisze:** Lan Mouse robi to bez schowka[^lmreadme], tak samo edycja Free ShareMouse, do użytku osobistego[^smshop].
- **Komputer służbowy:** RoamKey, Deskflow lub Lan Mouse. Darmowy ShareMouse nie jest przeznaczony do użytku w firmie ani do pracy, na której zarabiasz[^smfreeware].

## Czego można się tu spodziewać po RoamKey

RoamKey to nasz własny program. Jest zmodyfikowaną wersją Mousehop, który sam jest forkiem lan-mouse[^rk]. Oto jego ograniczenia dla tej pary. Obrazy i tekst sformatowany nie są synchronizowane. Nie aktualizuje się sam: każdą nową wersję pobierasz samodzielnie. Wersja 0.19.0 z 2026-12-22 jest jego pierwszym publicznym wydaniem, więc ma znacznie krótszą historię niż Deskflow, który sięga 2001[^dreadme].

W zamian jest mało do ustawiania. Otwierasz go na obu komputerach, wybierasz jako komputer główny ten z klawiaturą i myszą, a drugi przeciągasz do układu. Zwykle nie trzeba wpisywać żadnych adresów, nie ma konta ani płatnej wersji.

![RoamKey: Kliknięcie „Ustaw jako komputer główny”, a potem przeciągnięcie kart dwóch komputerów do układu, gdzie stają się połączonymi kafelkami](/media/setup.en.webp)

[Współdzielenie klawiatury i myszy między Makiem a komputerem z Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) przechodzi przez kolejne kroki, w tym uprawnienia, o które prosi macOS. Instalatory są na [stronie pobierania](/download/).

[^rk]: README RoamKey dla wersji 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; szyfrowanie opisano w przewodniku, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#encryption>.
[^dreadme]: Repozytorium Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repozytorium Deskflow, dokumentacja konfiguracji, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Repozytorium Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repozytorium Lan Mouse, plik licencji, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Strona ShareMouse, sklep z tabelą edycji, <https://www.sharemouse.com/shop/>.
[^smdl]: Strona ShareMouse, strona pobierania, <https://www.sharemouse.com/download/>.
[^smnet]: Dokumentacja ShareMouse, ustawienia sieci, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Strona ShareMouse, warunki edycji Free, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Repozytorium Input Leap, README i informacja o archiwizacji, <https://github.com/input-leap/input-leap>.
[^illicense]: Repozytorium Input Leap, plik licencji, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Repozytorium Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repozytorium Barrier, plik licencji, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, uwagi do wydania v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, instalowanie PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repozytorium PowerToys, plik licencji, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, artykuł 102459 o Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Strona Synergy, strona zakupu, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, strona produktu Flow, <https://www.logitech.com/en-us/software/flow.html>.

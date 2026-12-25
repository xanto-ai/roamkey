---
title: Ustawienia RoamKey i zmiana języka
description: Gdzie w oknie Ustawienia znajduje się każde ustawienie, jak przełączyć interfejs między 18 językami i czego tłumaczenia nie obejmują.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Tytuł tej strony o ustawieniach i języku obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Otwórz **Ustawienia** przyciskiem Ustawienia na pasku nagłówka okna RoamKey. Ustawienia są podzielone na dziewięć grup, od stanu i sekcji Ogólne po Informacje. Aby zmienić język, wybierz go w **Ustawienia › Ogólne › Język**: interfejs przełącza się od razu, bez restartu, a wybór jest zapamiętywany.

## Grupy w Ustawieniach

![Grupa „Ogólne” w oknie Ustawień: język, nazwa w sieci i port, odcisk certyfikatu oraz „Uruchamiaj przy logowaniu”](/media/window-general.en.webp)

Długa strona ustawień z wcześniejszych wersji jest teraz oknem **Ustawienia**. Wszystko nadal tam jest, w tych grupach:

| Grupa | Zawartość |
| --- | --- |
| Stan odczytu i odtwarzania działań klawiatury i myszy | Czy przechwytywanie i emulacja wprowadzania są włączone, z przyciskiem **Włącz ponownie** |
| Ogólne | **Język**, nazwa w sieci i port, odcisk certyfikatu, **Uruchamiaj przy logowaniu** |
| Automatyczne zwalnianie wskaźnika | Próg zwolnienia |
| Połączenia wychodzące | **Dodaj** (przez adres IP) i jeden wiersz na połączenie z jego własnymi opcjami: udostępnianie schowka i plików, Command jako Control, wymagany klawisz modyfikujący przy przejściu, adres połączenia |
| Połączenia przychodzące | **Autoryzuj**, lista autoryzowanych komputerów, **Pytaj przed dołączeniem do komputera głównego** |
| Wykrywanie w sieci | Wykrywanie przez mDNS |
| Prywatność schowka | Wykluczone aplikacje |
| Skrót zwalniania | Kombinacja klawiszy, która zwalnia mysz |
| Informacje | Wersja, kompilacja, kod źródłowy |

Wybranie **Szczegóły…** na kafelku płótna otwiera **Ustawienia** z rozwiniętym wierszem tego komputera.

Te strony wyjaśniają opcje: [Dodaj komputer](/docs/adding-a-computer/) dla **Dodaj** i **Autoryzuj**, [Kto może sterować komputerem](/docs/who-may-control/) dla **Pytaj przed dołączeniem do komputera głównego**, [Jak działa synchronizacja schowka](/docs/clipboard-sync/) dla udostępniania i wykluczonych aplikacji oraz [Plik konfiguracyjny](/docs/configuration/) dla opcji połączenia.

## Zmiana języka

![Okno komputera głównego przełączające się między językami, a potem na tryb ciemny](/media/languages.webp)

Interfejs jest dostępny w 18 językach. Każdy jest wymieniony w wyborze języka pod własną nazwą:

English, 简体中文 (chiński uproszczony), 繁體中文 (chiński tradycyjny), Español (hiszpański), العربية (arabski), Bahasa Indonesia (indonezyjski), Português (Brasil) (portugalski brazylijski), Français (francuski), 日本語 (japoński), Русский (rosyjski), Deutsch (niemiecki), Italiano (włoski), Nederlands (niderlandzki), Polski (polski), Türkçe (turecki), Tiếng Việt (wietnamski), 한국어 (koreański) i हिन्दी (hindi).

Pierwsza pozycja wyboru, **Taki jak w systemie**, jest domyślna.

Wybór jest zapisywany jako `ui_language` w `config.toml`, a powiadomienia wysyłane przez RoamKey używają tego samego języka. Dane wyjściowe wiersza poleceń i dziennik zostają po angielsku.

Arabski jest wyświetlany od prawej do lewej. Płótno układu nie jest odbijane lustrzanie: komputer po prawej nadal jest rysowany po prawej, więc rzeczywiste kierunki pozostają poprawne.

## Jak wybiera Taki jak w systemie

RoamKey przegląda systemową listę preferowanych języków i używa pierwszego, który ma. Jeśli nie ma żadnego z nich, używa angielskiego. Warianty regionalne są przypisywane do języka, do którego należą, a każdy język ma jedno tłumaczenie:

- Portugalski z Portugalii pokazuje portugalski brazylijski. Hiszpański z dowolnego regionu pokazuje jedno hiszpańskie tłumaczenie.
- Chiński z pismem tradycyjnym albo z Tajwanu, Hongkongu lub Makau pokazuje chiński tradycyjny. Każdy inny chiński pokazuje chiński uproszczony.
- Przy językach systemowych szwedzki, a potem niemiecki interfejs jest po niemiecku.

## Znane ograniczenia

- Kilka tekstów pochodzi z GTK i libadwaita i nie podąża za językiem wybranym w RoamKey: menu kontekstowe pól tekstowych (Wytnij, Kopiuj, Wklej, Zaznacz wszystko, Wstaw emoji), podpowiedź „Szukaj” na liście aplikacji, podpowiedź przycisku zamykania powiadomień oraz nazwy przycisków odczytywane przez czytniki ekranu.
- Język jest oferowany tylko wtedy, gdy komputer ma czcionki, które mogą go wyświetlić. Sprawdza się to dla chińskiego, japońskiego, koreańskiego, rosyjskiego, arabskiego i hindi. Jeśli ich brakuje dla języka systemu, RoamKey używa angielskiego.
- Tekst pytań o uprawnienia macOS podąża za językiem systemu, a nie za językiem wybranym w RoamKey.
- Wpis pulpitu Linuksa i informacje w centrum oprogramowania zachowują dotychczasowe języki (angielski, niemiecki i chiński uproszczony).
- Tłumaczenia powstały przy użyciu AI i nie sprawdzili ich rodzimi użytkownicy języków. Automatyczne kontrole obejmują brakujące tłumaczenia, spójność terminów i obcięty tekst, nie to, czy zdanie brzmi naturalnie. Poprawki są mile widziane.

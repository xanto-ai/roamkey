---
title: "RoamKey w 18 językach: interfejs i strona internetowa"
description: W jakich 18 językach mówią RoamKey i jego strona, jak wybierany jest język, jak powstały tłumaczenia i jak zgłosić w nich błąd.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego wpisu obok logo RoamKey
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

Interfejs RoamKey jest dostępny w 18 językach, podobnie jak ta strona. Ten wpis wymienia je, wyjaśnia, jak język jest wybierany w aplikacji i na stronie, i otwarcie mówi, jak powstały tłumaczenia: za pomocą AI, bez sprawdzenia przez native speakerów. Jeśli znajdziesz błąd, daj nam znać; ostatnia sekcja mówi, jak to zrobić.

## Języki

Angielski (English), 简体中文 (chiński uproszczony), 繁體中文 (chiński tradycyjny), Español (hiszpański), العربية (arabski), Bahasa Indonesia (indonezyjski), Português (Brasil) (portugalski brazylijski), Français (francuski), 日本語 (japoński), Русский (rosyjski), Deutsch (niemiecki), Italiano (włoski), Nederlands (niderlandzki), Polski, Türkçe (turecki), Tiếng Việt (wietnamski), 한국어 (koreański) i हिन्दी (hindi).

![Okno komputera głównego przełączające się między językami, a potem na tryb ciemny](/media/languages.webp)

## Jak wybiera aplikacja

Domyślnie aplikacja podąża za systemem. To ustawienie nazywa się **Taki jak w systemie**. RoamKey przegląda listę preferowanych języków systemu i używa pierwszego, który obsługuje. Jeśli nie obsługuje żadnego z nich, używa angielskiego.

Każdy język ma jedno tłumaczenie, więc warianty regionalne korzystają z niego wspólnie:

- Portugalski z Portugalii wyświetla portugalski brazylijski. Hiszpański z dowolnego regionu wyświetla jedno hiszpańskie tłumaczenie.
- Chiński w piśmie tradycyjnym lub z Tajwanu, Hongkongu albo Makau wyświetla chiński tradycyjny. Każdy inny chiński wyświetla chiński uproszczony.
- Jeśli system wymienia na pierwszym miejscu szwedzki, a na drugim niemiecki, interfejs jest po niemiecku.

Aby wybrać język samodzielnie, otwórz **Ustawienia**, przejdź do sekcji Ogólne i zmień **Język**. Interfejs zmienia się od razu, bez ponownego uruchamiania, a wybór jest zapamiętywany. Powiadomienia z RoamKey używają tego samego języka. Dane wyjściowe wiersza poleceń i dziennik pozostają po angielsku.

![Grupa „Ogólne” w oknie Ustawień: język, nazwa w sieci i port, odcisk certyfikatu oraz „Uruchamiaj przy logowaniu”](/media/window-general.en.webp)

Arabski jest wyświetlany od prawej do lewej. Kanwa układu nie jest odbijana lustrzanie: komputer po prawej stronie biurka nadal jest rysowany po prawej.

## Jak wybiera strona

Strony tego serwisu istnieją we wszystkich 18 językach, każda pod własnym adresem. Serwis sam nie przekierowuje Cię do innego języka. Jeśli otworzysz stronę angielską, a Twoja przeglądarka preferuje jeden z pozostałych języków, małe powiadomienie informuje, że strona jest dostępna w Twoim języku, i prowadzi do niej. Możesz zamknąć to powiadomienie, a przeglądarka to zapamięta. Menu języka u góry każdej strony pozwala przełączyć język w dowolnej chwili.

Przetłumaczone artykuły mają używać tych samych słów co interfejs. Przycisk, który w angielskiej aplikacji nazywa się **Discover**, ma w polskim artykule nosić nazwę, jaką ma w polskiej aplikacji.

## Jak powstały tłumaczenia

Tłumaczenia interfejsu i strony zostały wykonane przez AI. Nie sprawdzili ich native speakerzy. W przypadku aplikacji automatyczne kontrole upewniają się, że żadnego tekstu nie brakuje, że terminy są używane spójnie i że żaden tekst nie jest ucięty. Nie potrafią ocenić, czy zdanie brzmi naturalnie.

Zdanie może więc brzmieć sztywno albo zawierać słowo, którego native speaker by nie wybrał. Tam, gdzie przetłumaczona strona tego serwisu różni się od strony angielskiej, obowiązuje strona angielska.

## Co zostaje nieprzetłumaczone

- Kilka tekstów w aplikacji pochodzi z biblioteki interfejsu, a nie z RoamKey, i nie podąża za językiem wybranym w RoamKey: na przykład menu pól tekstowych z poleceniami Wytnij, Kopiuj i Wklej oraz nazwy przycisków odczytywane przez czytniki ekranu.
- Monity o uprawnienia w macOS podążają za językiem systemu.
- Język jest oferowany tylko wtedy, gdy komputer ma czcionki, które potrafią go wyświetlić. Sprawdza się to dla chińskiego, japońskiego, koreańskiego, rosyjskiego, arabskiego i hindi.
- W Linuksie wpis pulpitu istnieje tylko po angielsku, niemiecku i w chińskim uproszczonym.

## Zgłoś błąd

Poprawki są mile widziane.

- Na tej stronie każda przetłumaczona strona ma na dole link: „Znalazłeś błąd w tłumaczeniu? Daj nam znać”. Artykuły mają podobny link pod tekstem.
- W przypadku aplikacji [otwórz zgłoszenie na GitHubie](https://github.com/xanto-ai/roamkey/issues).

Oba prowadzą do systemu zgłoszeń na GitHubie. Napisz, o który język chodzi, gdzie pojawia się tekst i co powinien mówić zamiast tego.

Ustawienie języka i resztę okna Ustawień opisuje strona [Ustawienia i język](/docs/settings-and-language/).

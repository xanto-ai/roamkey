---
title: Ustaw inny komputer jako główny bez utraty układu
description: Kliknij Ustaw ten komputer jako główny na sterowanym komputerze, aby przenieść tam rolę komputera głównego. Co robią pozostałe komputery i co zrobić, gdy komputer główny jest offline.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o zmianie komputera głównego obok logo RoamKey na ciemnym tle
product: 0.19.5
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Na sterowanym komputerze kliknij **Ustaw ten komputer jako główny**. Ten komputer zostaje komputerem głównym, a dotychczasowy komputer główny staje się sterowanym. Układ pozostaje taki sam: wszystkie komputery zachowują swoje położenie względem siebie. Pozostałe komputery same przechodzą do nowego komputera głównego.

![Sterowany komputer zostaje komputerem głównym jednym kliknięciem i pokazuje ten sam układ](/media/handover.en.webp)

## Co robią pozostałe komputery

Dotychczasowy komputer główny informuje pozostałe komputery przez swoje szyfrowane połączenia i tylko te komputery, które do niego należą. Dołączają one do nowego komputera głównego bez pytania, pod dwoma warunkami: nowy komputer główny jest w zapisanym przez nie układzie, a Ty nie nacisnąłeś na nich **Rozłącz**.

- Komputer z włączoną opcją **Pytaj przed dołączeniem do komputera głównego** pyta zamiast tego: „Komputer główny przekazał rolę komputerowi «…». Dołączyć do niego?”, z nazwą nowego komputera głównego między cudzysłowami.
- Komputer, który wtedy był offline, dołącza, gdy wróci.

![Pytanie na sterowanym komputerze po tym, jak jego komputer główny przekazał rolę innemu komputerowi, z przyciskami „Nie dołączaj” i „Dołącz”](/media/window-handed-over.en.webp)

## Które komputery uznaje się za dopuszczone

Komputery, które już były w układzie, są na nowym komputerze głównym traktowane jako dopuszczone. Nie pokazują „Czeka na dodanie”, łączą się od razu i zajmują swoje dawne komórki.

Komputery, które pojawią się po przekazaniu roli, czekają na dodanie jak zwykle i przeciągasz je do układu. Zobacz [Dodaj komputer](/docs/adding-a-computer/).

## Gdy dotychczasowy komputer główny jest offline

Gdy dotychczasowy komputer główny jest offline, przycisk jest wyłączony i pokazuje „Komputer główny jest offline. Najpierw się rozłącz, a potem ustaw ten komputer jako główny”.

1. Naciśnij **Rozłącz**.
2. Naciśnij **Ustaw jako komputer główny**.

![Okno sterowanego komputera, którego komputer główny jest offline](/media/window-host-offline.en.webp)

To nie jest przekazanie roli, więc pozostałe komputery trzeba ponownie dodać na nowym komputerze głównym.

## Inne komunikaty

- „Nie udało się przejąć roli: komputer główny nie odpowiedział”
- „Nie udało się przejąć roli: komputer główny odmówił”
- „Na komputerze głównym działa starsza wersja RoamKey, która nie potrafi przekazać roli”
- „Komputer główny przekazuje rolę innemu komputerowi”

## Ograniczenia

Komputer z wersją sprzed planszy układu nie może przejąć roli komputera głównego ani jej oddać. Pozostałe ograniczenia układu wymienia strona [Ułóż swoje komputery](/docs/arranging-computers/#limits).

Co robi sterowany komputer, gdy pojawi się inny komputer główny bez przekazania roli, opisuje strona [Kto może sterować komputerem](/docs/who-may-control/).

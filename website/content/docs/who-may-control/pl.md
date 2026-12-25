---
title: Kto może sterować komputerem i kiedy najpierw pyta
description: Kiedy komputer sam dołącza do komputera głównego, kiedy najpierw pyta Ciebie, co robi Rozłącz i co się dzieje, gdy komputer główny przechodzi offline lub się zmienia.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tej strony o dołączaniu do komputera głównego obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Komputer sam dołącza do komputera głównego tylko w jednej sytuacji: nigdy wcześniej nie dołączył do komputera głównego, widzi dokładnie jeden i od uruchomienia RoamKey nie widział żadnego innego. W każdej innej sytuacji pyta Ciebie albo nic nie robi. Komputer, który już dołączył do komputera głównego, przyjmuje tylko ten komputer główny.

![Okno sterowanego komputera: połączonego ze swoim komputerem głównym, z przyciskami „Rozłącz” i „Ustaw ten komputer jako główny”](/media/window-member.en.webp)

## Co się dzieje w każdej sytuacji

Tabela opisuje komputer, który byłby sterowany. W komunikatach NAME oznacza nazwę komputera głównego.

| Sytuacja | Co się dzieje |
| --- | --- |
| Nigdy nie dołączył do komputera głównego, widzi dokładnie jeden i od uruchomienia RoamKey nie widział innego | Dołącza do tego komputera głównego automatycznie, po obserwacji przez około 3 sekundy na wypadek, gdyby w tym samym momencie pojawił się inny komputer główny. |
| Nigdy nie dołączył do komputera głównego, widzi dokładnie jeden, ale od uruchomienia RoamKey widział dwa lub więcej | Nie dołącza sam. Pyta, tak jak o nowy komputer główny, gdy **Pytaj przed dołączeniem do komputera głównego** jest włączone: „Komputer «NAME» chce sterować tym komputerem. Dołączyć do niego zamiast do dotychczasowego?” z przyciskami **Dołącz** i **Nie dołączaj**. |
| Nigdy nie dołączył do komputera głównego i widzi kilka | Wypisuje je („W pobliżu jest kilka komputerów głównych. Wybierz jeden”) i czeka, aż wybierzesz jeden przyciskiem **Dołącz**. Jeśli odrzucisz jeden, pozostałe nadal nie są dołączane automatycznie. |
| Wcześniej dołączył do komputera głównego | Przyjmuje tylko ten komputer główny. Gdy komputer główny wróci, połączenie wznawia się samo. |
| Pojawia się inny komputer główny | Nie dołącza. Pyta: „Komputer «NAME» chce sterować tym komputerem. Dołączyć do niego zamiast do dotychczasowego?” z przyciskami **Dołącz** i **Nie dołączaj**. Jeśli dołączysz, poprzedni komputer główny od razu traci dostęp. **Nie dołączaj** jest pamiętane do restartu RoamKey. |
| **Pytaj przed dołączeniem do komputera głównego** jest włączone | O każdy nowy komputer główny pyta najpierw. Komputery główne, do których już należy, łączą się ponownie bez pytania. |
| Naciśnięto **Rozłącz** | Komputer główny od razu traci dostęp, a komputer wraca na ekran początkowy. Nigdy nie łączy się ponownie sam: gdy ten komputer główny jest w sieci, ekran początkowy oferuje „Połącz ponownie z komputerem «NAME»”, a dopiero kliknięcie tego przywraca połączenie. Kliknięcie **Ustaw jako komputer główny** na tym komputerze również kończy stan rozłączenia. |

![Pytanie zadawane przez komputer, zanim dołączy do komputera głównego, do którego nie należy, z przyciskami „Nie dołączaj” i „Dołącz”](/media/window-stranger-host.en.webp)

## Pytaj przed dołączeniem do komputera głównego

Przełącznik **Pytaj przed dołączeniem do komputera głównego** jest w **Ustawieniach**, w grupie Połączenia przychodzące. Włącz go, jeśli komputer nigdy nie ma dołączać do nowego komputera głównego bez Twojej odpowiedzi. Dopóki nie odpowiesz, komputer nie jest pokazywany w oknie tamtego komputera głównego.

![Przełącznik „Pytaj przed dołączeniem do komputera głównego” w oknie Ustawień, włączony](/media/window-ask-before.en.webp)

Zapis komputerów głównych, które komputer widział, jest przechowywany tylko podczas działania RoamKey. Powód wyjaśniono w [Jak RoamKey szyfruje połączenie](/docs/encryption/#how-a-computer-decides-to-join).

## Gdy komputer główny przechodzi offline lub przestaje być komputerem głównym

Jeśli komputer główny znika z sieci, bo został zakończony lub uśpiony, sterowany komputer zostaje na swoim ekranie i pokazuje „Komputer główny jest offline”. Sam wraca do pracy, gdy komputer główny wróci.

Jeśli komputer główny przestaje być komputerem głównym, komputer wraca na ekran początkowy, ale nadal go pamięta i dołącza do niego ponownie, gdy ten znów zostanie komputerem głównym.

## Dwa komputery główne naraz

Komputer, który sam jest komputerem głównym, nigdy nie dołącza do innego komputera głównego. Jeśli dwa komputery zostaną ustawione jako główne mniej więcej w tym samym czasie, oba pozostają komputerami głównymi, a pozostałe pytają Ciebie o wybór.

![Okno komputera, który widzi w pobliżu dwa komputery główne i pyta, do którego dołączyć](/media/window-choose-host.en.webp)

Aby celowo przenieść rolę komputera głównego z jednego komputera na inny, zobacz [Ustaw inny komputer jako główny](/docs/changing-the-host/). Jak komputer główny traktuje komputer, który się ogłasza, opisano w [Dodaj komputer](/docs/adding-a-computer/).

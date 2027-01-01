---
title: RoamKey 0.19.5
description: Odzyskaj sterowanie komputerem Mac po ponownym uruchomieniu usługi ekranu i trzymaj wskaźnik na rzeczywistych ekranach zamiast na niewidocznych ekranach wirtualnych.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Napis RoamKey 0.19.5 obok logo RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 wydano 2026-12-30. Ta wersja naprawia dwa problemy macOS, przez które sterowany Mac mógł stać się niedostępny albo wskaźnik mógł trafić na ekran, którego nie było widać. Poprzednią wersją publiczną była 0.19.2.

![Okno sterowanego Maca pokazuje Studio Mac połączony z MacBookiem oraz przyciski Disconnect i Make This the Host Instead](/media/window-member.en.webp)

## Mac znów można sterować po ponownym uruchomieniu usługi ekranu

Jeśli ekran Maca zrobił się czarny, a macOS poprosił o hasło bez ponownego uruchomienia Maca, RoamKey mógł działać dalej bez działającego połączenia z ekranem tego Maca. Wskaźnik nie chciał wtedy na niego wejść, a zakończenie RoamKey lub zainstalowanie nowszej wersji nie zastępowało pozostałego procesu w tle.

W wersji 0.19.5 proces w tle kończy się razem z aplikacją, która go uruchomiła. Przy starcie RoamKey zastępuje również proces, który pozostał. Zainstaluj tę wersję na Macu, do którego przesuwasz wskaźnik, szczególnie jeśli ten Mac miał opisany problem.

## Wskaźnik pozostaje na widocznych ekranach

Niektóre programy do zdalnego sterowania dodają obok monitora wirtualny ekran. Wcześniejsze wersje RoamKey mogły wysłać tam wskaźnik, gdzie kliknięcia działały, ale nic nie było widać. RoamKey 0.19.5 używa zamiast tego rzeczywistych ekranów i ekranów AirPlay. Mac bez monitora nadal używa swojego ekranu wirtualnego, więc można nim sterować.

## Zaktualizuj każdy komputer

Zainstaluj 0.19.5 na wszystkich komputerach, aby działały w tej samej wersji. Ta wersja nie zmienia zachowania Windows, ale jedna wersja na wszystkich komputerach zapobiega różnicom między hostem a komputerami, którymi steruje.

Instalator macOS jest poświadczony notarialnie przez Apple. Instalator Windows, główny program i deinstalator są podpisane i mają znacznik czasu. Pobierz instalatory ze [strony pobierania](/download/) albo zobacz [wydanie na GitHubie](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Ustawienia i połączenia zostają zachowane po zainstalowaniu tej wersji na poprzedniej.

[^release]: Informacje o wydaniu i pliki RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.

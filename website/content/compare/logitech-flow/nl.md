---
title: RoamKey en Logitech Flow vergeleken
description: Logitech Flow werkt met Flow-compatibele Logitech-muizen op Windows en macOS. Hoe het zich verhoudt tot RoamKey, dat het toetsenbord en de muis van één computer deelt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow is een functie van de app Logi Options+. Het verplaatst een door Flow ondersteunde Logitech-muis, en een door Flow ondersteund Logitech-toetsenbord erbij, tussen computers met Windows of macOS[^flow]. RoamKey is een gratis programma dat het toetsenbord en de muis deelt die op één computer, de hoofdcomputer, zijn aangesloten, en ook op Linux draait. Logitech Flow is voor mensen die al compatibele Logitech-apparaten hebben en twee of drie computers[^lplus]. RoamKey is voor mensen zonder door Flow ondersteunde apparaten, met een Linux-computer of met meer computers.

![RoamKey: Een gewone muis, een verticale muis en een touchpad wisselen elkaar af, en met elk ervan steekt de aanwijzer over naar de andere computer](/media/any-mouse.webp)

## Naast elkaar

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. | Prijs: Niet geverifieerd. De productpagina biedt de download aan en noemt er geen prijs voor. Een Flow-compatibele Logitech-muis is nodig[^flow]. Licentievoorwaarden: Niet geverifieerd. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd, voor Wayland-bureaubladen; onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | De Flow-pagina noemt Windows 10 en hoger en macOS 14 en hoger[^flow]. Logi Options+ heeft geen Linux-build: "There is currently no native Linux build."[^lplus] |
| Account of speciale hardware | Geen account. RoamKey deelt het toetsenbord en de muis die op de hoofdcomputer zijn aangesloten. Geen limiet op het aantal computers. | Een door Flow ondersteunde Logitech-muis, met elke computer gekoppeld op een eigen kanaal; voor het toetsenbord erbij een door Flow ondersteund Logitech-toetsenbord; Logi Options+ op elke computer, allemaal op hetzelfde netwerk[^flow]. Tot drie computers[^lplus]: twee of drie, afhankelijk van hoeveel Easy-Switch-apparaten de muis ondersteunt[^lold], en de productpagina spreekt van twee[^flow]. Inloggen met een Logi ID wordt aanbevolen om instellingen te back-uppen, en het offline installatieprogramma bevat Flow niet, dat Logitech rekent tot de functies die van de cloud afhangen[^lplus]. Of Flow inloggen vereist: Niet geverifieerd. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Tekst, afbeeldingen en bestanden kunnen tussen de computers worden overgebracht door te kopiëren en te plakken[^flow]. Bestanden van de ene computer naar de andere slepen wordt niet ondersteund, volgens een artikel over de eerdere Logitech Options-software dat voor het laatst in oktober 2022 is bewerkt[^lold]. Of dit nog geldt voor Logi Options+: Niet geverifieerd. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. | Het artikel over de eerdere Logitech Options-software zegt dat de computers een beveiligd peernetwerk opzetten op TCP-poort 59866 en dat al het verkeer dat erover wordt verstuurd, versleuteld is[^lold]. Of deze bewering ook voor Logi Options+ geldt: Niet geverifieerd. |
| Installatie | Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling, naar de plek waar hij op je bureau staat. | Volgens het artikel over de eerdere Logitech Options-software: computers die met dezelfde muis zijn gekoppeld, worden automatisch gevonden, een cloudservice van Logitech helpt computers achter een router of firewall te vinden, de eerste verbinding heeft internettoegang nodig en de computers worden in de interface op positie gesleept[^lold]. Het artikel over Logi Options+ vraagt om exact hetzelfde wifi- of bedrade subnet en zegt dat Flow pauzeert terwijl een computer slaapt of het vergrendelscherm toont[^lplus]. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. | Het ondersteuningsartikel over Logi Options+ is voor het laatst bewerkt op 2026-11-26[^lplusapi]. Huidige versie en releasedatum van Logi Options+: Niet geverifieerd. |

## Wanneer Logitech Flow de betere keuze is

- **Je gebruikt al Flow-compatibele Logitech-apparaten.** Met een door Flow ondersteunde muis, zoals de MX-muizen die de productpagina laat zien, is Logitech Flow in drie stappen ingesteld: installeer Logi Options+ op elke computer, koppel de muis met elk ervan en verbind ze met hetzelfde netwerk[^flow].
- **Je kopieert afbeeldingen tussen computers.** Logitech Flow brengt tekst, afbeeldingen en bestanden over door te kopiëren en te plakken[^flow]. RoamKey synchroniseert platte tekst en bestanden, geen afbeeldingen.
- **Je computers draaien alleen Windows en macOS, en het zijn er twee of drie.** Logitech beschrijft Flow als het besturen van maximaal drie Windows- en macOS-computers op hetzelfde lokale netwerk[^lplus].
- **Je Mac draait macOS 14.** De pagina van Logitech Flow noemt macOS 14 en hoger[^flow]. Het installatieprogramma van RoamKey vereist macOS 15 of hoger op Apple silicon.

## Wanneer RoamKey de betere keuze is

- **Je hebt geen door Flow ondersteunde apparaten.** RoamKey deelt het toetsenbord en de muis die op de hoofdcomputer zijn aangesloten, en die blijven met die ene computer verbonden.
- **Er staat een Linux-computer op het bureau.** RoamKey wordt op Linux vanuit de broncode gebouwd en ondersteunt Wayland-bureaubladen. Logi Options+ heeft geen Linux-build[^lplus].
- **Je hebt meer dan drie computers.** RoamKey heeft geen limiet op het aantal computers. Je plaatst ze op een canvas, aan elke zijde, en de aanwijzer kan er meerdere achter elkaar oversteken.
- **Je wilt dat alles op het lokale netwerk blijft.** RoamKey heeft geen account en werkt alleen op het lokale netwerk, zonder server ertussen.
- **Je wilt de broncode lezen.** RoamKey is vrije software onder de licentie GPL-3.0-or-later en de code is openbaar.

RoamKey heeft eigen beperkingen: afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd, en het kopiëren van bestanden van en naar Windows is nieuw.

## Overstappen

Met RoamKey blijven het toetsenbord en de muis met één computer, de hoofdcomputer, verbonden, en RoamKey brengt hun invoer via het lokale netwerk naar de andere.

1. Installeer RoamKey op elke computer via de [downloadpagina](/download/).
2. Laat het toetsenbord en de muis aangesloten op de computer waaraan je het meest zit. Klik daar op **Instellen als hoofdcomputer**.
3. Sleep elk van de andere computers naar de opstelling, naar de plek waar hij op je bureau staat.

![Het RoamKey-venster voordat er iets is verbonden: de naam en het adres van de computer en de knop “Instellen als hoofdcomputer”](/media/window-home.en.webp)

[Aan de slag](/docs/getting-started/) beschrijft elke stap, en [De hoofdcomputer wisselen](/docs/changing-the-host/) laat zien hoe een andere computer de rol overneemt. De andere programma’s staan in het [overzicht](/compare/software-kvm-overview/).

[^flow]: Logitech, productpagina van Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, artikel over Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, artikel "Logitech Flow" over de eerdere Logitech Options-software, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; de datum van de laatste bewerking staat in de interface van het helpcentrum, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, hetzelfde artikel over Logi Options+ via de interface van het helpcentrum, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.

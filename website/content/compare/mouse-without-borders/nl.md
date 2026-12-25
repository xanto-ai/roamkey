---
title: "Mouse Without Borders en een Mac: hoe RoamKey zich verhoudt"
description: Mouse Without Borders is onderdeel van PowerToys, waarvan de vereisten alleen Windows noemen. Hoe het zich verhoudt tot RoamKey op macOS, Windows en Linux, met bronnen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders is een hulpmiddel in Microsoft PowerToys, een set gratis open-sourcehulpprogramma’s van Microsoft[^pt]. Het bestuurt tot vier computers met één toetsenbord en muis[^mwb], en de systeemvereisten van PowerToys noemen alleen Windows[^ptinstall]. RoamKey draait op macOS, Windows en Linux. Draait elke computer op het bureau Windows en zijn het er vier of minder, dan past Mouse Without Borders goed[^mwb]. RoamKey is voor bureaus waar ook een Mac of een Linux-computer staat, of meer dan vier computers.

![RoamKey: De aanwijzer gaat van een Mac naar een Windows-computer, daar wordt met hetzelfde toetsenbord tekst getypt, en de aanwijzer gaat terug](/media/mac-windows.webp)

## Naast elkaar

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. | Gratis en open source, als onderdeel van Microsoft PowerToys[^pt]. PowerToys valt onder de MIT License[^ptlicense]. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd, voor Wayland-bureaubladen; onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | Windows 11, of Windows 10 versie 2004 (20H1, build 19041) of nieuwer, op een x64- of ARM64-processor. De vereisten noemen alleen Windows; de pagina noemt macOS of Linux niet[^ptinstall]. |
| Account of speciale hardware | Geen account. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten. Geen limiet op het aantal computers. | Of een account nodig is: Niet geverifieerd; de pagina noemt er geen. Twee computers worden gekoppeld met een beveiligingssleutel: die wordt op de ene computer gegenereerd en op de andere ingevoerd, samen met de naam van de eerste computer. Tot vier computers[^mwb]. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen van elke grootte op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Het klembord wordt gedeeld en bestanden worden tussen de machines overgebracht. Bestanden worden via het klembord gekopieerd, met een limiet van 100 MB. Kopiëren en plakken werkt met één bestand, en slepen en neerzetten ook, dat niet werkt met netwerkbestanden. Mappen en meerdere bestanden moeten eerst in een zipbestand worden gezet[^mwb]. Afbeeldingen via het klembord: Niet geverifieerd. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. | Niet geverifieerd. De documentatie beschrijft een beveiligingssleutel en zegt niet of de verbinding is versleuteld[^mwb]. |
| Installatie | Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling, naar de plek waar hij op je bureau staat. | In de instellingen van PowerToys. Je voert de naam van de andere computer en de beveiligingssleutel met de hand in en sleept dan de apparaatpictogrammen op volgorde; de indeling is één rij of een raster van 2 bij 2. Het kan als service worden geïnstalleerd, zodat het ook het vergrendelscherm en programma’s met verhoogde rechten bestuurt; Microsoft waarschuwt dat dit extra beveiligingsrisico meebrengt[^mwb]. Automatische detectie: Niet geverifieerd. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. RoamKey werkt zichzelf niet bij. | De nieuwste release van PowerToys is “Release v0.103.3551”, gepubliceerd op 2026-12-22[^ptlatest]. De repository is niet gearchiveerd en de laatste push is van 2026-12-24[^ptrepo]. De documentatiepagina is voor het laatst bijgewerkt op 2026-06-13[^mwb]. |

## Wanneer Mouse Without Borders de betere keuze is

- **Elke computer draait Windows.** Mouse Without Borders komt van Microsoft, kost niets en is onderdeel van PowerToys[^pt].
- **Je wilt op alle computers tegelijk typen.** Een sneltoets stuurt dezelfde invoer naar elke computer, en een andere sneltoets vergrendelt ze allemaal[^mwb].
- **Je hebt het vergrendelscherm of programma’s met verhoogde rechten nodig.** Als service geïnstalleerd bestuurt Mouse Without Borders het vergrendelscherm en programma’s met verhoogde rechten[^mwb].
- **Je hebt een Windows-pc met een ARM64-processor.** PowerToys noemt x64 en ARM64[^ptinstall]. Het installatieprogramma van RoamKey voor Windows is een x64-build.
- **Je blijft binnen vier computers en één bestand per keer.** Binnen die grenzen zijn het klembord en losse bestanden tot 100 MB gedekt[^mwb].

## Wanneer RoamKey de betere keuze is

- **Er staat een Mac of een Linux-computer op het bureau.** RoamKey heeft installatieprogramma’s voor macOS en Windows en wordt op Linux vanuit de broncode gebouwd. Eén toetsenbord en muis werken dan op alle drie de systemen. De tutorial [Eén toetsenbord en muis delen tussen een Mac en een Windows-pc](/guides/share-keyboard-and-mouse-between-mac-and-windows/) toont de installatie.
- **Je hebt meer dan vier computers.** RoamKey heeft geen limiet op het aantal computers. Je plaatst ze op een canvas, aan elke zijde, en de aanwijzer kan er meerdere achter elkaar oversteken.
- **Je kopieert mappen of veel bestanden.** Tussen macOS en Windows kopieert RoamKey één bestand of veel, en hele mappen, van elke grootte; ze worden verstuurd als je plakt. Op Windows is dit nieuw en moet het nog beter getest worden. Zie [Bestanden kopiëren](/docs/copying-files/).
- **Je wilt weten dat de verbinding versleuteld is.** RoamKey versleutelt toetsenbord- en muisinvoer altijd met DTLS en bestanden met TLS, en elke computer heeft een eigen certificaat.
- **Je wilt geen namen en sleutels intypen.** De hoofdcomputer vindt de andere computers zelf op het lokale netwerk, en een nieuwe computer krijgt niets totdat je hem naar de opstelling sleept.

RoamKey heeft eigen beperkingen: afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd, en het kopiëren van bestanden van en naar Windows is nieuw.

## Overstappen

Draait elke computer Windows en doet de huidige opstelling wat je nodig hebt, dan hoef je niets te veranderen. Komt er een Mac bij op het bureau, dan komt RoamKey op elke computer, ook op de Windows-pc’s.

1. Download de installatieprogramma’s van de [downloadpagina](/download/). Het installatieprogramma voor Windows heeft geen beheerdersrechten nodig. Heeft Windows Firewall bij de eerste start nog geen regel voor RoamKey, dan vraagt RoamKey één keer om bevestiging als beheerder en voegt er een toe.
2. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer** en sleep dan elk van de andere naar de opstelling. Op een Mac vraagt macOS eerst om Toegankelijkheid en Invoer vastleggen toe te staan.

![RoamKey: Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

[Aan de slag](/docs/getting-started/) heeft elke stap, en het [overzicht](/compare/software-kvm-overview/) noemt de andere programma’s.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, PowerToys installeren, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repository van PowerToys, licentiebestand, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub-interface, nieuwste release van PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: GitHub-interface, repository van PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.

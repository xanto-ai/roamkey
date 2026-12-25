---
title: RoamKey en Deskflow vergeleken
description: RoamKey en Deskflow zijn allebei gratis en open source. Deze pagina vergelijkt systemen, klembord, versleuteling, installatie en onderhoud, met bronnen voor Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey en Deskflow zijn allebei gratis open-sourceprogramma’s die één toetsenbord en muis delen, en Deskflow versleutelt, net als RoamKey, de verbinding standaard[^dreadme]. Het belangrijkste verschil is bereik tegenover installatie. Deskflow noemt meer systemen, waaronder FreeBSD en Intel-Macs, en vermeldt netwerkcompatibiliteit met Input Leap, Barrier en Synergy 1[^dreadme]. RoamKey vindt de andere computers zelf en heeft ondertekende installatieprogramma’s voor macOS en Windows. Deskflow is voor mensen die die systemen of die compatibiliteit nodig hebben. RoamKey is voor mensen met Macs, Windows-pc’s en Wayland-Linux-bureaubladen die geen adressen willen intypen.

![RoamKey: De aanwijzer gaat van een Mac naar een Windows-computer, daar wordt met hetzelfde toetsenbord tekst getypt, en de aanwijzer gaat terug](/media/mac-windows.webp)

## Naast elkaar

| | RoamKey | Deskflow |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. Geen betaald niveau. | Gratis en open source, onder GPL-2.0 met een OpenSSL-uitzondering[^dreadme]. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd: GNOME 45 of hoger, KDE Plasma 6.1 of hoger en de meeste compositors op basis van wlroots. Onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | Windows 10 v1809 of hoger. macOS 13 of hoger voor de builds van het project voor Apple silicon; macOS 12 of hoger voor Intel-Macs of lokale builds. Linux heeft libei 1.3+ en libportal 0.8+ nodig voor de server en de client, en Qt 6.7+ voor de interface; voor systemen die hier niet aan voldoen, stelt de README Flatpak voor. FreeBSD wordt officieel ondersteund. Wayland wordt ondersteund, met de opmerking “Some features may be unavailable or broken on Wayland”[^dreadme]. |
| Account of speciale hardware | Geen account. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten. | Niet geverifieerd. De pagina’s die we lazen, noemen geen account en geen speciale hardware. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Klembord delen wordt ondersteund[^dreadme]. Een instelling beperkt de grootte van het klembord, in megabytes, en een andere zet het delen van het klembord uit[^dconfig]. De notities van v1.27.0 noemen klembordondersteuning voor Wayland[^d127]. Welke indelingen, zoals tekst en afbeeldingen: Niet geverifieerd. Bestanden kopiëren of slepen: Niet geverifieerd. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. Elke computer heeft een eigen certificaat. | TLS-versleuteling staat standaard aan[^dreadme]. De instelling `tlsEnabled` heeft de standaardwaarde `true`[^dconfig]. |
| Installatie | Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling. De installatieprogramma’s zijn ondertekend en de macOS-app is door Apple genotariseerd. | Een interface en een configuratiebestand in platte tekst; de client krijgt het IP-adres of de hostnaam van de server[^dconfig]. Geen automatische detectie, en het project is niet van plan er een te ontwikkelen, volgens een wikipagina die als juist per oktober 2024 is gemarkeerd[^forks]. Het kan vanaf de opdrachtregel draaien zonder de interface[^dwiki]. De README zegt dat macOS niet-ondertekende apps als beschadigd meldt, omdat het project geen Apple-certificaat voor notarisatie gebruikt, en dat Windows de Microsoft Visual C++ Redistributable apart geïnstalleerd nodig heeft[^dreadme]. De computers schikken door te slepen: Niet geverifieerd. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. RoamKey werkt zichzelf niet bij. | Nieuwste release v1.27.0, gepubliceerd op 2026-10-01[^dlatest]. Een doorlopende prerelease-build, “Continuous v1.27.0.38”, heeft de datum 2026-12-23[^dreleases]. De repository is niet gearchiveerd en de laatste push is van 2026-12-23[^drepo]. |

## Wanneer Deskflow de betere keuze is

- **Je hebt een systeem nodig dat RoamKey niet dekt.** Deskflow noemt Windows, macOS, Linux en van BSD afgeleide systemen, ondersteunt FreeBSD officieel en ondersteunt Intel-Macs vanaf macOS 12[^dreadme]. RoamKey heeft alleen installatieprogramma’s voor Macs met Apple silicon en 64-bits Windows.
- **Sommige van je computers draaien al een verwant programma.** Deskflow vanaf v1.17.0.96 is netwerkcompatibel met Input Leap, Barrier en Synergy 1; Synergy 3 is nog niet compatibel[^dreadme]. Met RoamKey moet elke computer RoamKey draaien.
- **Je wilt op Linux niet vanuit de broncode bouwen.** Voor Linux-systemen die niet aan de bibliotheekvereisten voldoen, stelt de README van Deskflow de Flatpak voor[^dreadme]. RoamKey heeft nog geen Linux-pakket.
- **Je wilt de klembordlimiet zelf instellen.** Deskflow heeft een instelling voor de limiet van de klembordgrootte, geteld in megabytes[^dconfig]. In RoamKey ligt de limiet voor tekst vast op 100 MiB per keer kopiëren, en langere tekst wordt niet verstuurd.
- **Je hecht waarde aan een lange geschiedenis.** Deskflow werd in 2001 voor het eerst gemaakt als Synergy door Chris Schoeneman[^dreadme]. Het is het officiële upstreamproject van Synergy, dat het sponsort door code bij te dragen en financiële steun te geven[^drel].

## Wanneer RoamKey de betere keuze is

- **Je wilt geen adressen intypen.** In RoamKey vindt de hoofdcomputer de andere computers zelf op het lokale netwerk, en een nieuwe computer krijgt niets totdat je hem naar de opstelling sleept. Volgens zijn wiki heeft Deskflow geen automatische detectie[^forks].
- **Je wilt installatieprogramma’s die zonder extra stappen openen.** De RoamKey-app voor macOS is ondertekend met een Developer ID en door Apple genotariseerd, en het installatieprogramma voor Windows is ondertekend en heeft geen beheerdersrechten nodig. Zie voor Deskflow de opmerkingen over notarisatie en over de Visual C++ Redistributable in zijn README[^dreadme].
- **Je Linux-bureaubladen draaien Wayland.** RoamKey kan onder Wayland op GNOME 45 of hoger, KDE Plasma 6.1 of hoger en de meeste compositors op basis van wlroots besturen en bestuurd worden, en klembordtekst werkt er. De README van Deskflow zegt dat Wayland wordt ondersteund en dat sommige functies op Wayland mogelijk niet beschikbaar of kapot zijn[^dreadme]. RoamKey heeft zelf beperkingen op Linux: nog geen bestanden kopiëren, en noch lange tekst, noch het schikken van meerdere computers is er getest.

![RoamKey: Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

## Overstappen

Deskflow wordt ingesteld met een server en clients, en elke client krijgt het adres van de server[^dconfig]. RoamKey heeft geen adressen om in te voeren: je kiest de hoofdcomputer, de computer met het toetsenbord en de muis, en die vindt de andere.

1. Installeer RoamKey op elke computer, via de [downloadpagina](/download/) of, op Linux, door [te bouwen vanuit de broncode](/docs/building-from-source/).
2. Volg [Aan de slag](/docs/getting-started/): **Instellen als hoofdcomputer**, en sleep dan de andere erin.

Wordt een computer niet gevonden, dan kan RoamKey hem ook via het IP-adres toevoegen; zie [Een computer toevoegen](/docs/adding-a-computer/). De andere programma’s staan in het [overzicht](/compare/software-kvm-overview/).

[^dreadme]: Repository van Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repository van Deskflow, configuratiedocumentatie, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, releasenotities van v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki van Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki van Deskflow, startpagina, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki van Deskflow, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: GitHub-interface, nieuwste release van Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: GitHub-interface, releases van Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: GitHub-interface, repository van Deskflow, <https://api.github.com/repos/deskflow/deskflow>.

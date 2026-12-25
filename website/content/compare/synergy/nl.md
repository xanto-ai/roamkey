---
title: RoamKey en Synergy vergeleken
description: Hoe RoamKey en Synergy verschillen in prijs, licentie, systemen, klembord, bestanden, versleuteling en installatie, met een bron bij elke bewering over Synergy.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy is een commercieel programma dat één toetsenbord en muis tussen computers deelt. Het wordt verkocht als drie producten, Synergy 1, Synergy 3 en Synergy 4 Dragon, en elk heeft niveaus die het aantal computers en een deel van de functies bepalen[^features]. RoamKey is vrije software met één download en zonder niveaus. Synergy is voor mensen die een bedrijf willen dat elke release test en klantenondersteuning biedt, of die een Linux-distributie met langetermijnondersteuning draaien[^sdeskflow]. RoamKey is voor mensen die een gratis, open-sourceprogramma willen voor Macs, Windows-pc’s en Wayland-Linux-bureaubladen, met altijd aanstaande versleuteling.

Een opmerking over namen: het bedrijf heette een aantal jaren Symless en veranderde zijn naam in juli 2026 terug in Synergy[^about]. De website staat nog op symless.com, en de voettekst noemt Synergy App Ltd[^shome]. De downloadpagina noemt het derde product “Synergy 4 Dragon Beta”[^sdownload].

![RoamKey: Drie computers met drie toetsenborden en drie muizen; twee van de sets verdwijnen van het bureau, en één is genoeg voor alle drie de computers](/media/one-desk.webp)

## Naast elkaar

| | RoamKey | Synergy |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. Geen betaald niveau en geen limiet op het aantal computers. | Betaald. Een persoonlijke licentie is een eenmalige betaling[^purchase]. Prijzen zoals getoond op 2026-12-24 aan een bezoeker uit de Verenigde Staten, in Amerikaanse dollars: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. Op 2026-12-25 bood de pagina sommige bezoekers ook een abonnement aan van $5 per maand dat alle Synergy-producten omvat[^purchase]. Prijzen van Synergy 4 Dragon: Niet geverifieerd. De pagina kiest de valuta op basis van het land van de bezoeker, dus prijzen verschillen per regio[^purchase]. Het niveau bepaalt het aantal computers: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Licentie: Synergy vermeldt dat Synergy 1, en de Core in Synergy 3 en Synergy 4, onder de GPL 2.0 vallen[^sdeskflow]; de wiki van Deskflow, in een lijst die als juist per oktober 2024 is gemarkeerd, noemt Synergy 3 propriëtair[^forks]. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd: GNOME 45 of hoger, KDE Plasma 6.1 of hoger en de meeste compositors op basis van wlroots. Onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | Windows 10 en later: x64 en Arm voor Synergy 1, x64 voor Synergy 3 en Synergy 4 Dragon. macOS 12 en later op Apple silicon en Intel voor alle drie. Linux: Synergy 1 noemt het breedste bereik, waaronder Rocky 8 en Ubuntu 22.04, op x64 en Arm; Synergy 3 noemt deb, rpm, Arch en Flatpak, op x64 en Arm; Synergy 4 Dragon noemt Debian 13, Fedora 43 en later, Ubuntu 26.04 en Arch, op x64[^features]. Alle drie werken op Wayland en op X11[^sdeskflow]. De aankooppagina noemt ook Raspberry Pi OS[^purchase]. |
| Account of speciale hardware | Geen account en geen licentiesleutel. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten, en de computers zitten op hetzelfde lokale netwerk. | De systeemvereisten op de aankooppagina: de computers zitten op hetzelfde netwerk en elk heeft een eigen scherm. Een internetverbinding is niet vereist voor gebruik. Een persoonlijke licentie wordt geactiveerd de eerste keer dat het programma als server of als client start; voor offline netwerken biedt het account een offline serienummer[^purchase]. Synergy 4 Dragon zit in de vroege toegang en heeft in die tijd geen activering[^features]. De downloadpagina heeft een inlogmogelijkheid om uit te zoeken welk product je bezit[^sdownload]. Of je ingelogd moet zijn om het programma te draaien: Niet geverifieerd. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Tekst en afbeeldingen worden in elk niveau van alle drie de producten gekopieerd en geplakt. Bestandsoverdracht: geen in Synergy 1 en Synergy 3; in Synergy 4 Dragon alleen in de niveaus Plus en Max[^features]. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. Elke computer heeft een eigen certificaat. | Hangt af van het product en het niveau. TLS zit in Synergy 1 Pro, in Synergy 3 Plus en Max, en in elk niveau van Synergy 4 Dragon, waar het standaard aan staat. Synergy 1 Basic en Synergy 3 Lite bevatten het niet[^features]. |
| Installatie | Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling, naar de plek waar hij op je bureau staat. | Synergy 1 heeft geen automatische detectie: je voert een IP-adres in. Synergy 3 en Synergy 4 Dragon vinden de computers automatisch[^features]. Of de computers door slepen in de interface worden geschikt: Niet geverifieerd. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. RoamKey werkt zichzelf niet bij: nieuwe versies installeer je met de hand. | De downloadpagina toonde op 2026-12-24: Synergy 1 v1.22.5 (16 december 2026), Synergy 3 v3.9.1 (29 oktober 2026), Synergy 4 Dragon Beta v4.2.0 (21 december 2026)[^sdownload]. Synergy vermeldt dat alle drie worden ontwikkeld en nieuwe functies en reparaties krijgen[^sdeskflow]. |

## Wanneer Synergy de betere keuze is

- **Je wilt een bedrijf achter het programma.** Synergy beschrijft zichzelf als het commerciële product dat is gebouwd op Deskflow, het open-sourceproject. Het bedrijf test releases voordat ze worden gepubliceerd en biedt klantenondersteuning, en zijn zakelijke licenties voegen prioritaire ondersteuning, vergrendelde instellingen en hulp bij het installeren op veel computers toe[^sdeskflow]. Voor RoamKey gaan bugs en vragen naar de lijst met issues op GitHub.
- **Je draait een Linux-distributie met langetermijnondersteuning.** Synergy 1 ondersteunt zulke distributies, bijvoorbeeld Ubuntu 22.04 en Rocky Linux 8[^sdeskflow]. RoamKey heeft nog geen Linux-pakket en wordt vanuit de broncode gebouwd.
- **Je Linux-computers draaien X11.** Synergy vermeldt dat alle drie de producten zowel op X11 als op Wayland werken[^sdeskflow]. Met RoamKey kan een Linux-computer onder X11 alleen worden bestuurd.
- **Je hebt een Intel-Mac of een oudere macOS.** Synergy noemt macOS 12 en later, op Apple silicon en op Intel[^features]. Het installatieprogramma van RoamKey vereist Apple silicon en macOS 15 of hoger; op een Intel-Mac wordt RoamKey vanuit de broncode gebouwd.
- **Je kopieert afbeeldingen tussen computers.** Elk niveau van Synergy kopieert en plakt tekst en afbeeldingen[^features]. RoamKey synchroniseert platte tekst en bestanden, geen afbeeldingen.
- **Je wilt het eerst proberen en één keer betalen.** Persoonlijke licenties zijn een eenmalige betaling, met een gratis proefperiode van 30 dagen waarvoor geen kaart nodig is en een terugbetaling binnen 30 dagen[^purchase].
- **Je hecht waarde aan een lange geschiedenis.** Synergy verscheen voor het eerst in 2001, en het bedrijf nam het in 2008 over[^about].

## Wanneer RoamKey de betere keuze is

- **Je wilt niet betalen of een niveau kiezen.** RoamKey is gratis, en elke functie zit in die ene download: versleuteling, klembordsynchronisatie, het kopiëren van bestanden en elk aantal computers. Bij Synergy bepaalt het niveau het aantal computers en, bij Synergy 1 en Synergy 3, of TLS erbij zit[^features].
- **Je kopieert bestanden tussen een Mac en een Windows-pc.** RoamKey kopieert bestanden en mappen tussen macOS en Windows met kopiëren en plakken; op Windows is dit nieuw en moet het nog beter getest worden. Synergy 1 en Synergy 3 noemen geen bestandsoverdracht[^features]. Zie [Bestanden kopiëren](/docs/copying-files/).
- **Je wilt geen account en geen activering.** RoamKey heeft niets om op in te loggen en niets om te activeren. Een persoonlijke licentie van Synergy 1 of Synergy 3 wordt geactiveerd als het programma voor het eerst start[^purchase]; Synergy 4 Dragon heeft geen activering tijdens de vroege toegang[^features].
- **Je bedrijf betaalt voor de software.** RoamKey heeft één licentie voor iedereen en geen aparte zakelijke uitgave. Voor Synergy zegt de aankooppagina dat een zakelijke licentie nodig is als een bedrijf voor Synergy betaalt, het vergoedt, uitrolt of beheert, en dat een persoonlijke licentie de juiste is als je met je eigen geld betaalt, ook als je Synergy voor werk gebruikt[^purchase].

RoamKey heeft ook beperkingen die hier van belang zijn. Versie 0.19.0 is de eerste openbare release, afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd, en op Linux is er nog geen pakket en kunnen bestanden nog niet worden gekopieerd. De volledige lijst staat in [Ondersteuning per systeem](/docs/os-support/).

## Overstappen

1. Installeer RoamKey op elke computer die het toetsenbord en de muis deelt. De installatieprogramma’s staan op de [downloadpagina](/download/); [Installeren](/docs/installation/) heeft de details.
2. Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. Sleep elke computer die je herkent naar de opstelling. [Aan de slag](/docs/getting-started/) toont elke stap.
3. Sleep de tegels tot ze overeenkomen met je bureau.

![RoamKey: Klikken op “Instellen als hoofdcomputer” en daarna de kaarten van twee computers naar de opstelling slepen, waar ze verbonden tegels worden](/media/setup.en.webp)

RoamKey heeft geen licentiesleutel en geen account nodig, dus er hoeft verder niets te worden ingesteld. Om met andere programma’s te vergelijken, zie het [overzicht van software-KVM-programma’s](/compare/software-kvm-overview/).

[^features]: Website van Synergy, functies per product en niveau, <https://symless.com/synergy/features>.
[^purchase]: Website van Synergy, aankooppagina, <https://symless.com/synergy/purchase>.
[^sdownload]: Website van Synergy, downloadpagina, <https://symless.com/synergy/download>.
[^sdeskflow]: Website van Synergy, pagina over Synergy en Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Website van Synergy, over-pagina, <https://symless.com/synergy/about>.
[^shome]: Website van Synergy, startpagina, <https://symless.com/synergy>.
[^forks]: Wiki van Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.

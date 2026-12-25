---
title: "RoamKey in het kort: één toetsenbord en muis voor al je computers"
description: Wat RoamKey doet, waar het vandaan komt, wat het vandaag bevat en wat er nog niet is. De eerste openbare release, 0.19.0, kwam uit in december 2026.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van dit bericht naast het RoamKey-logo
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 is uitgebracht op 2026-12-22. Het is de eerste openbare release. Dit bericht zegt wat RoamKey is, waar het vandaan komt, wat het bevat en wat er nog ontbreekt. De lijsten worden bijgehouden: ze beschrijven RoamKey zoals het nu is, niet alleen de eerste release.

## Wat RoamKey is

RoamKey is een software-KVM. Het deelt één toetsenbord en muis tussen de computers op je bureau via het lokale netwerk. Je duwt de aanwijzer voorbij de rand van het ene scherm en hij gaat verder op de volgende computer. Het toetsenbord volgt, en klembordtekst en bestanden ook.

Het is voor mensen die aan één bureau met twee of meer computers werken, bijvoorbeeld een Mac en een Windows-pc. Is de term nieuw voor je, lees dan [Wat is een software-KVM?](/guides/what-is-a-software-kvm/).

![Een aanwijzer verlaat de Mac in het midden, gaat naar de Windows-computer rechts waar tekst wordt getypt en gaat dan door naar de MacBook links, alles met één toetsenbord en muis](/media/hero.en.webp)

## Gratis, en alles erbij

RoamKey is vrije software onder de GNU General Public License, versie 3 of hoger (GPL-3.0-or-later). Er is één uitgave. Er is geen betaald niveau, geen limiet op het aantal computers, geen account en geen licentiesleutel. Versleuteling, klembordsynchronisatie en het kopiëren van bestanden zijn er onderdeel van.

## Waar het vandaan komt

RoamKey is een aangepaste versie van [Mousehop](https://github.com/jondkinney/mousehop) van Jon Kinney en medewerkers, een fork van [lan-mouse](https://github.com/feschber/lan-mouse) van Ferdinand Schober en medewerkers. RoamKey bestaat dankzij hun werk. Het wordt sinds december 2026 aangepast, en de commitgeschiedenis bewaart elke oorspronkelijke commit en auteur. RoamKey is niet gelieerd aan of goedgekeurd door een van beide projecten en kan er geen verbinding mee maken.

Als je eerder Mousehop gebruikte, kopieert RoamKey bij de eerste start de instellingen en het certificaat ervan, zodat je verbindingen blijven werken.

## Wat RoamKey bevat

- **Een installatie zonder adressen.** Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. Hij vindt de andere op het lokale netwerk en je sleept elke computer die je herkent naar de opstelling. Zie [Aan de slag](/docs/getting-started/).
- **Een opstelling zoals je bureau.** Elke computer is een tegel op een canvas. Sleep de tegels naar elke zijde of tussen twee andere; de aanwijzer kan meerdere computers achter elkaar oversteken. Elke tegel toont de echte achtergrond van zijn computer.
- **Een hoofdcomputer die je kunt wisselen.** Klik op een andere computer op **Zelf hoofdcomputer worden** en hij neemt het over met dezelfde opstelling.
- **Klembordtekst.** Kopieer op de ene computer en plak op een andere, als platte tekst tot 100 MiB per keer kopiëren. Het kopiëren van lange tekst is nieuw en tot nu toe alleen op macOS getest.
- **Bestanden op macOS en Windows.** Kopieer bestanden of mappen, ga naar de andere computer en plak. Ze worden verstuurd als je plakt. Een Mac ontvangt ze op de achtergrond, en een klein venster toont hoe ver ze zijn.
- **Versleuteling.** Toetsenbord- en muisinvoer gaat via DTLS en bestanden via TLS. Zie [Standaard versleuteld](/blog/encryption-by-default/).
- **18 talen.** De hele interface. Zie [RoamKey in 18 talen](/blog/eighteen-languages/).
- **Ondertekende installatieprogramma’s.** Voor macOS op Apple silicon, macOS 15 of hoger, en voor 64-bits Windows 10 of hoger. De macOS-app is door Apple genotariseerd. Op Linux bouw je RoamKey vanuit de broncode.

![Klikken op “Instellen als hoofdcomputer” en daarna de kaarten van twee computers naar de opstelling slepen, waar ze verbonden tegels worden](/media/setup.en.webp)

Wat er in 0.19.0 is veranderd, staat op de bijbehorende [pagina met de versiegeschiedenis](/changelog/0-19-0/).

## Wat er nog niet is

- **Linux-pakketten.** Er is geen Linux-pakket en geen installatieprogramma voor Intel-Macs. Beide bouw je vanuit de broncode.
- **Bestanden op Linux.** Bestanden kopiëren en slepen wordt op Linux nog niet ondersteund, en het kopiëren van bestanden van en naar Windows is nieuw en moet nog beter getest worden.
- **Een Linux-hoofdcomputer onder X11.** Onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. Het schikken van meerdere computers is op Linux niet getest.
- **Meer dan platte tekst op het klembord.** Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd.
- **Automatische updates.** RoamKey werkt zichzelf niet bij. Nieuwe versies installeer je met de hand.
- **Telefoons en tablets.** Er is geen versie voor telefoons of tablets.
- **Gebruik buiten het lokale netwerk.** RoamKey werkt alleen op het lokale netwerk.

Eén bekend probleem: op Windows kan een opdracht die met `roamkey cli` wordt verstuurd, verloren gaan.

## Probeer het

[Download RoamKey](/download/), installeer het op twee computers en duw de aanwijzer erover. Gebruik het alleen op een netwerk dat je vertrouwt en voeg alleen computers toe die je herkent. Werkt iets niet, [open dan een issue op GitHub](https://github.com/xanto-ai/roamkey/issues). Meldingen van Windows- en Linux-bureaubladen helpen op dit moment het meest.

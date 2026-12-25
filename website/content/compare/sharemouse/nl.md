---
title: RoamKey en ShareMouse vergeleken
description: ShareMouse is commerciële software voor Windows en macOS met een gratis uitgave voor persoonlijk gebruik. Hoe de uitgaven zich verhouden tot RoamKey, met bronnen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse is commerciële software voor Windows en macOS die komt in de uitgaven Free, Standard en Professional[^shop][^dl]. RoamKey is gratis open-sourcesoftware voor macOS, Windows en Linux met één enkele uitgave. ShareMouse is voor mensen op Windows en macOS die een rijker klembord, monitorfuncties en een installatie zonder hoofdcomputer willen, en daarvoor een betaalde uitgave accepteren. RoamKey is voor mensen die één gratis programma willen met altijd aanstaande versleuteling, ook op het werk en op Linux.

![RoamKey: Drie computers met drie toetsenborden en drie muizen; twee van de sets verdwijnen van het bureau, en één is genoeg voor alle drie de computers](/media/one-desk.webp)

## Naast elkaar

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. Geen betaald niveau en geen limiet op het aantal computers. | Commerciële software in drie uitgaven: Free, Standard en Professional. De betaalde uitgaven zijn een eenmalige betaling voor een licentie die levenslang geldt en 12 maanden onderhoud omvat; er is geen terugbetalingsbeleid[^shop]. Prijzen van Standard en Professional: Niet geverifieerd. De uitgave Free is voor persoonlijk gebruik[^home]. Aantal computers: Free 2, Standard 2, Professional tot 9[^shop]. Met de download kun je alle functies 30 minuten proberen, en na een herstart nog eens 30[^dl]. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd, voor Wayland-bureaubladen; onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | “ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27”[^dl]. Niet compatibel met Linux, zonder plannen daarvoor op dit moment; geen iPhone, iPad of Android[^faq]. |
| Account of speciale hardware | Geen account en geen licentiesleutel. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten. | Of een account nodig is: Niet geverifieerd; de pagina’s die we lazen, noemen er geen. De betaalde uitgaven hebben een korte internetverbinding nodig als de licentie wordt geactiveerd. ShareMouse is voor het lokale netwerk en kan niet via internet worden gebruikt[^faq]. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | In de betaalde uitgaven draagt het klembord “formatted text, bitmaps, files and folders containing multiple files”[^features]. Bestanden en mappen kunnen worden gesleept en neergezet[^drag], ook tussen Mac en Windows[^shop]. Het klembord wordt overgebracht als je op de doelcomputer op een aparte plak-sneltoets drukt, niet op het moment van kopiëren[^clip]. De uitgave Free heeft geen klembord delen en geen slepen en neerzetten van bestanden[^shop]. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. | Versleuteling hoort bij de optionele wachtwoordbeveiliging[^features]. Een wachtwoord instellen schakelt AES 128-versleuteling (CBC-modus) van de netwerkgegevens in: toetsenbordinvoer, muiscoördinaten, klembordoverdracht en bestandsoverdracht[^net]. Wachtwoordbeveiliging zit alleen in Standard en Professional[^shop]. |
| Installatie | Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling, naar de plek waar hij op je bureau staat. | Standaard voegt ShareMouse elke andere ShareMouse-installatie op het lokale netwerk automatisch aan de opstelling toe[^net]. Het beschrijft zichzelf als “Zero configuration” en bepaalt de monitorposities zelf. Er is geen vaste hoofdcomputer: elke computer kan de andere besturen[^features]. De monitoren met de hand schikken: Niet geverifieerd. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. RoamKey werkt zichzelf niet bij. | De downloadpagina toont versie 7.0.33 voor Windows en voor Mac, beide uitgebracht op 12/15/2026[^dl]. |

## Wanneer ShareMouse de betere keuze is

- **Je wilt opgemaakte tekst, afbeeldingen en mappen op het klembord.** De betaalde uitgaven van ShareMouse dragen opgemaakte tekst, bitmaps, bestanden en mappen[^features]. RoamKey synchroniseert platte tekst en bestanden, geen afbeeldingen of opgemaakte tekst.
- **Je wilt vanaf elk toetsenbord besturen.** ShareMouse heeft geen vaste hoofdcomputer, dus elke computer kan de andere besturen[^features]. In RoamKey gaan alleen het toetsenbord en de muis van de hoofdcomputer naar andere computers; een andere computer neemt het over met **Zelf hoofdcomputer worden**.
- **Je wilt dat het zichzelf instelt.** ShareMouse voegt andere installaties op het lokale netwerk zelf toe[^net] en bepaalt de monitorposities[^features].
- **Je hebt zijn monitorfuncties nodig.** De uitgavetabel noemt in de uitgave Professional het delen van één monitor tussen meerdere computers, het vergrendelen van de computers en het samen starten van hun schermbeveiliging, en het sturen van CTRL-ALT-DEL naar een Windows-computer op afstand[^shop].
- **Je Mac draait macOS 14.** ShareMouse noemt macOS 14-15 en 26-27[^dl]. Het installatieprogramma van RoamKey vereist macOS 15 of hoger op Apple silicon.
- **Je wilt een draagbare uitgave.** De downloadpagina van ShareMouse biedt een Portable Edition voor Windows en voor Mac[^dl].

## Wanneer RoamKey de betere keuze is

- **Je gebruikt het op het werk.** RoamKey heeft één licentie voor iedereen. De uitgave Free van ShareMouse is voor persoonlijke gebruikers[^home]; een betaalde uitgave is nodig bij meer dan twee schermen in totaal, in een bedrijf of organisatie, als een betaalde functie wordt gebruikt of als je inkomsten uit het werk haalt[^freeware].
- **Je wilt in elk geval versleuteling.** RoamKey versleutelt toetsenbord- en muisinvoer altijd met DTLS en bestanden met TLS. Bij ShareMouse begint versleuteling zodra een wachtwoord is ingesteld[^net], en wachtwoordbeveiliging hoort bij de betaalde uitgaven[^shop].
- **Er staat een Linux-computer op het bureau.** RoamKey wordt op Linux vanuit de broncode gebouwd en ondersteunt Wayland-bureaubladen. ShareMouse is niet compatibel met Linux[^faq].
- **Je hebt veel computers.** RoamKey heeft geen limiet op het aantal computers. ShareMouse Professional staat er tot 9 toe, en de andere twee uitgaven 2[^shop].
- **Je wilt de broncode lezen.** RoamKey is vrije software onder de licentie GPL-3.0-or-later en de code is openbaar.

RoamKey heeft eigen beperkingen: afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd, en het kopiëren van bestanden van en naar Windows is nieuw.

## Overstappen

RoamKey heeft een hoofdcomputer, dus bepaal eerst welke computer het toetsenbord en de muis heeft.

1. Installeer RoamKey op elke computer via de [downloadpagina](/download/).
2. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**.
3. Sleep de kaart van elke computer die je herkent naar de opstelling. Een nieuwe computer krijgt vóór die tijd niets.
4. Sleep de tegels tot ze overeenkomen met je bureau.

Om later vanaf een ander toetsenbord te werken, klik je daar op **Zelf hoofdcomputer worden**; de opstelling blijft gelijk. Zie [De hoofdcomputer wisselen](/docs/changing-the-host/) en [Klembordsynchronisatie](/docs/clipboard-sync/). De andere programma’s staan in het [overzicht](/compare/software-kvm-overview/).

![RoamKey: Het venster van een bestuurde computer: verbonden met zijn hoofdcomputer, met de knoppen “Verbreken” en “Zelf hoofdcomputer worden”](/media/window-member.en.webp)

[^home]: Website van ShareMouse, startpagina, <https://www.sharemouse.com/>.
[^shop]: Website van ShareMouse, winkelpagina met de uitgavetabel, <https://www.sharemouse.com/shop/>.
[^freeware]: Website van ShareMouse, voorwaarden van de uitgave Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Website van ShareMouse, downloadpagina, <https://www.sharemouse.com/download/>.
[^faq]: Website van ShareMouse, veelgestelde vragen, <https://www.sharemouse.com/faq/>.
[^features]: Website van ShareMouse, functies, <https://www.sharemouse.com/features/>.
[^clip]: Website van ShareMouse, klembord delen, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Documentatie van ShareMouse, slepen en neerzetten, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Documentatie van ShareMouse, netwerkinstellingen, <https://www.sharemouse.com/doc/settings/network/>.

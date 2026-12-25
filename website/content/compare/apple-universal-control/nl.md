---
title: RoamKey en Apple Universal Control vergeleken
description: Universal Control verbindt een Mac met andere Macs en iPads onder één Apple Account. RoamKey verbindt Macs met Windows- en Linux-computers. Een vergelijking met bronnen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control is een instelling die in macOS en iPadOS is ingebouwd. Hiermee bestuurt het toetsenbord, de muis of het trackpad van een Mac maximaal twee andere Macs of iPads in de buurt die met hetzelfde Apple Account zijn ingelogd[^uc]. RoamKey is een apart programma dat Macs met Windows- en Linux-computers verbindt en geen account nodig heeft. Universal Control is voor mensen die alleen Macs en iPads hebben. RoamKey is voor bureaus waar een Mac naast een Windows-pc of een Linux-computer staat, of waar de Macs bij verschillende accounts horen.

![RoamKey: De aanwijzer gaat van een Mac naar een Windows-computer, daar wordt met hetzelfde toetsenbord tekst getypt, en de aanwijzer gaat terug](/media/mac-windows.webp)

## Naast elkaar

| | RoamKey | Universal Control |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. | Onderdeel van het systeem: het wordt ingeschakeld in Systeeminstellingen > Beeldschermen, en de installatiestappen op de ondersteuningspagina bevatten geen installatie. De ondersteuningspagina noemt geen prijs[^uc]. Licentievoorwaarden: Niet geverifieerd. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd, voor Wayland-bureaubladen; onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. Geen versie voor telefoons of tablets. | macOS Monterey 12.4 of nieuwer en iPadOS 15.4 of nieuwer. Macs: iMac en iMac Pro uit 2017 of later, en de iMac (Retina 5K, 27-inch, Late 2015); andere Macs uit 2016 of later, behalve de MacBook Air (13-inch, 2017). iPads: elke iPad Pro, iPad (6e generatie) of later, iPad Air (3e generatie) of later, iPad mini (5e generatie) of later. De pagina noemt alleen Macs en iPads, geen Windows of Linux[^uc]. |
| Account of speciale hardware | Geen account. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten. De computers zitten op hetzelfde lokale netwerk, bedraad of via wifi. Geen limiet op het aantal computers. | Elk apparaat is ingelogd met hetzelfde Apple Account, met tweestapsverificatie. De apparaten staan binnen 10 meter (30 voet) van elkaar, met Bluetooth, wifi en Handoff ingeschakeld. De iPad mag zijn mobiele verbinding niet delen en de Mac zijn internetverbinding niet. Eén Mac en maximaal twee andere Macs of iPads, drie apparaten in totaal[^uc]. |
| Klembord en bestanden | Platte tekst, tot 4 KiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Inhoud kan tussen de apparaten worden gekopieerd. Slepen en neerzetten tussen apparaten wordt ondersteund, bijvoorbeeld bestanden tussen Macs, of een bestand in de app Bestanden op een iPad; waar slepen niet werkt, kunnen Command-C en Command-V worden gebruikt[^uc]. Wat het klembord precies draagt, zoals afbeeldingen en bestanden: Niet geverifieerd. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. | Niet geverifieerd. De ondersteuningspagina noemt geen versleuteling[^uc]. |
| Installatie | Installeer RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; klik bij elk op **Toestaan** en sleep dan de tegels zodat ze overeenkomen met je bureau. | Duw de aanwijzer voorbij de rand van het scherm om verbinding te maken met een apparaat in de buurt; later kan het automatisch opnieuw verbinden. Sleep in de instellingen voor Beeldschermen de afbeeldingen van de apparaten om ze te schikken; een iPad of een andere Mac kan links, rechts of eronder staan, en het beeldscherm van een Mac kan ook erboven staan[^uc]. |
| Onderhoud | Versie 0.19.0, uitgebracht op 2026-12-22, is de eerste openbare release. RoamKey werkt zichzelf niet bij. | Een functie van macOS en iPadOS; de ondersteuningspagina geeft hem geen eigen versienummer en toont de publicatiedatum 15 juli 2026[^uc]. |

## Wanneer Universal Control de betere keuze is

- **Je hebt alleen Macs en iPads.** Universal Control is onderdeel van macOS en iPadOS en wordt ingeschakeld in de instellingen van elk apparaat[^uc].
- **Een van de apparaten is een iPad.** Universal Control ondersteunt iPads[^uc]. RoamKey is bureaubladsoftware en heeft geen versie voor tablets of telefoons.
- **Je sleept bestanden en foto’s tussen apparaten.** Universal Control ondersteunt slepen en neerzetten tussen apparaten met de muis of het trackpad, bijvoorbeeld een bestand in de app Bestanden op een iPad[^uc]. RoamKey sleept bestanden alleen tussen computers met macOS of Windows, en niet van de ene bestuurde computer naar de andere.
- **Je Mac is ouder.** Universal Control werkt vanaf macOS Monterey 12.4 op de Macs die Apple noemt[^uc]. Het installatieprogramma van RoamKey vereist Apple silicon en macOS 15 of hoger.
- **Je wilt elk van de toetsenborden kunnen gebruiken.** Zodra de apparaten zijn verbonden, werken het toetsenbord, de muis of het trackpad van elk apparaat op alle apparaten[^uc]. Met RoamKey gaan alleen het toetsenbord en de muis van de hoofdcomputer naar de andere computers.
- **Je hebt drie apparaten of minder.** Universal Control dekt één Mac en maximaal twee andere apparaten[^uc].

## Wanneer RoamKey de betere keuze is

- **Er staat een Windows-pc of een Linux-computer op het bureau.** RoamKey heeft installatieprogramma’s voor macOS en Windows en wordt op Linux vanuit de broncode gebouwd, dus één toetsenbord en muis werken op deze systemen. De tutorial [Eén toetsenbord en muis delen tussen een Mac en een Windows-pc](/guides/share-keyboard-and-mouse-between-mac-and-windows/) toont de installatie.
- **Je Macs zijn ingelogd met verschillende accounts.** Bijvoorbeeld een Mac van het werk en een eigen Mac. RoamKey heeft geen account: de computers moeten alleen op hetzelfde lokale netwerk zitten.
- **Je hebt meer dan drie computers.** RoamKey heeft geen limiet op het aantal computers. Je plaatst ze op een canvas, aan elke zijde, en de aanwijzer kan er meerdere achter elkaar oversteken.
- **Je wilt niet van Bluetooth afhangen.** Universal Control heeft Bluetooth, wifi en Handoff nodig, met de apparaten binnen 10 meter van elkaar[^uc]. RoamKey werkt op elk lokaal netwerk, bedraad of via wifi.
- **Je gebruikt een Mac-toetsenbord met Windows.** Met **Command als Control gebruiken** aan voor een Windows- of Linux-computer komen Command+C, V, A en Z daar aan als Ctrl+C, V, A en Z.

![RoamKey: Het venster van de hoofdcomputer met een Mac in het midden en vier verbonden computers eromheen: twee met Windows, één met Linux en nog een Mac](/media/window-cross.en.webp)

RoamKey heeft eigen beperkingen: klembordtekst stopt bij 4 KiB per keer kopiëren, afbeeldingen worden niet gesynchroniseerd en de app moet op elke computer zijn geïnstalleerd.

## Overstappen

Universal Control is een systeeminstelling, te vinden in Systeeminstellingen > Beeldschermen[^uc].

1. Installeer RoamKey op elke computer via de [downloadpagina](/download/). Op elke Mac vraagt macOS bij de eerste start om Toegankelijkheid en Invoer vastleggen toe te staan, en een venster **RoamKey instellen** leidt je erdoorheen.
2. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**.
3. Klik op **Toestaan** bij elke computer die je herkent en sleep dan de tegels zodat ze overeenkomen met je bureau.

[Aan de slag](/docs/getting-started/) heeft de details, en [Ondersteuning per systeem](/docs/os-support/) noemt wat op elk systeem werkt. De andere programma’s staan in het [overzicht](/compare/software-kvm-overview/).

[^uc]: Apple Support, artikel 102459 over Universal Control, <https://support.apple.com/en-us/102459>.

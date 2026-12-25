---
title: RoamKey en Lan Mouse vergeleken
description: RoamKey is een aangepaste versie van Mousehop, een fork van Lan Mouse. Wat de twee programma’s delen, waar ze verschillen en welk programma bij welk bureau past.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey en Lan Mouse hebben dezelfde wortels: RoamKey is een aangepaste versie van Mousehop, zelf een fork van lan-mouse[^roamkey]. RoamKey is niet gelieerd aan of goedgekeurd door een van beide projecten en kan er geen verbinding mee maken. Het belangrijkste verschil is wat erbovenop is gebouwd. RoamKey vindt computers zelf, schikt een willekeurig aantal ervan op een canvas en synchroniseert klembordtekst en bestanden; Lan Mouse heeft pakketten in meerdere Linux-distributies en ondersteunt het klembord nog niet[^lmreadme]. Lan Mouse is voor mensen die het oorspronkelijke project willen, vooral op Linux. RoamKey is voor gemengde bureaus met Macs en Windows-pc’s die ook kopiëren en plakken nodig hebben.

## Wat de twee gemeen hebben

Beide zijn vrije software onder de GPL, versie 3[^lmlicense]. Beide versleutelen toetsenbord- en muisinvoer met DTLS, en de README van Lan Mouse bevat dezelfde opmerking als de handleiding van RoamKey: er zijn momenteel geen maatregelen tegen timing-zijkanaalaanvallen[^lmreadme]. Beide noemen dezelfde Linux-bureaubladen, en in beide kan een Linux-computer onder X11 alleen aan de ontvangende kant staan[^lmreadme]. Beide hebben een opdrachtregelinterface en een achtergrondmodus[^lmreadme].

![RoamKey: De aanwijzer gaat van een Mac naar een Windows-computer, daar wordt met hetzelfde toetsenbord tekst getypt, en de aanwijzer gaat terug](/media/mac-windows.webp)

## Naast elkaar

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. | Gratis en open source. Het licentiebestand is de GNU GPL versie 3[^lmlicense], en `Cargo.toml` vermeldt `GPL-3.0-or-later`[^lmcargo]. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd: GNOME 45 of hoger, KDE Plasma 6.1 of hoger en de meeste compositors op basis van wlroots. Onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | GNOME >= 45; KDE Plasma >= 6.1; de meeste compositors op basis van wlroots, waaronder Sway (>= 1.8), Hyprland en Wayfire; Windows; macOS. X11 heeft alleen invoeremulatie en kan dus alleen aan de ontvangende kant staan. De README zegt dat de macOS-app niet door Apple is genotariseerd. Hij noemt ook een proof-of-concept-app voor Android en iOS van een andere auteur, die als afstandsbediening kan worden gebruikt[^lmreadme]. Laagste versies van Windows en macOS: Niet geverifieerd. |
| Account of speciale hardware | Geen account. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten. | Of een account nodig is: Niet geverifieerd. Een verbinding wordt opgezet door de vingerafdruk van het certificaat van de andere computer te autoriseren, met **Authorize** in de interface[^lmreadme]. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Het klembord wordt nog niet ondersteund: “Clipboard support” is een open punt op de roadmap in de README[^lmreadme]. Bestandsoverdracht: Niet geverifieerd; de README noemt het niet. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. | Al het netwerkverkeer is versleuteld, met de DTLS-implementatie van WebRTC.rs[^lmreadme]. |
| Installatie | Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling, aan elke zijde, in elk aantal. Een computer toevoegen via het IP-adres is de terugvaloptie. | Klik in de interface op **Add** en voer de hostnaam van de andere computer in; de ontvangende computer autoriseert de vingerafdruk. Een configuratiebestand, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, kent de posities links, rechts, boven en onder. Er is een opdrachtregelinterface en een achtergrondmodus, `lan-mouse daemon`. UDP-poort 4242, of de poort die je kiest, moet in de firewall openstaan[^lmreadme]. Automatische detectie: Niet geverifieerd. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. | De nieuwste release is v0.12.0, gepubliceerd op 2026-12-24[^lmlatest]; de stabiele release daarvoor, v0.11.0, is van 2026-06-12[^lmreleases]. De repository is niet gearchiveerd en de laatste push is van 2026-12-24[^lmrepo]. |

## Wanneer Lan Mouse de betere keuze is

- **Je wilt een pakket voor Linux.** Lan Mouse staat in de officiële repository van Arch, in nixpkgs en in de Terra-repository voor Fedora, en op Windows kan het met winget worden geïnstalleerd[^lmreadme]. De bestanden van v0.12.0 bevatten `.deb`-pakketten en AppImages[^lmlatest]. RoamKey heeft nog geen Linux-pakket en wordt vanuit de broncode gebouwd.
- **Linux is je hoofdsysteem.** Lan Mouse dekt veel Linux-bureaubladen, in het bijzonder compositors op basis van wlroots zoals Sway en Hyprland, en zijn README beschrijft een systemd-service[^lmreadme]. RoamKey noemt dezelfde bureaubladen, maar zijn nieuwere onderdelen hebben daar beperkingen: bestanden kopiëren wordt op Linux nog niet ondersteund en noch lange tekst, noch het schikken van meerdere computers is op Linux getest.
- **Je wilt het oorspronkelijke project.** Lan Mouse is waar deze code begon, en de nieuwste release, v0.12.0, is gepubliceerd op de dag waarop we controleerden[^lmlatest]. RoamKey bestaat dankzij dat werk.
- **Je hebt geen gedeeld klembord nodig.** Als de aanwijzer bewegen en typen alles is wat je wilt, doet Lan Mouse dat met versleuteling voor al het verkeer[^lmreadme].

## Wanneer RoamKey de betere keuze is

- **Je wilt kopiëren en plakken tussen computers.** RoamKey synchroniseert klembordtekst, tot 100 MiB per keer kopiëren, en kopieert bestanden en mappen tussen macOS en Windows. In Lan Mouse is klembordondersteuning nog een open punt op de roadmap[^lmreadme].
- **Je wilt geen hostnamen intypen.** In RoamKey vindt de hoofdcomputer de andere computers zelf op het lokale netwerk, en een nieuwe computer krijgt niets totdat je hem naar de opstelling sleept.
- **Je wilt de computers vrij plaatsen.** RoamKey heeft een canvas waarop je tegels naar elke zijde sleept, en de aanwijzer kan meerdere computers achter elkaar oversteken. Het configuratiebestand van Lan Mouse kent vier posities: links, rechts, boven en onder[^lmreadme].
- **Je gebruikt een Mac.** De RoamKey-app voor macOS is ondertekend met een Developer ID en door Apple genotariseerd. De README van Lan Mouse zegt dat zijn macOS-app niet is genotariseerd[^lmreadme].
- **Je wilt de interface in jouw taal.** RoamKey is er in 18 talen en wisselt er zonder herstart tussen.

![RoamKey: Op een Mac gekopieerde tekst wordt geplakt in een venster op een Windows-computer](/media/clipboard.en.webp)

## Overstappen

RoamKey kan geen verbinding maken met lan-mouse, dus elke computer verandert tegelijk[^roamkey].

1. Installeer RoamKey op alle computers: de [downloadpagina](/download/) heeft de installatieprogramma’s en [Bouwen vanuit de broncode](/docs/building-from-source/) behandelt Linux.
2. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer** en sleep dan elk van de andere naar de opstelling; zie [Aan de slag](/docs/getting-started/).

![RoamKey: Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

RoamKey gebruikt een eigen poort, standaard 4252: UDP voor invoer en hetzelfde nummer via TCP voor bestanden en lange tekst. Controleer de firewallregel als je er met de hand een hebt gemaakt. [RoamKey op Linux](/guides/roamkey-on-linux/) behandelt Linux uitgebreider, en het [overzicht](/compare/software-kvm-overview/) heeft de andere programma’s.

[^roamkey]: README van RoamKey voor versie 0.19.2, gedeelte "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>.
[^lmreadme]: Repository van Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repository van Lan Mouse, licentiebestand, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Repository van Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: GitHub-interface, nieuwste release van Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: GitHub-interface, releases van Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmrepo]: GitHub-interface, repository van Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.

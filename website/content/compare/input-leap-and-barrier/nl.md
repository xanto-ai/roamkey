---
title: RoamKey vergeleken met Input Leap en Barrier
description: Input Leap is gearchiveerd en Barrier wordt niet meer onderhouden. Wat beide programma’s dekken, met een bron bij elke bewering, en wat RoamKey anders doet.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier en Input Leap zijn gratis open-sourceprogramma’s uit dezelfde familie: Barrier is afgesplitst van de codebase van Synergy 1.9[^breadme], en Input Leap is een fork van Barrier door de mensen die Barrier onderhielden[^ilreadme]. Het belangrijkste verschil met RoamKey is nu het onderhoud. De repository van Input Leap is gearchiveerd op 26 juli 2026 en is alleen-lezen[^ilreadme], en de notities van Barrier v2.4.0 zeggen dat Barrier niet meer wordt onderhouden[^b240]. Beide blijven een optie voor mensen die ze al draaien of die systemen hebben die nieuwere programma’s niet dekken. RoamKey is voor mensen die iets nieuws opzetten op huidige Macs, Windows-pc’s en Wayland-Linux-bureaubladen.

![RoamKey: Drie computers met drie toetsenborden en drie muizen; twee van de sets verdwijnen van het bureau, en één is genoeg voor alle drie de computers](/media/one-desk.webp)

## Naast elkaar

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Prijs en licentie | Gratis. GPL-3.0-or-later. | Gratis en open source. Het licentiebestand is de GNU GPL versie 2 met een uitzondering die OpenSSL toestaat[^illicense]. | Gratis en open source. Het licentiebestand is de GNU GPL versie 2 met een OpenSSL-uitzondering[^blicense]. |
| Besturingssystemen | Installatieprogramma’s voor macOS 15 of hoger op Apple silicon en voor 64-bits Windows 10 of hoger. Linux wordt vanuit de broncode gebouwd, voor Wayland-bureaubladen; onder X11 kan een Linux-computer worden bestuurd maar kan hij geen andere computers besturen. | Windows 10 en 11; macOS 10.12 en nieuwer; Linux; FreeBSD; OpenBSD. Geen 32-bits Windows[^ilreadme]. Wayland-ondersteuning kwam met v3.0.0, met de opmerking dat XWayland niet goed zal werken[^il300]. | Windows 7, 8, 8.1, 10 en 11; macOS, waar de interface 10.12 Sierra of nieuwer nodig heeft; Linux; FreeBSD; OpenBSD. Geen 32-bits Windows. Wayland wordt niet ondersteund: “As of late 2021, there is no expected completion date for Wayland support”[^breadme]. |
| Account of speciale hardware | Geen account. De hoofdcomputer is de computer waarop het toetsenbord en de muis zijn aangesloten. | Niet geverifieerd. De pagina’s die we lazen, noemen geen van beide. | Niet geverifieerd. De pagina’s die we lazen, noemen geen van beide. |
| Klembord en bestanden | Platte tekst, tot 100 MiB per keer kopiëren. Bestanden en mappen op macOS en Windows (nieuw op Windows, moet nog beter getest worden; nog niet op Linux). Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. | Klembord delen wordt ondersteund, maar momenteel niet op Linux met Wayland. Slepen en neerzetten werkt niet op Linux[^ilreadme]. v3.0.0 voegde een limiet voor de klembordgrootte toe en, onder X11, omzetting bij het kopiëren en plakken van png-, tiff-, jpg- en webp-afbeeldingen[^il300]. | Klembord delen wordt ondersteund. Slepen en neerzetten werkt niet op Linux[^breadme]. v2.4.0 voegde `--drop-target` toe, dat “improves drag and drop support on Windows when Barrier is being run as a portable app”[^b240]. |
| Versleuteling | Altijd aan: DTLS voor toetsenbord- en muisinvoer, TLS voor bestanden. | Niet geverifieerd. De README en de releasenotities die we lazen, zeggen niet of versleuteling standaard aan staat. | Sinds v2.4.0 is versleuteling de standaard op de opdrachtregel: `--enable-crypto` werd de standaard en `--disable-crypto` zet het uit. SSL-verbindingen worden bevestigd met SHA256-vingerafdrukken. Het controleren van de identiteit van clients staat standaard uit[^b240]. |
| Installatie | Open RoamKey op elke computer en klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere worden vanzelf gevonden; sleep elk ervan naar de opstelling, naar de plek waar hij op je bureau staat. | Sleep op de server een nieuw scherm naar het raster; schermnamen moeten exact overeenkomen, ook in hoofdletters en kleine letters. Voer op de client het IP-adres van de server in, of gebruik Bonjour of automatische configuratie als daarom wordt gevraagd. `--config` laadt een configuratiebestand[^ilreadme]. | Dezelfde stappen: schermen op een raster gesleept op de server, het IP-adres van de server of automatische configuratie met Bonjour op de client, en `--config` voor een configuratiebestand[^breadme]. |
| Onderhoud | Versie 0.19.2, uitgebracht op 2026-12-25. De eerste openbare release was 0.19.0, op 2026-12-22. | De repositorypagina zegt: “This repository was archived by the owner on Jul 26, 2026. It is now read-only.”[^ilreadme] Nieuwste release v3.0.3, gepubliceerd op 2025-06-13[^illatest]. Laatste commit op de standaardbranch: 2025-11-27[^ilcommits]. | De notities van v2.4.0 zeggen: “Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project.”[^b240] Nieuwste release v2.4.0, gepubliceerd op 2021-11-01[^blatest]. Laatste commit op de standaardbranch: 2022-02-04[^bcommits]. De repository zelf is niet gearchiveerd[^brepo]. |

## Wanneer Input Leap of Barrier de betere keuze is

- **Ze werken al voor je.** Als je opstelling vandaag draait, dwingt niets tot een wijziging. Lees, voordat je jarenlang op een van beide vertrouwt, de archiefmelding van Input Leap[^ilreadme] en de onderhoudsnotitie van Barrier[^b240] die in de tabel zijn aangehaald.
- **Je hebt een ouder systeem.** Barrier noemt Windows 7, 8 en 8.1[^breadme], en Input Leap noemt macOS 10.12 en nieuwer[^ilreadme]. De installatieprogramma’s van RoamKey vereisen 64-bits Windows 10 of hoger, of macOS 15 of hoger op Apple silicon.
- **Je gebruikt FreeBSD of OpenBSD.** Beide programma’s noemen ze[^ilreadme][^breadme]. RoamKey dekt macOS, Windows en Linux.
- **Je wilt een pakket van je distributie.** De README van Barrier verwijst naar een lijst met pakketten in veel distributies[^breadme]. RoamKey heeft nog geen Linux-pakket en wordt vanuit de broncode gebouwd.
- **Je kopieert afbeeldingen onder X11.** Input Leap v3.0.0 voegde onder X11 omzetting toe voor png-, tiff-, jpg- en webp-afbeeldingen op het klembord[^il300]. RoamKey synchroniseert platte tekst en bestanden, geen afbeeldingen.

## Wanneer RoamKey de betere keuze is

- **Je wilt een programma met een actuele release.** RoamKey 0.19.2 is uitgebracht op 2026-12-25. Voor de stand van Input Leap en Barrier, zie de rij over onderhoud hierboven[^ilreadme][^b240].
- **Je Linux-bureaublad draait Wayland.** RoamKey kan onder Wayland op GNOME 45 of hoger, KDE Plasma 6.1 of hoger en de meeste compositors op basis van wlroots besturen en bestuurd worden, en klembordtekst werkt op Linux. Barrier ondersteunt Wayland niet[^breadme], en Input Leap deelt het klembord momenteel niet op Linux met Wayland[^ilreadme].
- **Je wilt geen schermnamen en adressen intypen.** In RoamKey vindt de hoofdcomputer de andere computers zelf op het lokale netwerk. Een nieuwe computer krijgt niets totdat je hem naar de opstelling sleept.
- **Je kopieert bestanden tussen een Mac en een Windows-pc.** RoamKey kopieert bestanden en mappen tussen macOS en Windows; op Windows is dit nieuw en moet het nog beter getest worden. Zie [Bestanden kopiëren](/docs/copying-files/).
- **Je wilt versleuteling zonder schakelaar.** RoamKey versleutelt toetsenbord- en muisinvoer altijd met DTLS en bestanden met TLS. [Versleuteling](/docs/encryption/) beschrijft waartegen dit beschermt.

## Overstappen

Wil je dicht bij wat je hebt blijven, kijk dan eerst naar Deskflow: zijn README vermeldt dat Deskflow vanaf v1.17.0.96 netwerkcompatibel is met Input Leap en Barrier[^dreadme]. Zie [RoamKey en Deskflow vergeleken](/compare/deskflow/).

Met RoamKey moet elke computer RoamKey draaien, dus alle computers veranderen samen:

1. Installeer RoamKey op elke computer via de [downloadpagina](/download/).
2. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer** en sleep dan elk van de andere naar de opstelling. [Aan de slag](/docs/getting-started/) heeft de details.

Schermnamen zijn niet nodig: elke computer verschijnt onder zijn eigen naam. Alle programma’s staan in het [overzicht](/compare/software-kvm-overview/).

![RoamKey: Drie computers naast elkaar op het canvas, elk onder zijn eigen naam, met de hoofdcomputer in het midden](/media/window-three.en.webp)

[^ilreadme]: Repository van Input Leap, README en archiefmelding, <https://github.com/input-leap/input-leap>.
[^illicense]: Repository van Input Leap, licentiebestand, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, releasenotities van v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: GitHub-interface, nieuwste release van Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: GitHub-interface, commits van Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Repository van Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repository van Barrier, licentiebestand, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, releasenotities van v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub-interface, nieuwste release van Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: GitHub-interface, commits van Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: GitHub-interface, repository van Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Repository van Deskflow, README, <https://github.com/deskflow/deskflow>.

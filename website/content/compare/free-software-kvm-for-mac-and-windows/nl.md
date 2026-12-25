---
title: Gratis software-KVM’s die werken tussen een Mac en een Windows-pc
description: Welke gratis programma’s één toetsenbord en muis delen tussen een Mac en een Windows-pc, wat ze kopiëren en versleutelen en welke namen afvallen, met bronnen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze vergelijking naast het RoamKey-logo
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] en Lan Mouse[^lmreadme] zijn gratis, open source en draaien zowel op macOS als op Windows. ShareMouse heeft voor dit paar ook een gratis uitgave voor persoonlijk gebruik, zonder gedeeld klembord[^smshop]. RoamKey kopieert platte tekst en bestanden tussen de twee computers; het installatieprogramma voor de Mac vereist Apple silicon en macOS 15 of hoger. Deskflow deelt het klembord ook en ondersteunt eveneens Macs met Intel[^dreadme]. Lan Mouse deelt het klembord nog niet[^lmreadme].

![RoamKey: De aanwijzer gaat van een Mac naar een Windows-computer, daar wordt met hetzelfde toetsenbord tekst getypt, en de aanwijzer gaat terug](/media/mac-windows.webp)

## De gratis programma’s voor dit paar

De tabel kijkt alleen naar wat telt bij één Mac en één Windows-pc op hetzelfde bureau. “Niet geverifieerd” betekent dat de pagina’s die we op 2026-12-24 hebben gelezen de vraag niet beantwoordden.

| Programma | Wat gratis betekent | Op de Mac | Op de pc | Kopiëren en plakken | Versleuteling |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Alles, onder GPL-3.0-or-later, thuis en op het werk | macOS 15 of hoger op Apple silicon; ondertekend en genotariseerd installatieprogramma | 64-bits Windows 10 of hoger; ondertekend installatieprogramma | Platte tekst tot 100 MiB per keer kopiëren, en bestanden; geen afbeeldingen | Altijd aan[^rk] |
| [Deskflow](/compare/deskflow/) | Alles, onder GPL-2.0 met een OpenSSL-uitzondering[^dreadme] | macOS 13 of hoger op Apple silicon, macOS 12 of hoger op Intel; de app is niet genotariseerd[^dreadme] | Windows 10 v1809 of hoger, plus de Visual C++ Redistributable[^dreadme] | Klembord delen[^dreadme]; bestanden: Niet geverifieerd | TLS, standaard aan[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Alles, onder GNU GPL versie 3[^lmlicense] | Pakketten voor Intel en ARM; de app is niet genotariseerd[^lmreadme]; laagste macOS-versie: Niet geverifieerd | Installatieprogramma, of `winget install lan-mouse`[^lmreadme]; laagste Windows-versie: Niet geverifieerd | Nog niet[^lmreadme] | Al het verkeer, met DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), uitgave Free | Persoonlijk gebruik, 2 computers met elk één scherm[^smshop] | macOS 14-15 en 26-27[^smdl] | Windows 10 en 11[^smdl] | Niet in de uitgave Free[^smshop] | Niet in de uitgave Free: een wachtwoord schakelt de versleuteling in[^smnet], en alleen de betaalde uitgaven hebben wachtwoordbeveiliging[^smshop] |

Input Leap en Barrier zijn gratis[^illicense][^blicense] en noemen ook beide systemen[^ilreadme][^breadme], maar geen van beide wordt nog verder ontwikkeld: de repository van Input Leap is op 26 juli 2026 gearchiveerd[^ilreadme], en de laatste releasenotities van Barrier noemen het niet langer onderhouden[^b240]. We zouden er geen nieuwe opstelling mee beginnen. [Hun pagina](/compare/input-leap-and-barrier/) behandelt wat je kunt doen als je er al een gebruikt.

## Namen die opduiken, maar niet passen

Je kunt deze vier namen in dezelfde zoekopdracht tegenkomen. Elk doet zijn eigen werk, maar geen van hen is een gratis programma dat een Mac en een Windows-pc koppelt met welke muis je ook hebt.

- **Mouse Without Borders** is gratis[^ptlicense], maar de systeemvereisten noemen alleen Windows[^ptinstall]. Voor twee Windows-pc’s is het [een goede kandidaat](/compare/mouse-without-borders/).
- **Universal Control** verbindt Macs en iPads[^uc]. Een Windows-pc kan niet meedoen.
- **Synergy** draait op beide systemen en is 30 dagen gratis uit te proberen; daarna is het een betaald product. Synergy 3 Lite kost bijvoorbeeld $49, eenmalig betaald[^spurchase].
- **Logitech Flow** werkt tussen Windows en macOS, maar vereist een muis die Flow ondersteunt[^flow]. Als je er al een hebt, kijk dan eerst daarnaar.

## Welke voor jouw twee computers

- **Een Mac met Apple silicon, en je kopieert bestanden tussen de twee:** RoamKey. Het kopieert bestanden en mappen in beide richtingen met het gebruikelijke kopiëren en plakken. Dit is nieuw op Windows en moet nog meer worden getest.
- **Een Mac met Intel, of macOS ouder dan 15:** Deskflow, vanaf macOS 12 op Intel en macOS 13 op Apple silicon[^dreadme]. RoamKey heeft voor deze Macs geen installatieprogramma. Lan Mouse heeft ook een pakket voor Macs met Intel[^lmreadme].
- **Je kopieert vaak lange stukken tekst:** Deskflow. De klembordlimiet is daar een instelling in megabytes[^dconfig]. RoamKey neemt platte tekst tot 100 MiB per keer kopiëren, maar het kopiëren van lange tekst is daar nieuw en nog niet op Windows getest.
- **Alleen de aanwijzer en de toetsen tellen:** Lan Mouse doet dat zonder klembord[^lmreadme], en de uitgave Free van ShareMouse ook, voor persoonlijk gebruik[^smshop].
- **Een werkcomputer:** RoamKey, Deskflow of Lan Mouse. De gratis ShareMouse is niet bedoeld voor gebruik in een bedrijf of voor werk waarmee je geld verdient[^smfreeware].

## Wat je hier van RoamKey kunt verwachten

RoamKey is ons eigen programma. Het is een aangepaste versie van Mousehop, dat zelf een fork van lan-mouse is[^rk]. Dit zijn de beperkingen voor dit paar. Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd. Het werkt zichzelf niet bij: je downloadt elke nieuwe versie. Versie 0.19.0 van 2026-12-22 is de eerste openbare uitgave, dus het heeft een veel kortere geschiedenis dan Deskflow, dat teruggaat tot 2001[^dreadme].

Daar staat tegenover dat er weinig in te stellen is. Je opent het op beide computers, kiest de computer met het toetsenbord en de muis als hoofdcomputer en sleept de andere naar de opstelling. Normaal hoef je geen adressen in te typen, en er is geen account en geen betaalde variant.

![RoamKey: Klikken op “Instellen als hoofdcomputer” en daarna de kaarten van twee computers naar de opstelling slepen, waar ze verbonden tegels worden](/media/setup.en.webp)

[Een toetsenbord en muis delen tussen een Mac en een Windows-pc](/guides/share-keyboard-and-mouse-between-mac-and-windows/) loopt de stappen door, inclusief de rechten waar macOS om vraagt. De installatieprogramma’s staan op de [downloadpagina](/download/).

[^rk]: README van RoamKey voor versie 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; de versleuteling wordt beschreven in de handleiding, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Repository van Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repository van Deskflow, configuratiedocumentatie, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Repository van Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repository van Lan Mouse, licentiebestand, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Website van ShareMouse, winkelpagina met de uitgavetabel, <https://www.sharemouse.com/shop/>.
[^smdl]: Website van ShareMouse, downloadpagina, <https://www.sharemouse.com/download/>.
[^smnet]: Documentatie van ShareMouse, netwerkinstellingen, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Website van ShareMouse, voorwaarden van de uitgave Free, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Repository van Input Leap, README en archiefmelding, <https://github.com/input-leap/input-leap>.
[^illicense]: Repository van Input Leap, licentiebestand, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Repository van Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repository van Barrier, licentiebestand, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, releasenotities van v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, PowerToys installeren, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repository van PowerToys, licentiebestand, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, artikel 102459 over Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Website van Synergy, aankooppagina, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, productpagina van Flow, <https://www.logitech.com/en-us/software/flow.html>.

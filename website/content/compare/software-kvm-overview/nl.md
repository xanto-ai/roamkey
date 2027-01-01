---
title: "Software-KVM-programma’s vergeleken: RoamKey en negen andere"
description: Eén tabel voor RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control en ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: De titel van dit overzicht naast het RoamKey-logo
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Deze pagina behandelt tien manieren om één toetsenbord en muis op meerdere computers te laten werken. Ze verschillen in de systemen waarop ze draaien, wat ze kosten en hoe ze worden ingesteld. De tabel zet ze naast elkaar, en het gedeelte erna zegt welke bij welk bureau past. Elke bewering over een ander programma dan RoamKey heeft een bron in de voetnoten, gelezen op 2026-12-24. Waar een pagina van een leverancier een vraag niet beantwoordde, staat in de tabel “Niet geverifieerd”.

![RoamKey: Drie computers met drie toetsenborden en drie muizen; twee van de sets verdwijnen van het bureau, en één is genoeg voor alle drie de computers](/media/one-desk.webp)

## Alle programma’s in één tabel

Elke naam leidt naar een pagina met de volledige vergelijking.

| Programma | Prijs en licentie | Besturingssystemen | Account of speciale hardware | Klembord en bestanden | Versleuteling | Installatie | Onderhoud |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Gratis; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; onder X11 alleen bestuurd) | Geen account | Tekst tot 100 MiB per keer kopiëren; bestanden op macOS en Windows; geen afbeeldingen | Altijd aan | Automatisch gevonden, daarna op zijn plek gesleept | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Betaald, per product en niveau; Synergy 3 vanaf $49 tot $69, eenmalig betaald, in Amerikaanse dollars zoals getoond op 2026-12-24; op 2026-12-25 kregen sommige bezoekers ook een abonnement van $5 per maand aangeboden[^spurchase] | Windows, macOS, Linux[^sfeatures] | Persoonlijke licentie die wordt geactiveerd als het programma voor het eerst start[^spurchase]; geen activering in Synergy 4 Dragon tijdens de vroege toegang[^sfeatures] | Tekst en afbeeldingen; bestandsoverdracht alleen in Synergy 4 Dragon Plus en Max[^sfeatures] | TLS hangt af van het niveau; niet in Synergy 1 Basic en Synergy 3 Lite[^sfeatures] | Automatische detectie in Synergy 3 en Synergy 4 Dragon; een IP-adres in Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Gratis; GPL-2.0 met een OpenSSL-uitzondering[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Niet geverifieerd | Klembord delen[^dreadme]; bestanden: Niet geverifieerd | TLS, standaard aan[^dreadme] | Adres van de server ingevoerd op de client[^dconfig]; geen automatische detectie[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Gratis; GNU GPL versie 2 met een OpenSSL-uitzondering[^illicense] | Windows 10 en 11, macOS 10.12 en nieuwer, Linux, FreeBSD, OpenBSD[^ilreadme] | Niet geverifieerd | Klembord delen, niet op Linux met Wayland[^ilreadme] | Niet geverifieerd | Schermen op een raster gesleept; adres van de server op de client[^ilreadme] | Repository gearchiveerd op 26 juli 2026[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Gratis; GNU GPL versie 2 met een OpenSSL-uitzondering[^blicense] | Windows 7, 8, 8.1, 10 en 11, macOS, Linux, FreeBSD, OpenBSD; geen Wayland[^breadme] | Niet geverifieerd | Klembord delen[^breadme] | De standaard op de opdrachtregel sinds v2.4.0[^b240] | Schermen op een raster gesleept; adres van de server op de client[^breadme] | Wordt niet meer onderhouden, zeggen de notities van v2.4.0[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Gratis; GNU GPL versie 3[^lmlicense] | Linux (GNOME, KDE Plasma, compositors op basis van wlroots), Windows, macOS; X11 alleen aan de ontvangende kant[^lmreadme] | Account: Niet geverifieerd | Klembord nog niet ondersteund[^lmreadme] | Al het verkeer, met DTLS[^lmreadme] | Hostnaam ingevoerd, vingerafdruk geautoriseerd[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Gratis, onderdeel van Microsoft PowerToys[^pt]; MIT License[^ptlicense] | Windows 11, of Windows 10 versie 2004 of nieuwer; de vereisten noemen alleen Windows[^ptinstall] | Account: Niet geverifieerd; tot 4 computers[^mwb] | Klembord; één bestand per keer, tot 100 MB[^mwb] | Niet geverifieerd | Computernaam en beveiligingssleutel met de hand ingevoerd[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Prijs: Niet geverifieerd; vereist een Flow-compatibele Logitech-muis[^flow] | Windows 10 en hoger, macOS 14 en hoger[^flow]; geen Linux[^lplus] | Door Flow ondersteunde Logitech-muis[^flow]; tot 3 computers[^lplus] | Tekst, afbeeldingen en bestanden via kopiëren en plakken[^flow] | Versleuteld, zegt een artikel over de eerdere Logitech Options-software[^lold]; voor Logi Options+: Niet geverifieerd | Computers die met dezelfde muis zijn gekoppeld, worden automatisch gevonden, zegt hetzelfde artikel[^lold] | Versie: Niet geverifieerd; ondersteuningsartikel bewerkt op 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Onderdeel van macOS en iPadOS; de ondersteuningspagina noemt geen prijs[^uc] | macOS Monterey 12.4 of nieuwer, iPadOS 15.4 of nieuwer; alleen Macs en iPads[^uc] | Hetzelfde Apple Account op elk apparaat; tot 3 apparaten[^uc] | Inhoud kopiëren; slepen en neerzetten tussen apparaten[^uc] | Niet geverifieerd | Duw de aanwijzer voorbij de rand van het scherm[^uc] | Een systeemfunctie; de ondersteuningspagina geeft hem geen eigen versienummer[^uc] |
| [ShareMouse](/compare/sharemouse/) | Gratis uitgave voor persoonlijk gebruik[^smhome]; betaalde uitgaven Standard en Professional[^smshop], prijzen: Niet geverifieerd | Windows 10/11, macOS 14-15, 26-27[^smdl]; geen Linux[^smfaq] | Account: Niet geverifieerd; 2 computers, of tot 9 in Professional[^smshop] | Betaalde uitgaven: opgemaakte tekst, bitmaps, bestanden en mappen[^smfeatures]; gratis uitgave: geen[^smshop] | AES 128 zodra een wachtwoord is ingesteld[^smnet]; alleen betaalde uitgaven[^smshop] | Andere installaties op het lokale netwerk worden automatisch toegevoegd[^smnet] | 7.0.33, uitgebracht op 12/15/2026[^smdl] |

Prijzen zijn gelezen vanaf een netwerk in de Verenigde Staten en kunnen in andere regio’s verschillen. Synergy komt als drie producten met niveaus[^sfeatures] en ShareMouse als drie uitgaven[^smshop], dus één cel kan niet elk geval bevatten; de gelinkte pagina’s noemen bij elke bewering het product, niveau of de uitgave.

## Welke voor wie

- **Alleen Macs en iPads, op één Apple Account, drie apparaten of minder:** Universal Control. Het is onderdeel van macOS en iPadOS en ondersteunt iPads[^uc].
- **Alleen Windows-pc’s, vier of minder:** Mouse Without Borders, dat onderdeel is van Microsoft PowerToys[^mwb].
- **Een door Flow ondersteunde Logitech-muis en -toetsenbord, op Windows en macOS:** Logitech Flow, een functie van de app Logi Options+[^flow].
- **Een bedrijf met klantenondersteuning, of zakelijke licenties met prioritaire ondersteuning en hulp bij het installeren op veel computers:** Synergy[^sdeskflow].
- **Gratis en open source op veel systemen, waaronder FreeBSD en Intel-Macs, of computers waarop al een verwant programma draait:** Deskflow, dat netwerkcompatibel is met Input Leap, Barrier en Synergy 1[^dreadme].
- **Linux met een pakket van je distributie, en geen gedeeld klembord nodig:** Lan Mouse[^lmreadme].
- **Windows en macOS met opgemaakte tekst en afbeeldingen op het klembord, en een betaalde uitgave is acceptabel:** ShareMouse[^smfeatures].
- **Input Leap of Barrier is al geïnstalleerd en doet wat je nodig hebt:** je kunt erbij blijven, maar lees eerst de archiefmelding van Input Leap[^ilreadme] en de onderhoudsnotitie van Barrier[^b240].
- **Macs, Windows-pc’s en Wayland-Linux-bureaubladen samen, gratis, met altijd aanstaande versleuteling en zonder adressen om in te typen:** RoamKey.

![RoamKey: Het venster van de hoofdcomputer met een Mac in het midden en vier verbonden computers eromheen: twee met Windows, één met Linux en nog een Mac](/media/window-cross.en.webp)

## Waar RoamKey niet de juiste keuze is

RoamKey past niet op elk bureau, en dat weet je beter voordat je het installeert.

- Er is geen versie voor telefoons of tablets.
- Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd; het klembord draagt platte tekst en bestanden over.
- Onder X11 kan een Linux-computer worden bestuurd maar kan hij niet de hoofdcomputer zijn.
- Er is nog geen Linux-pakket en geen installatieprogramma voor Intel-Macs; beide bouw je vanuit de broncode.
- Bestanden kopiëren wordt op Linux nog niet ondersteund, en op Windows is het nieuw en moet het nog beter getest worden.
- RoamKey werkt zichzelf niet bij.

[Ondersteuning per systeem](/docs/os-support/) heeft de volledige lijst. Is het idee zelf nieuw voor je, begin dan met [Wat is een software-KVM?](/guides/what-is-a-software-kvm/). Om RoamKey te proberen, ga je naar de [downloadpagina](/download/).

[^rk]: README van RoamKey voor versie 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; de releasedatum staat op de releasepagina, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Website van Synergy, aankooppagina, <https://symless.com/synergy/purchase>.
[^sfeatures]: Website van Synergy, functies per product en niveau, <https://symless.com/synergy/features>.
[^sdownload]: Website van Synergy, downloadpagina, <https://symless.com/synergy/download>.
[^sdeskflow]: Website van Synergy, pagina over Synergy en Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Repository van Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repository van Deskflow, configuratiedocumentatie, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Wiki van Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: GitHub-interface, nieuwste release van Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Repository van Input Leap, README en archiefmelding, <https://github.com/input-leap/input-leap>.
[^illicense]: Repository van Input Leap, licentiebestand, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: GitHub-interface, nieuwste release van Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Repository van Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repository van Barrier, licentiebestand, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, releasenotities van v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub-interface, nieuwste release van Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Repository van Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repository van Lan Mouse, licentiebestand, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: GitHub-interface, nieuwste release van Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, PowerToys installeren, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repository van PowerToys, licentiebestand, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub-interface, nieuwste release van PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, productpagina van Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, artikel over Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, artikel "Logitech Flow" over de eerdere Logitech Options-software, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, het artikel over Logi Options+ via de interface van het helpcentrum, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, artikel 102459 over Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Website van ShareMouse, startpagina, <https://www.sharemouse.com/>.
[^smshop]: Website van ShareMouse, winkelpagina met de uitgavetabel, <https://www.sharemouse.com/shop/>.
[^smdl]: Website van ShareMouse, downloadpagina, <https://www.sharemouse.com/download/>.
[^smfaq]: Website van ShareMouse, veelgestelde vragen, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Website van ShareMouse, functies, <https://www.sharemouse.com/features/>.
[^smnet]: Documentatie van ShareMouse, netwerkinstellingen, <https://www.sharemouse.com/doc/settings/network/>.

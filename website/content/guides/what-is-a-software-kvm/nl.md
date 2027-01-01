---
title: Wat is een software-KVM en hoe verschilt hij van een KVM-schakelaar?
description: Een software-KVM deelt één toetsenbord en muis tussen computers via het lokale netwerk. Hoe hij verschilt van een hardware-KVM-schakelaar en wat hij niet kan.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Een software-KVM is een programma waarmee één toetsenbord en muis via het lokale netwerk op meerdere computers werken. Elke computer houdt zijn eigen scherm en de aanwijzer gaat bij de schermrand van de ene naar de volgende. Een hardware-KVM-schakelaar is een kastje met kabels dat het toetsenbord, de muis en de monitor samen omschakelt.

## Wat de letters betekenen

KVM staat voor keyboard, video en mouse (toetsenbord, beeld en muis). Een hardware-KVM-schakelaar is meestal een kastje op het bureau. Eén toetsenbord, één muis en één monitor worden erop aangesloten, en kabels lopen van het kastje naar elke computer. Een knop op het kastje, of een toetscombinatie, kiest de computer waarmee alle drie op dat moment verbonden zijn. De computers weten niet van elkaar, en meestal hoeft er geen programma op geïnstalleerd te worden.

![Met een KVM-switch haalt een druk op een knop de andere computer naar het gedeelde scherm; met een software-KVM houden beide computers hun eigen scherm en steekt de aanwijzer de rand tussen hen over](/media/switch-box.webp)

Een software-KVM leent de naam maar behandelt slechts twee van de drie letters. Hij deelt het toetsenbord en de muis. Hij voert het videosignaal niet mee.

## Hoe een software-KVM werkt

RoamKey is een software-KVM en dient hier als voorbeeld.

1. RoamKey is op elke computer geïnstalleerd en geopend.
2. Eén computer is de hoofdcomputer: die waarop het toetsenbord en de muis zijn aangesloten.
3. De hoofdcomputer leest wat je typt en hoe je de muis beweegt. Zolang de aanwijzer op een andere computer staat, stuurt de hoofdcomputer die invoer via het lokale netwerk naar die computer, en RoamKey daar speelt hem af.
4. Je vertelt de hoofdcomputer waar de computers op je bureau staan door tegels in zijn venster te schikken. Waar twee tegels een rand delen, steekt de aanwijzer van het ene scherm naar het andere over.

![Een aanwijzer verlaat de Mac in het midden, gaat naar de Windows-computer rechts waar tekst wordt getypt en gaat dan door naar de MacBook links, alles met één toetsenbord en muis](/media/hero.en.webp)

Er wordt niets omgeschakeld. Alle schermen blijven aan en het toetsenbord volgt de aanwijzer. De stappen staan in [Aan de slag](/docs/getting-started/).

## De verschillen naast elkaar

| | Hardware-KVM-schakelaar | Software-KVM zoals RoamKey |
| --- | --- | --- |
| Wat je nodig hebt | Een kastje en een set kabels voor elke computer | Het programma op elke computer en één lokaal netwerk |
| Schermen | Meestal toont één monitor één computer tegelijk | Elke computer heeft een eigen scherm en alle zijn tegelijk zichtbaar |
| Van computer wisselen | Op een knop of toetscombinatie drukken | De aanwijzer over de rand van het scherm bewegen |
| Tekst en bestanden | Meestal niet doorgegeven tussen de computers | Klembordtekst wordt gedeeld; bestanden kunnen tussen macOS en Windows worden gekopieerd |
| Voordat het systeem is gestart | Werkt meestal, omdat de computer een gewoon toetsenbord ziet | Werkt niet, omdat het programma nog niet draait |
| Netwerk | Meestal niet nodig | Alle computers moeten op hetzelfde lokale netwerk zitten |

## Wat een software-KVM niet kan

- **Hij schakelt geen beeld om.** Elke computer heeft een eigen scherm nodig. Wil je één monitor voor twee computers, dan moet een hardwareschakelaar, of de ingangsknop van de monitor, dat deel doen.
- **Elke computer moet draaien.** RoamKey start als je op de computer inlogt. Terwijl een computer opstart, in zijn firmware-instellingen, of voordat iemand na een herstart is ingelogd, draait RoamKey er niet. Voor die momenten heb je een toetsenbord nodig dat op die computer is aangesloten.
- **Hij heeft het netwerk nodig.** De computers moeten op hetzelfde lokale netwerk zitten. RoamKey werkt niet via internet, en er zit geen server tussen. Hoe snel de aanwijzer aanvoelt, hangt af van je netwerk.
- **Hij hangt af van de hoofdcomputer.** Als de hoofdcomputer stopt of in de slaapstand gaat, tonen de andere computers **De hoofdcomputer is offline** en herstellen ze zichzelf zodra hij terugkomt. Het eigen toetsenbord en de eigen muis van elke computer blijven op die computer werken.
- **Hij ondersteunt sommige systemen, niet alle.** RoamKey draait op macOS, Windows en Linux, met beperkingen op Linux. De tabel staat in [Ondersteuning per systeem](/docs/os-support/). Een hardwareschakelaar is meestal niet afhankelijk van het systeem dat een computer draait.

## Wat een software-KVM toevoegt

Doordat de computers met elkaar praten, kan een software-KVM dingen die een kastje met kabels meestal niet kan.

- Tekst die je op de ene computer kopieert, kan op een andere worden geplakt. In RoamKey is dat platte tekst, tot 100 MiB per keer kopiëren. Zie [Klembordsynchronisatie](/docs/clipboard-sync/).
- Bestanden en mappen kunnen op de ene computer worden gekopieerd en op een andere worden geplakt. In RoamKey werkt dit op macOS en Windows; Linux ondersteunt het nog niet. Zie [Bestanden kopiëren](/docs/copying-files/).
- De indeling volgt je bureau: zoveel computers als je wilt, aan elke kant. Zie [Computers schikken](/docs/arranging-computers/).
- RoamKey is gratis en open source, en de verbinding tussen de computers is versleuteld.

## Welke past

Kies een hardware-KVM-schakelaar als de computers één monitor delen, als je het toetsenbord nodig hebt voordat het systeem is gestart, of als de computers mogelijk niet op hetzelfde netwerk zitten of geen extra programma’s mogen hebben.

Kies een software-KVM als elke computer een eigen scherm heeft, bijvoorbeeld een desktop naast een laptop, en je één toetsenbord en muis, een gedeeld klembord en geen extra kabels wilt.

## Volgende stappen

- [Download RoamKey](/download/) en volg [Aan de slag](/docs/getting-started/).
- Voor een Mac en een Windows-computer, zie [de stapsgewijze tutorial](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Er zijn meerdere software-KVM’s. [Het overzicht](/compare/software-kvm-overview/) zet ze naast elkaar, met een bron bij elk feit.

---
title: RoamKey 0.19.2
description: Sleep een nieuwe computer op zijn plek, kopieer tekst tot 100 MiB, ontvang bestanden op een Mac op de achtergrond en typ over een slechte verbinding zonder toetsen te verliezen.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: De woorden RoamKey 0.19.2 naast het RoamKey-logo
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 is uitgebracht op 2026-12-25. Vier dingen zijn verbeterd: een computer toevoegen, lange tekst kopiëren, bestanden ontvangen op een Mac en typen over een slechte verbinding. De vorige openbare versie was 0.19.0.

Het [wijzigingslogboek in de broncode](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) noemt ook een versie tussen die twee, met twee oplossingen voor computers die naar een ander netwerk overstappen. Die is nooit apart uitgebracht. De oplossingen ervan komen met deze release mee, en alles hieronder is nieuw sinds 0.19.0.

## Sleep een nieuwe computer op zijn plek

Sleep de kaart van een nieuwe computer uit **Computers die wachten om toegevoegd te worden** naar de opstelling en laat los. De computer maakt verbinding en komt terecht waar je loslaat, ook tussen twee andere. Dit vervangt de knoppen **Toestaan** en **Negeren**.

![Een kaart wordt naar een vrije plek op het canvas gesleept; een stippellijn laat zien waar de computer terechtkomt](/media/window-drag-card.en.webp)

Wil je een computer niet toevoegen, sluit dan zijn kaart (**Niet toevoegen**). Wil je hem toevoegen zonder te slepen, kies dan **Toevoegen** in het menu van de kaart. Meer staat in [Een computer toevoegen](/docs/adding-a-computer/).

## Kopieer tekst tot 100 MiB

Tekst tot 100 MiB kan nu naar een andere computer worden gekopieerd. In 0.19.0 ging tekst van meer dan ongeveer 4 KB zonder enige melding verloren. Lange tekst gaat over dezelfde versleutelde verbinding als bestanden.

- Een melding laat je weten wanneer een tekst te lang is, wanneer de andere computer een te oude versie heeft en wanneer een tekst niet is aangekomen. Tijdens een trage overdracht zegt één melding dat de tekst wordt ontvangen en de volgende dat je hem nu kunt plakken.
- Beide computers hebben 0.19.2 nodig. Een computer met een oudere versie krijgt nog wel korte tekst.
- Het kopiëren van lange tekst is tot nu toe alleen op macOS getest, nog niet op Windows of Linux.

De voorwaarden en beperkingen staan in [Hoe klembordsynchronisatie werkt](/docs/clipboard-sync/#long-text).

## Bestanden komen op een Mac op de achtergrond binnen

Zet bestanden neer in een Finder-venster of op het bureaublad van een Mac, of druk daar één keer op ⌘V, en ga verder met iets anders. De bestanden verschijnen in die map zodra ze compleet zijn. De eerste keer dat je zo plakt, vraagt macOS of RoamKey Finder mag besturen.

![Bestanden worden in een map neergezet, het werk gaat ergens anders verder en de bestanden verschijnen in de map zodra ze compleet zijn](/media/files-background.webp)

Een klein venster in de hoek van het scherm laat zien wat er binnenkomt, van welke computer en hoeveel er al is, met een knop om te annuleren. Daarna zegt het waar de bestanden terecht zijn gekomen, of waarom ze niet zijn aangekomen. Het hoort bij RoamKey zelf en hangt dus niet af van de meldingsinstellingen van de Mac. Meer staat in [Bestanden kopiëren en slepen](/docs/copying-files/#the-transfer-window-on-a-mac).

![Het kleine venster in de hoek van een Mac: één lopende overdracht met voortgangsbalk en één die klaar is](/media/window-transfer.en.webp)

## Typen over een slechte verbinding

Terwijl je een andere computer bestuurt, wordt elke toetsaanslag en elke klik herhaald totdat die computer hem bevestigt. Een korte onderbreking op het netwerk laat dus geen toets meer verloren gaan en verdubbelt er geen: wat je hebt getypt, wordt op volgorde uitgevoerd.

- Blijft de verbinding langer dan 5 seconden weg, dan komen de muis en het toetsenbord terug naar de hoofdcomputer. Een melding zegt hoeveel toetsaanslagen niet zijn aangekomen en voor welke computer. Ze worden later niet vanzelf alsnog getypt.
- De toetscombinatie waarmee je de muis terughaalt, werkt altijd, ook als de verbinding weg is.
- Beide computers hebben 0.19.2 nodig. Met een oudere versie aan een van beide kanten gedragen toetsen zich zoals voorheen.
- Dit is getest tussen Macs, nog niet op een echte Windows- of Linux-computer.

De details staan in [Typen over een slechte verbinding](/docs/arranging-computers/#typing-over-a-poor-connection).

## Andere wijzigingen en oplossingen

- **Van netwerk wisselen.** Computers maken vanzelf weer verbinding nadat ze naar een ander netwerk of terug zijn overgestapt. In 0.19.0 moest RoamKey hiervoor soms opnieuw worden gestart.
- **Verbindingen van vóór het automatisch zoeken.** Ze vinden hun computer terug als de hostnaam ervan met het netwerk verandert, en halen hem niet meer door elkaar met een andere computer met dezelfde naam.
- **Een computer tussen twee andere zetten.** Een tegel die je tussen twee andere loslaat, komt er nu met één sleepbeweging tussen. Laat je hem op het midden van een tegel los, dan wisselen de twee nog steeds van plek.
- **De aanwijzer op een bestuurde Mac.** Hij blijft daar niet meer hangen als het loslaten van de rechterknop, middelste knop of zijknop van de muis onderweg verloren is gegaan.
- **Bestanden neergezet in een Finder-venster.** Op recente versies van macOS gingen ze verloren als je tijdens de overdracht de muis of het toetsenbord aanraakte. Dat gebeurt niet meer.
- **Bestanden neergezet in een andere app op een Mac.** Als een klik, een toetsaanslag of scrollen het doorgeven annuleert, blijven de bestanden nu een dag bewaard in plaats van dat ze worden verwijderd.
- **exFAT-schijven.** Op een Mac kunnen bestanden nu ook in een map op een exFAT-schijf worden gezet.
- **Computers die nog niet met aanmelden hebben ingestemd.** Ze worden niet meer in het venster van de hoofdcomputer getoond. Hun kaart verschijnt zodra ze instemmen.

## Bekende beperkingen

- Het kopiëren van bestanden van en naar Windows is nog nieuw. Het is nog niet van begin tot eind getest op een echt Windows-bureaublad.
- Op Windows kan een opdracht die met `roamkey cli` wordt verstuurd, verloren gaan.

## Bijwerken

Werk al je computers samen bij. Lange tekst kopiëren en verloren toetsaanslagen herhalen werken alleen als beide computers 0.19.2 hebben.

RoamKey controleert niet of er nieuwe versies zijn en werkt zichzelf niet bij. Haal het installatieprogramma van de [downloadpagina](/download/), stop RoamKey, installeer deze versie over de oude heen en doe hetzelfde op je andere computers. Instellingen en verbindingen blijven behouden. Op Linux en Intel-Macs bouw je RoamKey vanuit de broncode; zie [Bouwen vanuit de broncode](/docs/building-from-source/).

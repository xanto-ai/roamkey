---
title: Eén toetsenbord en muis gebruiken met drie of meer computers
description: Hoe je drie of meer computers in RoamKey schikt, in een rij of een raster, wat er gebeurt bij een rand zonder buur en hoe je later van hoofdcomputer wisselt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t006
product: 0.19.5
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Maak één computer de hoofdcomputer en sleep elk van de andere naar de opstelling. Elke computer wordt een tegel op een raster, en je plaatst de tegels zo dat ze overeenkomen met je bureau. De aanwijzer steekt over waar twee tegels een rand delen en kan meerdere computers achter elkaar oversteken. Er is geen limiet aan het aantal.

## De computers toevoegen

1. Open RoamKey op elke computer.
2. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**.
3. De andere verschijnen als kaarten onder **Computers die wachten om toegevoegd te worden**. Sleep elke computer die je herkent naar de opstelling en laat los waar hij op je bureau staat. Een stippellijn laat zien waar hij terechtkomt; dat kan ook tussen twee computers zijn.

Kies je **Toevoegen** in het menu van een kaart, dan krijgt de computer de vrije cel die het dichtst bij de hoofdcomputer ligt. De eerste die je zo toevoegt, komt rechts van de hoofdcomputer, de tweede links, de derde eronder en de vierde erboven. Latere computers vullen de hoeken en dan de volgende ring. Je kunt de indeling op elk moment wijzigen.

![Een opstelling groeit van drie computers op een rij naar vijf en daarna naar negen rond de hoofdcomputer, en de aanwijzer bezoekt ze over de randen die ze delen](/media/grid-nine.webp)

## Hoe het raster werkt

- Het canvas is een raster van even grote cellen, en elke computer neemt één cel in.
- Een computer met meerdere monitoren is één tegel. De aanwijzer steekt over aan de buitenrand van het hele bureaublad.
- Twee tegels die een rand delen, zijn buren. De aanwijzer steekt die rand over op de overeenkomende hoogte of breedte.
- Hoeken verbinden niet. De aanwijzer bereikt een tegel die diagonaal naast een andere ligt, alleen via tegels die een rand delen.
- De computers blijven altijd één aaneengesloten blok vormen. Als een verplaatsing een computer alleen zou laten staan, wordt hij terug tegen de andere aan getrokken.

## Een rij

Drie schermen naast elkaar zijn een eenvoudig voorbeeld: de hoofdcomputer in het midden, één computer links en één rechts.

De hoofdcomputer hoeft niet in het midden te staan. Met de hoofdcomputer links, dan computer B, dan computer C, bereik je C door B over te steken: duw de aanwijzer over de rechterrand van de hoofdcomputer en dan over de rechterrand van B. Hij komt op dezelfde manier terug. Waar de aanwijzer ook is, het blijft het toetsenbord en de muis van de hoofdcomputer.

![Een tegel van een computer naar een andere zijde van het canvas slepen; een stippellijn laat zien waar hij terechtkomt](/media/arrange.en.webp)

## Een raster

Computers kunnen ook boven en onder elkaar staan. Een laptop die onder een monitor staat, krijgt de cel onder de tegel van die computer.

![Negen computers in een raster op het canvas: de hoofdcomputer in het midden en acht verbonden computers eromheen](/media/window-nine.en.webp)

## Een tegel verplaatsen

- Sleep een tegel en laat los. Een stippellijn laat zien waar hij terechtkomt. Dit werkt ook voor de tegel van de hoofdcomputer.
- Laat een tegel op het midden van een andere tegel los, dan wisselen de twee van plek.
- Laat een tegel los tussen twee andere, dicht bij de rand die ze delen, dan komt hij ertussen. De tegels aan één kant maken plaats.
- Of selecteer een tegel en druk op een pijltoets, of open het menu op de tegel en kies **Naar links verplaatsen**, **Naar rechts verplaatsen**, **Omhoog verplaatsen** of **Omlaag verplaatsen**. Is er in die richting geen plek vrij, dan zegt RoamKey “Aan die kant is geen ruimte meer”.
- Bij veel tegels schaalt **Aanpassen aan venster** het canvas opnieuw.

![Een tegel wordt tussen twee computers gesleept, en de tegels aan één kant maken er plaats voor](/media/window-insert.en.webp)

De nieuwe opstelling werkt meteen en wordt bewaard. Ze is er nog na een herstart en nadat een computer offline ging en terugkwam.

Elke tegel toont de achtergrond van zijn computer. Weet je nog steeds niet welke welke is, dan laat **Identificeren** in het menu van een tegel die computer een paar seconden zijn naam op zijn eigen scherm tonen.

## Randen zonder buur

Een rand zonder tegel ernaast gedraagt zich als de rand van een gewoon scherm: de aanwijzer stopt daar.

Is een computer in het midden offline, dan gaat de aanwijzer er in een rechte lijn overheen naar de volgende computer die online is. Een computer die alleen bereikbaar is door om de offline computer heen te gaan, is voorlopig niet bereikbaar. Zijn tegel zegt dat.

![Een computer is offline, en de tegel erachter meldt dat die nu niet bereikbaar is](/media/window-unreachable.en.webp)

## Klembord en bestanden met meerdere computers

Klembordtekst wordt gedeeld met elke verbonden computer, ook met computers die niet naast de hoofdcomputer staan. Tussen twee bestuurde computers loopt hij via de hoofdcomputer.

Bestanden kunnen op dezelfde manier tussen Macs en Windows-computers worden gekopieerd en geplakt. Voor het slepen van bestanden gelden beperkingen:

- Bestanden slepen van de ene bestuurde computer naar een andere bestuurde computer wordt niet ondersteund. Kopieer en plak ze.
- Bestanden slepen van de hoofdcomputer via de ene computer naar een verder gelegen computer is niet geverifieerd.

## Andere beperkingen om te kennen

- Zolang een muisknop ingedrukt is, gaat de aanwijzer niet van de ene bestuurde computer naar de volgende. Laat de knop los en duw opnieuw. Een bestandssleep die op de hoofdcomputer begint, is de uitzondering.
- Het schikken van meerdere computers is op Linux nog niet getest.

## De hoofdcomputer wisselen

Om met het toetsenbord en de muis van een andere computer te werken, klik je in zijn RoamKey-venster op **Zelf hoofdcomputer worden**.

- De opstelling blijft. Alle computers behouden hun posities ten opzichte van elkaar.
- De andere computers volgen de nieuwe hoofdcomputer vanzelf, en je hoeft ze niet opnieuw toe te voegen. Een computer waarop **Vragen voordat je verbindt** aan staat, vraagt eerst, en een computer waarop je op **Verbreken** hebt geklikt, volgt niet.
- Is de oude hoofdcomputer offline, dan is de knop uitgeschakeld. Klik op **Verbreken** en dan op **Instellen als hoofdcomputer**. Dit is een nieuwe start, en de andere computers moeten opnieuw worden toegevoegd.

De details en de meldingen die je kunt zien, staan in [De hoofdcomputer wisselen](/docs/changing-the-host/).

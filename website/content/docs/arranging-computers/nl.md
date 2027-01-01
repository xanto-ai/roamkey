---
title: Schik je computers zoals ze op je bureau staan
description: Sleep de tegels op het canvas van de hoofdcomputer om te bepalen welke schermrand naar welke computer leidt. Hoe tegels verplaatsen, hoe de aanwijzer oversteekt en wat de beperkingen zijn.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het schikken van computers, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.5
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Op de hoofdcomputer toont het hoofdvenster een canvas met één tegel per computer. Sleep de tegels tot ze overeenkomen met de plek waar de computers op je bureau staan. Twee tegels die een rand delen, zijn buren: duw de aanwijzer over die rand en hij gaat naar de andere computer. De opstelling wordt automatisch bewaard.

![Een tegel van een computer naar een andere zijde van het canvas slepen; een stippellijn laat zien waar hij terechtkomt](/media/arrange.en.webp)

## De tegels

De tegel van de hoofdcomputer zelf is gemarkeerd met **Hoofdcomputer**. Elke tegel toont de naam van de computer boven de eigen bureaubladachtergrond van die computer, standaard scherp. Beweeg de aanwijzer naar een tegel en de achtergrond verandert in ongeveer 0,2 seconden in matglas; beweeg weg en hij wordt weer scherp. De tegel van deze computer op het eerste scherm en in het venster van een bestuurde computer gedraagt zich net zo. Een tegel die niet is verbonden, is grijs en toont “Offline”.

## Waar een nieuwe computer terechtkomt

De tegels staan op een raster van even grote cellen, één per computer. Er is geen limiet aan het aantal computers dat je kunt schikken.

Een computer die je erin sleept, komt terecht waar je zijn kaart loslaat. Een computer die je toevoegt met **Toevoegen** in het menu van zijn kaart, krijgt de vrije cel die het dichtst bij de hoofdcomputer ligt en een computer raakt die al op het canvas staat. Computers die je zo na elkaar toevoegt, komen dus terecht in de volgorde waarin je ze toevoegt. De eerste vier komen rechts, dan links, dan onder en dan boven de hoofdcomputer. Latere computers vullen de hoeken en de volgende ring daarbuiten.

![Een opstelling groeit van drie computers op een rij naar vijf en daarna naar negen rond de hoofdcomputer, en de aanwijzer bezoekt ze over de randen die ze delen](/media/grid-nine.webp)

## Een tegel verplaatsen

- Sleep een tegel (ook die van de hoofdcomputer zelf) en laat los. Een stippellijn laat zien waar hij terechtkomt. Laat je hem op het midden van een andere tegel los, dan wisselen de twee van plek. Laat je hem los tussen twee tegels die naast of boven elkaar liggen, dicht bij de rand die ze delen, dan komt hij ertussen: de tegels aan één kant schuiven een cel naar buiten en alles houdt zijn volgorde. Laat je hem in lege ruimte los, dan komt hij op de dichtstbijzijnde plek die een andere computer raakt.
- Of selecteer een tegel en druk op een pijltoets, of open het menu op de tegel en kies **Naar links verplaatsen**, **Naar rechts verplaatsen**, **Omhoog verplaatsen** of **Omlaag verplaatsen**. De tegel verschuift één cel, of wisselt van plek met de computer in die cel. Kan die cel niet worden gebruikt, dan gaat de tegel naar de dichtstbijzijnde bruikbare plek in die richting. Is die er niet, dan zie je “Aan die kant is geen ruimte meer”.
- De computers blijven altijd één aaneengesloten blok vormen. Als een verplaatsing een computer alleen zou laten staan, wordt hij terug tegen de andere aan getrokken. De stippellijn toont de uiteindelijke plek.
- De nieuwe opstelling werkt direct voor de aanwijzer en wordt automatisch bewaard. Ze blijft hetzelfde na een herstart en als een computer offline gaat en terugkomt.

![Een tegel wordt tussen twee computers gesleept, en de tegels aan één kant maken er plaats voor](/media/window-insert.en.webp)

## De aanwijzer tussen computers verplaatsen

Duw de aanwijzer over de rand die twee tegels gemeen hebben en hij gaat naar de buur, op de overeenkomende hoogte of breedte. Hoeken verbinden niet, en bij een rand zonder buur blijft de aanwijzer binnen het scherm.

De aanwijzer kan meerdere computers achter elkaar oversteken (hoofdcomputer, dan B, dan C) en op dezelfde manier terugkomen. Het blijft altijd het toetsenbord en de muis van de hoofdcomputer. Een computer met meerdere monitoren telt als één tegel; de aanwijzer steekt over aan de buitenrand van het hele bureaublad.

Klembordtekst wordt ook gedeeld met computers die niet naast de hoofdcomputer staan, onder de gebruikelijke schakelaars. Bestanden kopiëren en slepen werkt tussen Macs en Windows-computers; zie [Bestanden kopiëren en slepen](/docs/copying-files/).

Is een computer onderweg offline, dan gaat de aanwijzer er in een rechte lijn overheen naar de volgende computer die online is. Een computer die alleen bereikbaar is door om de offline computer heen te gaan, is voorlopig niet bereikbaar. Zijn tegel zegt: “Een computer ertussen is offline, dus deze is nu niet bereikbaar”.

![Een computer is offline, en de tegel erachter meldt dat die nu niet bereikbaar is](/media/window-unreachable.en.webp)

## Het menu op een tegel

- **Identificeren** laat die computer een paar seconden zijn naam op zijn eigen scherm tonen. Dit wordt alleen aangeboden voor computers met een versie die deze functie heeft.
- **Details…** opent **Instellingen** met de rij van die computer uitgeklapt.
- **Verwijderen** vraagt om bevestiging en haalt de computer dan van het canvas; hij is dan niet langer toegevoegd op deze hoofdcomputer. De computer gaat terug naar zijn beginscherm en de andere sluiten de opening. Hij komt niet vanzelf terug: na de volgende keer **Zoeken** verschijnt hij opnieuw onder **Computers die wachten om toegevoegd te worden** en moet je hem opnieuw toevoegen. Hij wordt dan opnieuw geplaatst, niet in zijn oude cel. De hoofdcomputer kan niet worden verwijderd, en een computer die je via het IP-adres hebt toegevoegd ook niet (verwijder die in **Instellingen**).

![Het geopende menu van een tegel met de vier verplaatsopdrachten, “Identificeren”, “Details” en “Verwijderen”](/media/window-menu.en.webp)

**Aanpassen aan venster**, een knop op het canvas, schaalt het canvas opnieuw. Bij veel tegels kun je inzoomen en scrollen.

De optie **Positie** van een verbinding (in **Instellingen** en op de opdrachtregel) werkt nog steeds. Ze betekent nu “de cel direct naast de hoofdcomputer aan die kant”. Staat daar al een computer, dan wisselen de twee van plek.

## Achtergrond op de tegels

Een tegel kan twee dingen tonen, en die worden op verschillende manieren overgebracht.

- **De scherpe achtergrond.** Elke computer maakt een verkleinde versie van zijn achtergrond, hoogstens 640 pixels aan de langste zijde. De hoofdcomputer haalt die op via de versleutelde verbinding, en alleen bij een computer waarmee hij op dat moment verbonden is. Ze komt nooit in de aankondiging op het lokale netwerk en wordt nooit aangeboden aan een computer die nog wacht om toegevoegd te worden of aan een andere computer. Ze wordt alleen in het geheugen bewaard, niet op schijf en niet in het logboek. Het achtergrondbestand zelf verlaat de computer nooit. De hoofdcomputer haalt haar op als een computer verbinding maakt en als zijn kleuren veranderen, en vraagt elke 30 seconden opnieuw; zonder geopend venster haalt hij niets op. Beide computers hebben deze versie nodig: bij een oudere versie houdt de tegel de kleurblokken.
- **De kleurblokken.** Elke computer berekent ook 40 kleurblokken (8 breed, 5 hoog; elk is de gemiddelde kleur van zijn deel van de achtergrond) en zet die in zijn aankondiging op het lokale netwerk. Alleen deze 40 kleuren zijn openbaar. In 40 blokken is geen tekst of gezicht te herkennen, maar elk ander apparaat op hetzelfde netwerk kan ze zien.

Totdat de scherpe versie is binnengekomen, toont de tegel een vervaagde versie die uit de 40 kleurblokken is opgebouwd. Is er helemaal geen achtergrond beschikbaar, dan krijgt de tegel een eigen kleur die voor die computer nooit verandert.

Als een achtergrond in een lichte en een donkere versie bestaat, toont de tegel de versie die op het bureaublad van die computer staat: de versie die je in de systeeminstellingen hebt vastgezet, of anders de versie die bij de lichte of donkere weergave hoort. Een wijziging van de achtergrond, of van de lichte of donkere weergave, bereikt de hoofdcomputer in ongeveer 20 seconden, of voor de scherpe versie in ongeveer 50 seconden als een aankondiging verloren gaat.

Een achtergrond kan niet worden gelezen als het een effen kleur is, een videoachtergrond of een van enkele bestandsindelingen. Ze wordt ook niet gelezen als het bestand op een plek staat waar macOS om toestemming zou vragen: externe schijven of netwerkschijven, de mappen Bureaublad, Documenten of Downloads, en iCloud. RoamKey leest daar niet, zodat er geen toestemmingsvraag verschijnt. De tegel toont een eigen kleur totdat je het bestand ergens anders neerzet.

Hiervoor is er in de interface geen schakelaar. De omgevingsvariabele `ROAMKEY_NO_WALLPAPER`, bedoeld voor tests, laat een computer doen alsof hij geen leesbare achtergrond heeft: hij verstuurt geen van beide vormen.

## Typen over een slechte verbinding

Terwijl je een andere computer bestuurt, wordt elke toetsaanslag en elke klik genummerd en herhaald totdat die computer hem bevestigt. Een korte onderbreking op het netwerk laat dus geen toets verloren gaan en verdubbelt er geen: wat je hebt getypt, wordt op volgorde uitgevoerd zodra de verbinding is hersteld.

- Blijft de verbinding langer dan 5 seconden weg, dan komen de muis en het toetsenbord terug naar de hoofdcomputer. Een melding zegt hoeveel toetsaanslagen niet zijn aangekomen en voor welke computer, maar nooit welke toetsen. Ze worden later niet vanzelf alsnog getypt, omdat je dan misschien al ergens anders aan het werk bent. Kijk wat er op die computer staat en typ opnieuw wat ontbreekt.
- De toetscombinatie waarmee je de muis terughaalt, werkt altijd, ook als de verbinding weg is.
- Beide computers hebben een versie met deze functie nodig. Met een oudere versie aan een van beide kanten gedragen toetsen zich zoals voorheen.
- Dit is getest tussen Macs, nog niet op een echte Windows- of Linux-computer.

## Beperkingen

- Bestanden slepen van de ene bestuurde computer naar een andere bestuurde computer wordt niet ondersteund; kopieer en plak in plaats daarvan. Bestanden slepen van de hoofdcomputer via de ene computer naar een verder gelegen computer is niet geverifieerd.
- Zolang een muisknop ingedrukt is, bijvoorbeeld bij het selecteren van tekst of het slepen van een venster, gaat de aanwijzer niet van de ene bestuurde computer naar de volgende. Hij blijft binnen de schermrand van de eerste. Laat de knop los en duw opnieuw. Een bestandssleep die op de hoofdcomputer begint, is de uitzondering.
- Een computer met een versie van vóór het opstellingscanvas werkt zoals voorheen. Hij kan alleen worden betreden als hij direct naast de hoofdcomputer staat, en kan niet als doorgang naar een andere computer dienen. Hij heeft geen **Identificeren** en kan de rol van hoofdcomputer niet overnemen of laten overnemen.
- Het schikken van meerdere computers is op Linux nog niet getest. Het canvas, het oversteken van meerdere computers en de tegels met achtergrond werken daar mogelijk niet zoals beschreven.
- Bewerk de tabel `[arrangement]` in het configuratiebestand alleen met de hand als RoamKey niet draait. Een wijziging terwijl het draait, wordt niet doorgevoerd en wordt overschreven de volgende keer dat RoamKey de opstelling bewaart. Zie [Het configuratiebestand](/docs/configuration/).

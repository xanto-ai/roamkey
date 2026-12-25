---
title: Eén toetsenbord en muis delen tussen een Mac en een Windows-pc
description: Stap voor stap, van de download tot de eerste overgang. Installeer RoamKey op de Mac en de Windows-pc, kies de hoofdcomputer, klik op Toestaan en steek over.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t003
product: 0.19.0
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Installeer RoamKey op beide computers en open het op beide. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. Als de andere computer verschijnt, klik je op **Toestaan**. Duw dan de aanwijzer over de rand van het scherm: hij gaat verder op de andere computer en het toetsenbord volgt. RoamKey is gratis.

![De aanwijzer gaat van een Mac naar een Windows-computer, daar wordt met hetzelfde toetsenbord tekst getypt, en de aanwijzer gaat terug](/media/mac-windows.webp)

## Wat je nodig hebt

- Een Mac met Apple silicon en macOS 15 of hoger. Op een Intel-Mac moet RoamKey vanuit de broncode worden gebouwd; zie [Bouwen vanuit de broncode](/docs/building-from-source/).
- Een pc met 64-bits Windows 10 of hoger.
- Beide computers op hetzelfde lokale netwerk, via een kabel of via wifi. Gebruik een netwerk dat je vertrouwt.
- Een scherm voor elke computer. RoamKey deelt het toetsenbord en de muis, niet het beeld.
- Dezelfde versie van RoamKey op beide.

## Stap 1: RoamKey op de Mac installeren

1. Haal het bestand `.dmg` op via de [downloadpagina](/download/).
2. Open het en sleep RoamKey naar Programma’s.
3. Start RoamKey. De app is ondertekend met een Developer ID en door Apple genotariseerd.
4. Een venster **RoamKey instellen** toont twee toestemmingen, Toegankelijkheid en Invoer vastleggen, elk met een knop **Instellingen openen**. Sta ze toe in Systeeminstellingen. RoamKey start vanzelf opnieuw zodra ze zijn toegestaan. Toegankelijkheid alleen is genoeg om RoamKey te laten werken.

![Het installatievenster op een Mac met de twee rechten waar RoamKey om vraagt, “Toegankelijkheid” en “Invoer vastleggen”, allebei nog niet toegestaan](/media/window-permissions.en.webp)

RoamKey draait in de menubalk en heeft geen pictogram in het Dock. Gebruik het onderdeel in de menubalk om het venster te openen.

## Stap 2: RoamKey op de Windows-pc installeren

1. Haal het bestand `-setup.exe` op via de [downloadpagina](/download/) en voer het uit. Het installeert voor de huidige gebruiker en heeft geen beheerdersrechten nodig.
2. Start RoamKey vanaf de laatste pagina van het installatieprogramma of vanuit het Startmenu.
3. Bij de eerste start vraagt RoamKey één keer om bevestiging als beheerder, zodat het een regel aan Windows Firewall kan toevoegen. Bevestig dat. Zonder de regel kunnen de twee computers elkaar mogelijk niet bereiken.

Het venster sluiten stopt RoamKey niet. Het blijft in het systeemvak. Windows 11 zet nieuwe pictogrammen in het uitklapgedeelte achter het kleine pijltje; je kunt het RoamKey-pictogram naar de taakbalk slepen.

## Stap 3: De hoofdcomputer kiezen

Beide computers tonen nu hetzelfde kleine venster: de naam van de computer, zijn adres op het lokale netwerk en een knop **Instellen als hoofdcomputer**.

De hoofdcomputer is de computer met het toetsenbord en de muis. De Mac of de Windows-pc kan de hoofdcomputer zijn. Klik op die computer op **Instellen als hoofdcomputer**. Zijn venster wordt groter en begint te zoeken naar computers in de buurt.

## Stap 4: De andere computer toestaan

De andere computer verschijnt in het venster van de hoofdcomputer onder **Nieuwe computers gevonden**. Je typt geen adres in. Klik op **Toestaan**. De hoofdcomputer maakt verbinding en zet zijn tegel op het canvas naast de tegel van de hoofdcomputer. Vanaf nu maakt hij vanzelf verbinding en wordt het je niet opnieuw gevraagd.

![Klikken op “Instellen als hoofdcomputer” en daarna op “Toestaan” bij twee gevonden computers, die vervolgens als verbonden tegels verschijnen](/media/setup.en.webp)

Sta alleen computers toe die je herkent. Een computer die je toestaat, ontvangt je toetsenbord- en muisinvoer en deelt het klembord en bestanden met de hoofdcomputer.

## Stap 5: De tegel aan de juiste kant zetten

De eerste computer die je toestaat, komt rechts van de hoofdcomputer te staan. Staat de andere computer op je bureau links, sleep zijn tegel dan naar links van de tegel van de hoofdcomputer en laat los. Een stippellijn laat zien waar hij terechtkomt. De wijziging werkt meteen en wordt bewaard.

![Een tegel van een computer naar een andere zijde van het canvas slepen; een stippellijn laat zien waar hij terechtkomt](/media/arrange.en.webp)

## Stap 6: Oversteken

Duw de aanwijzer over de schermrand waar de twee tegels elkaar raken. Hij gaat verder op de andere computer, en wat je nu typt, gaat daarheen. Duw terug over dezelfde rand om terug te keren.

Blijft de aanwijzer ooit op de andere computer staan, gebruik dan de toetscombinatie voor vrijgeven. Standaard is dat Ctrl + Shift + Alt + Super, en ze brengt het toetsenbord en de muis terug naar de hoofdcomputer.

## Mac en Windows: wat je moet weten

- **Command en Control.** Als de Mac de hoofdcomputer is, kun je **Command als Control gebruiken** aanzetten voor de Windows-pc. Command+C, V, A en Z komen op Windows dan aan als Ctrl+C, V, A en Z. De Control-toets blijft als Control werken. Open op de tegel van de Windows-pc het menu en kies **Details…** om de schakelaar te vinden. Standaard staat hij uit.
- **Een onzichtbare aanwijzer op Windows.** Is er geen echte muis op de Windows-pc aangesloten, dan is de aanwijzer daar onzichtbaar terwijl een andere computer hem bestuurt. Dit is een bekend probleem.
- **Kopiëren en plakken.** Tekst die je op de ene computer kopieert, kan op de andere worden geplakt, tot 4 KiB per keer kopiëren. Zie [Kopiëren en plakken tussen computers](/guides/copy-and-paste-between-computers/).
- **Bestanden.** Kopieer bestanden in Finder en plak ze in Verkenner met Ctrl+V, of andersom met Command+V. Het kopiëren van bestanden van en naar Windows is nieuw en moet nog beter getest worden. Zie [Bestanden kopiëren](/docs/copying-files/).

## Als de andere computer niet verschijnt

Klik op de hoofdcomputer op **Zoeken**. Wordt er niets gevonden, loop dan [Computers vinden elkaar niet of maken geen verbinding](/guides/computers-cannot-connect/) door.

## Meer dan twee computers

Dezelfde stappen werken voor een derde en een vierde computer. Zie [Drie of meer computers](/guides/three-or-more-computers/).

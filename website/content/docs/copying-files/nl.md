---
title: Bestanden kopiëren en slepen tussen Mac- en Windows-computers
description: Kopieer bestanden op de ene computer en plak ze op een andere, of sleep ze over de schermrand. Hoe de overdracht werkt, waar bestanden terechtkomen en wat de beperkingen zijn.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het kopiëren van bestanden, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Kopieer bestanden of mappen in Finder op macOS of in Verkenner op Windows, ga naar een andere computer en plak ze. De bestanden worden pas verstuurd als je plakt. Je kunt ze ook over de schermrand slepen. Dit werkt tussen Macs en Windows-computers. Op Windows is het nieuw en moet het nog beter getest worden, en Linux ondersteunt het nog niet.

![Twee bestanden die op een Mac zijn gekopieerd, verschijnen na het plakken in een map op een andere Mac](/media/files.en.webp)

## Kopiëren en plakken

Bestanden en mappen, één of veel en van elke grootte, kunnen op een andere computer worden geplakt. Bij het kopiëren wordt alleen de lijst met bestanden aangekondigd. De bytes gaan pas over als je op de ontvangende computer op **⌘V** (macOS) of **Ctrl+V** (Windows) drukt.

Op macOS:

1. RoamKey houdt ⌘V tegen en downloadt de bestanden naar `~/Library/Caches/RoamKey/received/`.
2. Het zet ze als gewone bestands-URL’s op het plakbord en stuurt dan ⌘V door naar de app. Finder, of elke app die geplakte bestanden accepteert, kopieert ze naar de bestemming.
3. Duurt het downloaden langer dan 15 seconden, dan plakt RoamKey niet automatisch. Het toont een melding; druk nogmaals op ⌘V om te plakken.

Windows werkt hetzelfde met Ctrl+V. De bestanden worden gedownload naar `%LOCALAPPDATA%\RoamKey\Cache\received\`, als bestandslijst op het klembord gezet, en daarna wordt Ctrl+V doorgestuurd naar het programma.

Een download van meer dan 50 MB toont bij het begin een melding. Fouten tonen ook een melding en worden in het logboek geschreven.

## De schakelaars voor bestanden

Het kopiëren van bestanden en het slepen over de schermrand worden per paar computers geregeld door twee schakelaars: **Bestanden verzenden** (`file_send`) en **Bestanden ontvangen** (`file_receive`). Ze staan los van de schakelaars voor klembordtekst; zie [Eén schakelaar per richting](/docs/clipboard-sync/#one-switch-for-each-direction).

![De vier deelschakelaars van een verbinding in het venster “Instellingen”: twee voor het klembord en twee voor bestanden, allemaal ingeschakeld](/media/window-sharing.en.webp)

Bestanden nemen dezelfde route als tekst. Dat geldt ook voor een hoofdcomputer die tussen twee bestuurde computers doorgeeft.

## Hoe de overdracht werkt

- **Sneltoets.** Alleen gewoon ⌘V (macOS) of Ctrl+V (Windows) wordt tegengehouden. ⌘⇧V, Ctrl+Shift+V en Bewerken → Plak in een menu werken zoals gewoonlijk.
- **Transport.** Bestanden gaan via TLS over TCP, op hetzelfde poortnummer als het UDP-verkeer voor invoer (standaard `4252`). De computer die de invoerverbinding opzet, opent ook de TCP-verbinding, dus er is geen extra koppeling nodig. De verbinding wordt geauthenticeerd met dezelfde certificaten; het servercertificaat moet overeenkomen met het certificaat dat in de lopende invoersessie is gezien.
- **Doorgeven.** Een computer in het midden streamt de bestanden rechtstreeks door en schrijft ze niet naar zijn schijf.
- **Grootte.** Bestanden worden in stukken gestreamd, dus hun grootte beïnvloedt het geheugengebruik niet. Overdrachten draaien in eigen threads, zodat de invoer tijdens een groot kopieerwerk responsief blijft.
- **Ontvangen bestanden.** De laatste twee downloads blijven in de cache tot een herstart, zodat dezelfde bestanden opnieuw plakken werkt zonder tweede download.
- **Beschikbaarheid.** De broncomputer moet nog verbonden zijn en de gekopieerde bestanden nog hebben op het moment dat je plakt.

## Welke computers kunnen meedoen

macOS en Windows hebben bestandsoverdracht, in elke combinatie. Een andere computer kondigt dit aan als hij verbinding maakt. Linux doet niet mee met bestandsaanbiedingen of slepen, en een Windows-computer met een versie van vóór deze functie ook niet. Toetsenbord, muis en tekstklembord werken met hen zoals gewoonlijk.

Voor zo’n andere computer maakt het instellingenvenster **Bestanden verzenden** en **Bestanden ontvangen** grijs en zegt het “De andere computer ondersteunt bestandsoverdracht nog niet”, of “Deze computer ondersteunt bestandsoverdracht nog niet” als deze computer degene is die het niet kan. De waarden van de schakelaars worden niet gewijzigd.

Als je bestanden sleept naar een andere computer die ze niet kan ontvangen, krijg je een melding (een macOS-melding, of een ballonmelding in het systeemvak op Windows). Als een andere computer een bestandskopie aankondigt bij een computer die geen bestanden kan ontvangen, verschijnt er een opmerking in het instellingenvenster.

## Bestanden over de schermrand slepen

Het kopiëren en slepen van bestanden op Windows is nieuw en moet nog beter getest worden. Reken op ruwe kantjes en [meld wat je tegenkomt](https://github.com/xanto-ai/roamkey/issues).

Selecteer op Windows bestanden of mappen in Verkenner of op het bureaublad, houd de linkermuisknop ingedrukt en steek de ingestelde schermrand over. Een klein pictogram met de naam en het aantal volgt de aanwijzer op de andere computer. Laat los boven een Verkenner-venster of het bureaublad en de bestanden worden daar gekopieerd. Druk op Esc voordat je loslaat om te annuleren. De bronbestanden blijven waar ze zijn en het klembord wordt niet aangeraakt.

![Tussen twee Macs: een bestand wordt vanuit een map over de rand van het scherm gesleept en in een map op de andere computer neergezet; het origineel blijft waar het is](/media/drag-file.webp)

Slepen werkt in beide richtingen, tussen Windows en macOS en tussen twee Windows-computers.

## Neerzetten in een programmavenster op Windows

Neerzetten in een programmavenster, zoals een uploadgebied in een browser of een chatvenster, is **experimenteel**. RoamKey geeft de bestanden over zodra ze allemaal zijn aangekomen. Houd het venster en de aanwijzer op de plek waar je losliet, binnen een paar pixels. Een nieuwe klik, toetsaanslag of scrollbeweging, een ander venster op de voorgrond of een aanwijzer die is weggegaan, annuleert de overdracht. Op macOS mag de aanwijzer na het loslaten worden weggehaald; op Windows niet.

Na een geannuleerde overdracht blijven de bestanden bewaard in `%LOCALAPPDATA%\RoamKey\Cache\drops\` en worden ze in Verkenner getoond. Mappen daar worden na een dag opgeruimd. Hetzelfde gebeurt als je loslaat boven de taakbalk of een andere plek die geen bestanden kan ontvangen. Ook in programma’s die als beheerder draaien, kun je niet neerzetten.

## Bestandsnamen en koppelingen op Windows

- **Bestandsnamen.** Namen die Windows niet toestaat, worden bij aankomst gewijzigd: verboden tekens worden `_`, gereserveerde namen zoals `CON` krijgen een `_`, spaties en punten aan het eind worden verwijderd en te lange namen worden ingekort. Een naam die al bestaat, krijgt een nummer (`report (1).txt`). Een melding toont wat is hernoemd. Als het uiteindelijke pad langer zou zijn dan 259 tekens, mislukt de overdracht en wordt dat gemeld.
- **Symbolische koppelingen** en junctions worden niet overgedragen. Een gesleepte map die een koppeling bevat, wordt helemaal niet overgedragen en een melding zegt waarom. Bij het plakken worden de koppelingen weggelaten en komt de rest aan met een melding.

## Beperkingen op Windows

- **Meldingen hebben het venster of het pictogram in het systeemvak nodig.** Windows-meldingen zijn ballonmeldingen in het systeemvak die de RoamKey-app toont. Als alleen de achtergrondservice draait (`roamkey daemon`), worden ze niet getoond; het logboek zegt alleen dat een melding niet is getoond, zonder de tekst ervan.
- **Toegang tot beheerde mappen.** Als *Toegang tot beheerde mappen* in Windows-beveiliging aan staat (standaard staat het uit), kan Windows RoamKey blokkeren bij het schrijven naar het bureaublad of Documenten en een eigen vraag tonen. Dit is niet getest.
- **Tabbladen in Verkenner en speciale plekken.** Neerzetten in een Verkenner-venster met tabbladen (Windows 11) werkt alleen als RoamKey kan bepalen welk tabblad onder de aanwijzer ligt. Kan dat niet, of toont het venster Start, Deze pc, een bibliotheek, de Prullenbak, zoekresultaten of de inhoud van een zipbestand, dan gaan de bestanden naar de ontvangstmap (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) en worden ze in Verkenner getoond. Laat je los boven het pictogram van een submap, dan gaan de bestanden in de map die het venster toont, niet in de submap. Pictogrammen die op het bureaublad worden neergezet, worden door Windows geplaatst, niet bij de aanwijzer.
- **Grote overdrachten** tonen de melding “ontvangen” zodra 50 MB is aangekomen, zonder de totale grootte.

## Beperkingen op elk systeem

- **Niet naast de hoofdcomputer.** Bestanden slepen van een bestuurde computer die niet naast de hoofdcomputer staat naar de hoofdcomputer, wordt niet ondersteund, omdat de aanwijzer langs een andere bestuurde computer zou moeten. Kopieer en plak in plaats daarvan. Nog twee beperkingen van slepen staan in [Schik je computers](/docs/arranging-computers/#limits).
- **Trage eerste gegevens.** Een overdracht die 30 seconden niets ontvangt, wordt als verbroken verbinding beschouwd; dit geldt ook tussen Macs. De eerste gegevens van een overdracht kunnen tot 2 minuten duren, zodat het systeem tijd heeft om om toegang te vragen. Bestanden die alleen in de cloud bestaan (OneDrive, iCloud) en die het systeem niet binnen die tijd kan downloaden, kunnen worden gemeld als verbroken verbinding.
- **Tekst.** De beperkingen van klembordtekst staan in [Hoe klembordsynchronisatie werkt](/docs/clipboard-sync/#limits).

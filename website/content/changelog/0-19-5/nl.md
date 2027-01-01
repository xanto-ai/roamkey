---
title: RoamKey 0.19.5
description: Bedien een Mac weer na een herstart van de beeldschermservice en houd de aanwijzer op echte schermen in plaats van onzichtbare virtuele schermen.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: De woorden RoamKey 0.19.5 naast het RoamKey-logo
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 is uitgebracht op 2026-12-30. Deze versie lost twee macOS-problemen op waardoor een bestuurde Mac onbereikbaar kon worden of de aanwijzer naar een scherm kon gaan dat je niet kon zien. De vorige openbare versie was 0.19.2.

![Een venster van een bestuurde Mac toont Studio Mac, verbonden met MacBook, met de knoppen Disconnect en Make This the Host Instead](/media/window-member.en.webp)

## Een Mac kan weer worden bestuurd nadat de beeldschermservice opnieuw is gestart

Als het scherm van een Mac zwart werd en macOS om het wachtwoord vroeg zonder dat de Mac opnieuw was gestart, kon RoamKey blijven draaien zonder een werkende verbinding met het scherm van die Mac. De aanwijzer weigerde er dan binnen te gaan. RoamKey afsluiten of een nieuwere versie installeren verving het achtergebleven achtergrondproces niet.

In 0.19.5 stopt het achtergrondproces samen met de app die het startte. Bij het starten vervangt RoamKey ook een proces dat is achtergebleven. Installeer deze versie op de Mac waar je de aanwijzer naartoe beweegt, vooral als die Mac dit probleem heeft laten zien.

## De aanwijzer blijft op schermen die je kunt zien

Sommige programma’s voor bediening op afstand voegen naast een monitor een virtueel scherm toe. Eerdere versies van RoamKey konden de aanwijzer daarheen sturen. Klikken werkte dan, maar er was niets zichtbaar. RoamKey 0.19.5 gebruikt in plaats daarvan echte schermen en AirPlay-schermen. Een Mac zonder monitor gebruikt nog steeds zijn virtuele scherm en kan dus worden bestuurd.

## Werk elke computer bij

Installeer 0.19.5 op al je computers zodat ze dezelfde versie gebruiken. Deze versie verandert niets aan het gedrag van Windows. Eén versie op alle computers voorkomt wel verschillen tussen de host en de computers die hij bestuurt.

Het macOS-installatieprogramma is door Apple genotariseerd. Het Windows-installatieprogramma, het hoofdprogramma en het verwijderprogramma zijn ondertekend en voorzien van een tijdstempel. Download de installatieprogramma’s via de [downloadpagina](/download/) of bekijk de [release op GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Je instellingen en verbindingen blijven behouden wanneer je deze versie over de vorige installeert.

[^release]: Release-opmerkingen en bestanden van RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.

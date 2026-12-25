---
title: Een andere computer de hoofdcomputer maken zonder de opstelling kwijt te raken
description: Klik op een bestuurde computer op Zelf hoofdcomputer worden om de rol van hoofdcomputer daarheen te verplaatsen. Wat de andere computers doen en wat je doet als de hoofdcomputer offline is.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het wisselen van hoofdcomputer, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Klik op een bestuurde computer op **Zelf hoofdcomputer worden**. Deze computer wordt de hoofdcomputer en de oude hoofdcomputer wordt een bestuurde computer. De opstelling blijft gelijk: alle computers behouden hun onderlinge posities. De andere computers volgen de nieuwe hoofdcomputer vanzelf.

![Een bestuurde computer wordt met één klik de hoofdcomputer en toont dezelfde opstelling](/media/handover.en.webp)

## Wat de andere computers doen

De oude hoofdcomputer meldt het aan de andere computers via zijn versleutelde verbindingen, en alleen computers die bij hem horen krijgen de melding. Ze sluiten zich zonder te vragen aan bij de nieuwe hoofdcomputer, onder twee voorwaarden: de nieuwe hoofdcomputer staat in de opstelling die ze hebben bewaard, en je hebt op die computers niet op **Verbreken** geklikt.

- Een computer waarop **Vragen voordat je verbindt** aan staat, vraagt het wel: ‘De hoofdcomputer heeft overgedragen aan “…”. Verbinden met die computer?’, met de naam van de nieuwe hoofdcomputer tussen de aanhalingstekens.
- Een computer die op dat moment offline was, volgt zodra hij terugkomt.

![De vraag op een bestuurde computer nadat zijn hoofdcomputer het heeft overgedragen aan een andere computer, met de knoppen “Niet verbinden” en “Verbinden”](/media/window-handed-over.en.webp)

## Welke computers als toegestaan gelden

De computers die al in de opstelling stonden, worden op de nieuwe hoofdcomputer behandeld als toegestaan. Ze tonen niet “Wacht op toevoeging”, maken meteen verbinding en nemen hun oude cellen in.

Computers die na de overdracht verschijnen, wachten zoals gewoonlijk om toegevoegd te worden, en je sleept ze erin. Zie [Een computer toevoegen](/docs/adding-a-computer/).

## Als de oude hoofdcomputer offline is

Als de oude hoofdcomputer offline is, is de knop uitgeschakeld en staat erop “De hoofdcomputer is offline. Verbreek eerst de verbinding en maak deze computer dan de hoofdcomputer”.

1. Klik op **Verbreken**.
2. Klik op **Instellen als hoofdcomputer**.

![Het venster van een bestuurde computer waarvan de hoofdcomputer offline is](/media/window-host-offline.en.webp)

Dit is geen overdracht, dus de andere computers moeten op de nieuwe hoofdcomputer opnieuw worden toegevoegd.

## Andere meldingen

- “Overnemen mislukt: de hoofdcomputer antwoordde niet”
- “Overnemen mislukt: de hoofdcomputer weigerde”
- “De hoofdcomputer draait een oudere versie van RoamKey die niet kan overdragen”
- “De hoofdcomputer draagt over aan een andere computer”

## Beperkingen

Een computer met een versie van vóór het opstellingscanvas kan de rol van hoofdcomputer niet overnemen of laten overnemen. De andere beperkingen van de opstelling staan in [Schik je computers](/docs/arranging-computers/#limits).

Wat een bestuurde computer doet als er zonder overdracht een andere hoofdcomputer verschijnt, staat in [Wie een computer mag besturen](/docs/who-may-control/).

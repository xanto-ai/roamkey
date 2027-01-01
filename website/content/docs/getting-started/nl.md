---
title: RoamKey instellen op twee of meer computers
description: Open RoamKey op elke computer, maak er één de hoofdcomputer, sleep de andere erin en steek de schermrand over. Met de drie rollen die een computer kan hebben.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over de eerste installatie, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.5
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Open RoamKey op elke computer. Klik op de computer met het toetsenbord en de muis op **Instellen als hoofdcomputer**. De andere computers verschijnen vanzelf, en je sleept elke computer die je herkent naar de opstelling. Duw dan de aanwijzer over de schermrand om de volgende computer te besturen. Je typt geen adres in.

## Voordat je begint

Installeer RoamKey op elke computer; zie [RoamKey installeren](/docs/installation/). De computers moeten op hetzelfde lokale netwerk zitten. Gebruik RoamKey alleen op een netwerk dat je vertrouwt; de redenen staan in [Hoe RoamKey de verbinding versleutelt](/docs/encryption/).

![Het RoamKey-venster voordat er iets is verbonden: de naam en het adres van de computer en de knop “Instellen als hoofdcomputer”](/media/window-home.en.webp)

## De hoofdcomputer instellen en de andere computers verbinden

1. Open RoamKey op elke computer. Elke computer toont hetzelfde kleine venster: de naam van de computer, zijn adres op het lokale netwerk, een knop **Instellen als hoofdcomputer** en de tip “De hoofdcomputer is de computer met het toetsenbord en de muis”. De statusregel zegt “Wachten op een hoofdcomputer…”.
2. Klik op de computer waarop het toetsenbord en de muis zijn aangesloten op **Instellen als hoofdcomputer**. Het venster wordt groter en begint met “Zoeken naar computers in de buurt…”.
3. De andere computers verschijnen één voor één in dat venster, als kaarten in een gedeelte **Computers die wachten om toegevoegd te worden** onder het canvas. De status op elke kaart is “Wacht op toevoeging”. Een computer die zich nog nooit bij een hoofdcomputer heeft aangemeld, hoeft aan zijn eigen kant niets te bevestigen, maar de hoofdcomputer maakt er nog geen verbinding mee.
4. Sleep de kaart van elke computer die je herkent omhoog naar de opstelling en laat los waar je die computer wilt hebben. De hoofdcomputer maakt er verbinding mee, zet zijn tegel daar neer en onthoudt hem. Vanaf dat moment verbindt hij vanzelf en wordt het je niet opnieuw gevraagd. De sluitknop op een kaart (**Niet toevoegen**) laat de computer onverbonden en haalt de kaart weg.
5. Sleep de tegels totdat ze overeenkomen met hoe de computers op je bureau staan.
6. Beweeg de aanwijzer over de schermrand waar de tegel van een computer de tegel van deze computer raakt. Het toetsenbord en de muis besturen nu die computer. Je kunt doorgaan: een tegel voorbij die computer bereik je door op zijn beurt de rand van die computer over te steken.

![Klikken op “Instellen als hoofdcomputer” en daarna de kaarten van twee computers naar de opstelling slepen, waar ze verbonden tegels worden](/media/setup.en.webp)

Stap 3 en 4 worden uitvoerig beschreven in [Een computer toevoegen](/docs/adding-a-computer/), stap 5 in [Schik je computers](/docs/arranging-computers/). Een computer die al bij een andere hoofdcomputer hoort, of die eerst vraagt, gedraagt zich anders; zie [Wie een computer mag besturen](/docs/who-may-control/).

## Na de eerste installatie

Het venster sluiten verbreekt niets: RoamKey blijft draaien in de menubalk of het systeemvak.

Een computer die later RoamKey opent terwijl het venster van de hoofdcomputer zichtbaar is, verschijnt vanzelf als een kaart die wacht om toegevoegd te worden. Klik op **Zoeken** als er een is gemist.

Kan het automatisch zoeken een computer niet vinden, bijvoorbeeld op een gastenwifi die apparaten van elkaar afschermt, voeg hem dan met de hand toe. Zie [Een computer toevoegen via het IP-adres](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## De drie rollen

Elke computer heeft precies één van drie toestanden.

| Rol | Wat je ziet | Wat het betekent |
| --- | --- | --- |
| Stand-by | Het beginscherm met **Instellen als hoofdcomputer** | Er wordt niets gedeeld. De computer kan door een hoofdcomputer worden gevonden. |
| Hoofdcomputer | Een groter venster met het canvas voor de opstelling (één tegel per computer), daaronder een gedeelte **Computers die wachten om toegevoegd te worden** met één kaart voor elke nieuwe computer, **Zoeken** en **Niet langer hoofdcomputer zijn** | Het toetsenbord en de muis zijn hier aangesloten. Alleen het toetsenbord en de muis van de hoofdcomputer kunnen naar andere computers overgaan. De hoofdcomputer houdt een verbinding open met elke ingeschakelde computer, dus elke tegel toont of hij verbonden is. Een computer die nog niet is toegevoegd, is niet verbonden. |
| Bestuurd | “Verbonden met de hoofdcomputer”, de naam van de hoofdcomputer, **Zelf hoofdcomputer worden** en **Verbreken** | Een hoofdcomputer bestuurt deze computer; toetsenbord, muis, klembord en bestanden worden gedeeld. Het eigen toetsenbord en de eigen muis van deze computer bedienen alleen deze computer. |

![Het venster van een bestuurde computer: verbonden met zijn hoofdcomputer, met de knoppen “Verbreken” en “Zelf hoofdcomputer worden”](/media/window-member.en.webp)

Om de rol van hoofdcomputer naar een bestuurde computer te verplaatsen, zie [Een andere computer de hoofdcomputer maken](/docs/changing-the-host/).

## Niet langer hoofdcomputer zijn

**Niet langer hoofdcomputer zijn** brengt de hoofdcomputer terug naar het beginscherm, en de computers die hij bestuurde gaan terug naar stand-by. Verbindingen die de hoofdcomputer heeft gemaakt, blijven in zijn instellingen staan, uitgeschakeld, en de opstelling ook. De posities zijn er nog de volgende keer dat deze computer de hoofdcomputer wordt.

Verbindingen die je in een eerdere versie met de hand hebt ingesteld, blijven in beide richtingen werken zoals voorheen; zie [Bijwerken](/docs/installation/#upgrade-to-a-new-version).

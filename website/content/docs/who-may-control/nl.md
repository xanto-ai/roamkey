---
title: Wie een computer mag besturen en wanneer hij eerst vraagt
description: Wanneer een computer zich uit zichzelf bij een hoofdcomputer aanmeldt, wanneer hij je eerst vraagt, wat Verbreken doet en wat er gebeurt als de hoofdcomputer offline gaat of wisselt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het aanmelden bij een hoofdcomputer, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Een computer meldt zich in één situatie uit zichzelf bij een hoofdcomputer aan: hij heeft zich nog nooit bij een hoofdcomputer aangemeld, ziet er precies één en heeft sinds het starten van RoamKey geen andere hoofdcomputer gezien. In elke andere situatie vraagt hij het je, of doet hij niets. Een computer die zich al eerder bij een hoofdcomputer heeft aangemeld, accepteert alleen die hoofdcomputer.

![Het venster van een bestuurde computer: verbonden met zijn hoofdcomputer, met de knoppen “Verbreken” en “Zelf hoofdcomputer worden”](/media/window-member.en.webp)

## Wat er in elke situatie gebeurt

De tabel beschrijft de computer die zou worden bestuurd. In de meldingen staat NAME voor de naam van de hoofdcomputer.

| Situatie | Wat er gebeurt |
| --- | --- |
| Hij heeft zich nog nooit bij een hoofdcomputer aangemeld, ziet er precies één en heeft sinds het starten van RoamKey geen andere hoofdcomputer gezien | Hij meldt zich automatisch bij die hoofdcomputer aan, na ongeveer 3 seconden kijken voor het geval op hetzelfde moment een andere hoofdcomputer verschijnt. |
| Hij heeft zich nog nooit bij een hoofdcomputer aangemeld, ziet er precies één, maar heeft er sinds het starten van RoamKey twee of meer gezien | Hij meldt zich niet uit zichzelf aan. Hij vraagt het, zoals bij een nieuwe hoofdcomputer als **Vragen voordat je verbindt** aan staat: ‘“NAME” wil deze computer besturen. Liever daarmee verbinden?’ met **Verbinden** en **Niet verbinden**. |
| Hij heeft zich nog nooit bij een hoofdcomputer aangemeld en ziet er meerdere | Hij toont ze in een lijst (“Er zijn meerdere hoofdcomputers in de buurt. Kies er een”) en wacht tot je er met **Verbinden** een kiest. Als je er een afwijst, worden de rest nog steeds niet automatisch verbonden. |
| Hij heeft zich al eerder bij een hoofdcomputer aangemeld | Hij accepteert alleen die hoofdcomputer. Als de hoofdcomputer terugkomt, wordt de verbinding vanzelf hervat. |
| Een andere hoofdcomputer verschijnt | Hij meldt zich niet aan. Hij vraagt: ‘“NAME” wil deze computer besturen. Liever daarmee verbinden?’ met **Verbinden** en **Niet verbinden**. Als je verbindt, verliest de vorige hoofdcomputer meteen de toegang. **Niet verbinden** wordt onthouden totdat RoamKey opnieuw start. |
| **Vragen voordat je verbindt** staat aan | Over elke nieuwe hoofdcomputer wordt eerst gevraagd. Hoofdcomputers waar hij al bij hoort, verbinden zonder te vragen opnieuw. |
| Je hebt op **Verbreken** geklikt | De hoofdcomputer verliest meteen de toegang en de computer keert terug naar het beginscherm. Hij maakt nooit uit zichzelf opnieuw verbinding: als die hoofdcomputer op het netwerk is, biedt het beginscherm ‘Opnieuw verbinden met “NAME”’, en alleen klikken daarop herstelt de verbinding. Ook klikken op **Instellen als hoofdcomputer** op deze computer beëindigt de verbroken toestand. |

![De vraag die een computer stelt voordat hij verbinding maakt met een hoofdcomputer waartoe hij niet behoort, met de knoppen “Niet verbinden” en “Verbinden”](/media/window-stranger-host.en.webp)

## Vragen voordat je verbindt

De schakelaar **Vragen voordat je verbindt** staat in **Instellingen**, in de groep Verbindingen van andere computers. Zet hem aan als een computer zich nooit zonder jouw antwoord bij een nieuwe hoofdcomputer mag aanmelden. Totdat je hebt geantwoord, wordt de computer niet in het venster van die hoofdcomputer getoond.

![De schakelaar “Vragen voordat je verbindt” in het venster “Instellingen”, ingeschakeld](/media/window-ask-before.en.webp)

Het overzicht van hoofdcomputers die een computer heeft gezien, wordt alleen bewaard zolang RoamKey draait. De reden staat in [Hoe RoamKey de verbinding versleutelt](/docs/encryption/#how-a-computer-decides-to-join).

## Als de hoofdcomputer offline gaat of geen hoofdcomputer meer is

Als de hoofdcomputer van het netwerk verdwijnt omdat hij is gestopt of in de slaapstand is gegaan, blijft de bestuurde computer op zijn scherm en toont hij “De hoofdcomputer is offline”. Hij herstelt zichzelf als de hoofdcomputer terugkomt.

Als de hoofdcomputer geen hoofdcomputer meer is, keert de computer terug naar het beginscherm maar onthoudt hij hem nog steeds, en meldt hij zich weer bij hem aan als hij opnieuw hoofdcomputer wordt.

## Twee hoofdcomputers tegelijk

Een computer die zelf een hoofdcomputer is, meldt zich nooit bij een andere hoofdcomputer aan. Als twee computers ongeveer tegelijk hoofdcomputer worden, blijven beide hoofdcomputer en vragen de andere computers je om te kiezen.

![Het venster van een computer die twee hoofdcomputers in de buurt ziet en vraagt met welke hij verbinding moet maken](/media/window-choose-host.en.webp)

Om de rol van hoofdcomputer bewust van de ene computer naar de andere te verplaatsen, zie [Een andere computer de hoofdcomputer maken](/docs/changing-the-host/). Hoe de hoofdcomputer een computer behandelt die zich aankondigt, staat in [Een computer toevoegen](/docs/adding-a-computer/).

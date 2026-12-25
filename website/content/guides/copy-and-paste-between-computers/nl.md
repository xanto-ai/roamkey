---
title: Kopiëren en plakken tussen twee computers met RoamKey
description: Wat de klembordsynchronisatie van RoamKey doet, waar de grenzen liggen (platte tekst tot 100 MiB, bestanden op macOS en Windows) en hoe je haar voor één computer uitzet.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t004
product: 0.19.2
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Kopieer tekst op de ene computer, beweeg de aanwijzer naar een andere en plak: RoamKey stuurt de tekst mee. Het verwerkt platte tekst tot 100 MiB per keer kopiëren, en op macOS en Windows ook bestanden en mappen. Delen staat aan voor nieuwe verbindingen, en elke richting heeft voor elke computer een eigen schakelaar, dus je kunt het uitzetten.

## Tekst kopiëren

1. Selecteer tekst op de ene computer en kopieer hem zoals gewoonlijk.
2. Beweeg de aanwijzer naar de andere computer.
3. Plak zoals gewoonlijk.

![Op een Mac gekopieerde tekst wordt geplakt in een venster op een Windows-computer](/media/clipboard.en.webp)

Het werkt in beide richtingen en tussen verschillende systemen. Het werkt ook met een computer die niet naast de hoofdcomputer staat. Tussen twee bestuurde computers loopt de tekst via de hoofdcomputer.

Het delen begint zodra een computer verbinding maakt. Je hoeft de aanwijzer er niet eerst naartoe te bewegen. Eén detail: tekst die je hebt gekopieerd voordat je een computer toevoegde, wordt achteraf niet verstuurd. Kopieer hem opnieuw.

## Bestanden kopiëren op macOS en Windows

1. Kopieer bestanden of mappen in Finder of in Verkenner.
2. Beweeg de aanwijzer naar de andere computer.
3. Druk op Command+V op macOS of op Ctrl+V op Windows.

Bij het kopiëren wordt alleen de lijst met bestanden aangekondigd. De bestanden zelf worden, versleuteld, verstuurd als je plakt. Dit betekent dat de computer waarvan je hebt gekopieerd op dat moment nog verbonden moet zijn en de bestanden nog moet hebben.

![Twee bestanden die op een Mac zijn gekopieerd, verschijnen na het plakken in een map op een andere Mac](/media/files.en.webp)

- Plak op een Mac één keer in een Finder-venster of op het bureaublad en ga verder met iets anders. De bestanden verschijnen in die map als ze compleet zijn. De eerste keer vraagt macOS of RoamKey Finder mag besturen.
- In elke andere app op een Mac plakt RoamKey niet zelf als het downloaden langer dan 15 seconden duurt. Het laat je weten wanneer de bestanden klaar zijn, en je drukt nogmaals op Command+V.
- Op een Mac toont een klein venster in de rechterbovenhoek wat er binnenkomt, met een knop om te annuleren. Op Windows toont een download van meer dan 50 MB bij het begin een bericht.
- Alleen de gewone plaksneltoets wordt zo afgehandeld. Plakken via een menu werkt zoals gewoonlijk.

![Het kleine venster in de hoek van een Mac: één lopende overdracht met voortgangsbalk en één die klaar is](/media/window-transfer.en.webp)

Het kopiëren van bestanden van en naar Windows is nieuw en moet nog beter getest worden. Linux ondersteunt het kopiëren van bestanden nog niet. De details staan in [Bestanden kopiëren](/docs/copying-files/).

## De beperkingen

- **Alleen platte tekst.** Opmaak blijft niet behouden. Afbeeldingen worden niet gesynchroniseerd, en opgemaakte tekst ook niet.
- **Tot 100 MiB per keer kopiëren.** De limiet telt bytes in UTF-8, niet tekens: een Engelse letter neemt één byte in en de meeste Chinese tekens nemen er drie in. Langere tekst wordt niet verstuurd, en een melding zegt dat. Hij blijft op het klembord van de computer waarop je hem hebt gekopieerd.
- **Lange tekst vraagt iets meer.** Het kopiëren van tekst die langer is dan een paar kilobyte, is nieuw en alleen op macOS getest, nog niet op Windows of Linux. Beide computers hebben een versie nodig die lange tekst ondersteunt, en de TCP-poort van RoamKey moet openstaan. Op Linux heeft het enkele eigen beperkingen. Zie [Lange tekst](/docs/clipboard-sync/#long-text).
- **De andere computer moet verbonden zijn.** Een kopie die op een bestuurde computer is gemaakt terwijl de hoofdcomputer niet verbonden is, wordt niet bewaard voor later.
- **Zeer snelle kopieën.** RoamKey kijkt met korte tussenpozen naar het klembord. Twee kopieën die vrijwel op hetzelfde moment worden gemaakt, kunnen als één aankomen.

## Het voor één computer uitzetten

Elke verbinding heeft vier schakelaars. Tekst en bestanden staan los van elkaar, en de twee richtingen ook.

| Schakelaar in Instellingen | Wat hij toestaat |
| --- | --- |
| **Klembord delen met de andere computer** | Tekst die je op deze computer kopieert, gaat naar die computer |
| **Klembord van de andere computer accepteren** | Tekst die op die computer is gekopieerd, wordt op het klembord van deze computer gezet |
| **Bestanden verzenden** | Bestanden die je op deze computer kopieert of sleept, kunnen naar die computer gaan |
| **Bestanden ontvangen** | Bestanden die op die computer zijn gekopieerd of gesleept, kunnen op deze computer aankomen |

Om ze op de hoofdcomputer te wijzigen:

1. Open in het venster van de hoofdcomputer het menu op de tegel van de computer en kies **Details…**. Instellingen opent met de rij van die computer uitgeklapt.
2. Zet de schakelaars uit die je niet wilt.

![De vier deelschakelaars van een verbinding in het venster “Instellingen”: twee voor het klembord en twee voor bestanden, allemaal ingeschakeld](/media/window-sharing.en.webp)

De wijziging werkt meteen en blijft na een herstart behouden. Voor elke richting worden beide computers gecontroleerd, dus een richting is gesloten zodra een van de twee hem heeft uitgezet. Op een bestuurde computer staan de schakelaars voor de hoofdcomputer in **Instellingen**, onder Verbindingen van andere computers.

Als je de tekstschakelaars uitzet, blijft het kopiëren van bestanden aan staan, en omgekeerd. Voor een computer die geen bestanden kan ontvangen, zoals een Linux-computer, zijn **Bestanden verzenden** en **Bestanden ontvangen** grijs.

## Wachtwoorden erbuiten houden

Sommige kopieën mogen de computer nooit verlaten.

- Kies in **Instellingen**, onder Privacy van het klembord, **Beheren** en kies de apps waarvan gekopieerde inhoud nooit wordt gedeeld, bijvoorbeeld een wachtwoordbeheerder. RoamKey kijkt welke app op het moment van kopiëren vooraan staat.
- Op macOS blijven kopieën die een app als verborgen markeert, automatisch buiten beschouwing. De meeste wachtwoordbeheerders markeren hun kopieën zo.

![Het venster “Privacy van het klembord” met twee uitgesloten apps en een keuzelijst om er nog een toe te voegen](/media/window-clipboard-privacy.en.webp)

De lijst wordt per computer bewaard, dus stel haar in op elke computer waarop je wachtwoorden kopieert.

## Waar je meer kunt lezen

- [Klembordsynchronisatie](/docs/clipboard-sync/) beschrijft elke schakelaar en de bijbehorende sleutels in het configuratiebestand.
- [Bestanden kopiëren](/docs/copying-files/) behandelt het slepen van bestanden over de schermrand en de beperkingen op Windows.
- [Versleuteling](/docs/encryption/) legt uit hoe de verbinding tussen de computers wordt beschermd.

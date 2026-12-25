---
title: Een computer toevoegen met Toestaan, Zoeken of het IP-adres
description: Hoe een nieuwe computer op de hoofdcomputer terechtkomt. Wat Toestaan en Negeren doen, wanneer je op Zoeken drukt en hoe je een computer via het IP-adres toevoegt als hij niet wordt gevonden.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het toevoegen van een computer, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Een nieuwe computer verschijnt op de hoofdcomputer onder **Nieuwe computers gevonden**. Klik op **Toestaan** om hem te verbinden, of op **Negeren** om hem buiten beschouwing te laten. Ontbreekt een computer, klik dan op **Zoeken** om opnieuw te zoeken. Kan het zoeken hem niet vinden, voeg hem dan toe via zijn IP-adres in **Instellingen**.

![Klikken op “Instellen als hoofdcomputer” en daarna op “Toestaan” bij twee gevonden computers, die vervolgens als verbonden tegels verschijnen](/media/setup.en.webp)

## Een nieuwe computer toestaan of negeren

Een computer die op deze hoofdcomputer nog nooit is toegestaan en aankondigt “ik hoor bij jou”, wordt niet verbonden. Hij staat in het venster van de hoofdcomputer in het gedeelte **Nieuwe computers gevonden**. Dat gedeelte legt uit: “Zodra je een computer toestaat, ontvangt die je toetsenbord- en muisinvoer en deelt hij het klembord en bestanden met deze computer. Sta alleen computers toe die je herkent.” Elke rij toont de naam en het adres van de computer, en twee knoppen.

- **Toestaan** maakt meteen verbinding met de computer, zet hem op het canvas en onthoudt hem. Die vermelding is de verbinding zelf in de configuratie van de hoofdcomputer. Als die computer opnieuw opstart of van adres verandert, of als jij geen hoofdcomputer meer bent en het daarna weer wordt, maakt hij zonder te vragen opnieuw verbinding. Klembord en bestanden worden vanaf het moment van verbinden gedeeld volgens de gebruikelijke schakelaars (zie [Standaardinstellingen voor delen](/docs/configuration/#sharing-defaults)); je hoeft de aanwijzer er niet eerst naartoe te bewegen. Wat je kopieerde voordat je op **Toestaan** klikte, wordt achteraf niet verstuurd; kopieer het opnieuw. Waar de tegel terechtkomt, staat in [Je computers schikken](/docs/arranging-computers/).
- **Negeren** maakt geen verbinding en haalt de melding weg. Een computer die je hebt genegeerd, blijft stil, ook als hij offline gaat en terugkomt of van adres verandert, totdat je op **Zoeken** klikt of deze computer opnieuw de hoofdcomputer maakt. De keuze wordt in de configuratie bewaard en geldt dus ook na een herstart van RoamKey.

Er kunnen meerdere computers tegelijk wachten, en elke computer wordt apart toegestaan of genegeerd. Voor **Toestaan** en **Negeren** is er geen equivalent op de opdrachtregel.

![Het venster van de hoofdcomputer met één verbonden computer en twee nieuwe in de lijst eronder, elk met een knop “Negeren” en een knop “Toestaan”](/media/window-allow.en.webp)

## Voordat je op Toestaan klikt

Totdat je op **Toestaan** klikt, maakt de hoofdcomputer geen verbinding met die computer en krijgt hij geen plek op het canvas. De hoofdcomputer stuurt hem geen toetsenbord- of muisinvoer, geen klembordtekst en geen meldingen over bestanden, en negeert elke klembordwijziging die die computer probeert door te voeren.

De melding blijft staan totdat je iets doet; er is geen time-out. Ze verdwijnt als de computer het netwerk verlaat (ongeveer tien seconden nadat zijn aankondigingen ophouden) en komt terug als de computer nog steeds wacht. Een venster van de hoofdcomputer dat niet zichtbaar is, springt niet naar voren en stuurt geen melding; de melding staat er als je het venster opent. Als je geen hoofdcomputer meer bent, verdwijnen alle meldingen. Computers die je hebt genegeerd, blijven genegeerd tot de volgende keer **Zoeken**.

Op de computer die wordt toegestaan en zich al bij deze hoofdcomputer heeft aangemeld, staat in het venster “Wachten tot de hoofdcomputer verbinding maakt”. Eronder staat een regel met de naam van de hoofdcomputer tussen aanhalingstekens: ‘Als “…” een melding toont, klik daar dan op “Toestaan”’. Dezelfde tekst verschijnt ook als de hoofdcomputer nog niet heeft verbonden, dus hij betekent niet altijd dat er een melding wacht.

![Het venster van een computer die een hoofdcomputer heeft gekozen en wacht tot daar op “Toestaan” is geklikt](/media/window-member-waiting.en.webp)

## Computers waarover niets wordt gevraagd

Over computers waarmee deze hoofdcomputer verbond in een versie van vóór **Toestaan**, en over computers die je via het IP-adres hebt toegevoegd, wordt niets gevraagd. Zie [Hoe RoamKey de verbinding versleutelt](/docs/encryption/#known-risks).

**Toestaan** beschermt tegen computers die de hoofdcomputer nooit heeft vertrouwd. Het neemt het vertrouwen niet terug dat deze computer eerder heeft gegeven. Een computer waarbij deze computer zich ooit als hoofdcomputer heeft aangemeld, blijft in de lijst met geautoriseerde computers van deze computer staan (**Instellingen**, Verbindingen van andere computers) totdat je de verbinding ermee verbreekt of je bij een andere hoofdcomputer aanmeldt. Als je van deze computer de hoofdcomputer maakt, wordt hij daar niet uit verwijderd, zodat die oudere hoofdcomputer nog zonder **Toestaan** kan verbinden. Verwijder hem uit die lijst als hij dat niet meer mag.

## Een toestemming intrekken

Kies **Verwijderen** op de tegel van de computer, of verwijder de computer in **Instellingen** onder Verbindingen naar andere computers. Na de volgende keer **Zoeken**, of de volgende keer dat deze computer de hoofdcomputer wordt, wordt er opnieuw gevraagd.

## Opnieuw zoeken met Zoeken

**Zoeken** zoekt opnieuw en toont “Zoeken naar computers in de buurt…”. Het zoeken stopt na 15 seconden, of eerder als er nieuwe computers zijn gevonden en er 4 seconden niets nieuws is bijgekomen. Daarna meldt het een van deze resultaten:

- “N computers gevonden”, of “Geen nieuwe computers in de buurt”. De tweede melding verschijnt niet zolang er nog computers op je **Toestaan** wachten, zodat ze nooit naast hun meldingen staat.
- “N nieuwe computers gevonden, wachten op jouw toestemming” als de nieuwe computers op je **Toestaan** wachten, of “N nieuwe computers gevonden, M wachten op jouw toestemming” als slechts een deel ervan wacht. Zodra je ze allemaal hebt toegestaan of genegeerd, verandert de regel in “N computers gevonden”.

Computers die al in het venster staan, houden hun positie en verbinding. Een computer die je van het canvas hebt verwijderd of in **Instellingen** hebt verwijderd, wordt niet vanzelf opnieuw aangemaakt. Hij komt terug de volgende keer dat je op **Zoeken** klikt of de computer tot hoofdcomputer maakt, en moet opnieuw worden toegestaan. Met **Zoeken** komen ook de meldingen terug van computers die je had genegeerd.

Als je op een knop klikt en er binnen vijf seconden niets gebeurt, worden de knoppen weer klikbaar, zodat je de keuze kunt herhalen.

## Als er geen computer wordt gevonden

RoamKey toont “Geen andere computers gevonden” met drie dingen om te controleren:

- Controleer of ze op hetzelfde netwerk zitten als deze computer.
- Controleer of RoamKey op die computers is geopend.
- Je kunt er ook een toevoegen via het IP-adres.

![Het venster van de hoofdcomputer als de zoekopdracht geen andere computer heeft gevonden, met dingen om te controleren en een link om er een toe te voegen via het IP-adres](/media/window-not-found.en.webp)

Controleer ook of **mDNS-detectie** op elke computer aan staat in **Instellingen** (Netwerkdetectie) en of niets multicast op het lokale netwerk blokkeert. Ook de firewall van elke computer moet RoamKey doorlaten; zie [Firewall en poorten](/docs/command-line/#firewall-and-ports).

## Een computer toevoegen via het IP-adres

Dit is de terugvaloptie als het zoeken een computer niet kan vinden. Het is de handmatige procedure van eerdere versies.

1. Open op de hoofdcomputer **Instellingen** en klik onder Verbindingen naar andere computers op **Toevoegen**. Voer de hostnaam of het IP-adres van de andere computer in (en de poort en de zijde, waar daarom wordt gevraagd).
2. Open op de andere computer **Instellingen** en klik onder Verbindingen van andere computers op **Autoriseren**. Voer de vingerafdruk van het certificaat van de hoofdcomputer in, die de hoofdcomputer onder Algemeen toont.

Een verbinding die zo is toegevoegd, heeft geen vastgelegde vingerafdruk, dus de hoofdcomputer controleert niet welke computer antwoordt; hij gedraagt zich zoals in eerdere versies. De computer verschijnt in het venster van de hoofdcomputer net als elke andere computer.

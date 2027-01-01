---
title: "Een computer toevoegen: erin slepen, Zoeken of het IP-adres"
description: Hoe je een nieuwe computer op de hoofdcomputer naar de opstelling sleept of weglaat, wanneer je op Zoeken klikt en hoe je een computer via het IP-adres toevoegt als hij niet wordt gevonden.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over het toevoegen van een computer, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.5
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Een nieuwe computer verschijnt op de hoofdcomputer als kaart onder **Computers die wachten om toegevoegd te worden**. Sleep de kaart naar de opstelling om hem te verbinden, of sluit haar (**Niet toevoegen**) om hem weg te laten. Ontbreekt een computer, klik dan op **Zoeken** om opnieuw te zoeken. Kan het zoeken hem niet vinden, voeg hem dan toe via zijn IP-adres in **Instellingen**.

![Klikken op “Instellen als hoofdcomputer” en daarna de kaarten van twee computers naar de opstelling slepen, waar ze verbonden tegels worden](/media/setup.en.webp)

## Een nieuwe computer naar de opstelling slepen

Een computer die op deze hoofdcomputer nog nooit is toegevoegd en aankondigt “ik hoor bij jou”, wordt niet verbonden. Hij wordt als kaart getoond in het gedeelte **Computers die wachten om toegevoegd te worden** van het venster van de hoofdcomputer, onder het canvas. Een kaart ziet eruit als een tegel: ze toont de achtergrond van de computer, wazig totdat de computer is toegevoegd, zijn naam, systeem en adres, en de status “Wacht op toevoeging”. Zolang je nog geen eerste computer hebt gesleept, laat een korte animatie zien hoe het moet.

![Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

Sleep de kaart naar de opstelling en laat los. Een stippellijn laat zien waar de computer terechtkomt; dat kan ook tussen twee computers zijn. Laat je hem los op een computer die er al staat, dan gaat hij naar de dichtstbijzijnde vrije plek en verschuift er verder niets. Laat je los buiten de opstelling of druk je op Esc, dan wordt er niets toegevoegd en blijft de kaart staan.

![Een kaart wordt naar een vrije plek op het canvas gesleept; een stippellijn laat zien waar de computer terechtkomt](/media/window-drag-card.en.webp)

De hoofdcomputer maakt meteen verbinding met de computer, zet hem op de plek waar je losliet en onthoudt hem. Die vermelding is de verbinding zelf in de configuratie van de hoofdcomputer. Als die computer opnieuw opstart of van adres verandert, of als jij geen hoofdcomputer meer bent en het daarna weer wordt, maakt hij zonder te vragen opnieuw verbinding. Klembord en bestanden worden vanaf het moment van verbinden gedeeld volgens de gebruikelijke schakelaars (zie [Standaardinstellingen voor delen](/docs/configuration/#sharing-defaults)); je hoeft de aanwijzer er niet eerst naartoe te bewegen. Wat je kopieerde voordat je hem toevoegde, wordt achteraf niet verstuurd; kopieer het opnieuw.

Een computer toevoegen betekent dat hij je toetsenbord- en muisinvoer ontvangt en het klembord en bestanden met deze computer deelt. Voeg alleen computers toe die je herkent.

## Via het menu toevoegen of weglaten

Het menu van een kaart open je met een rechterklik, of met Enter als de kaart met het toetsenbord is geselecteerd.

- **Toevoegen** doet hetzelfde zonder slepen. De computer gaat naar de automatische plek die is beschreven in [Je computers schikken](/docs/arranging-computers/#where-a-new-computer-lands).
- **Niet toevoegen** maakt geen verbinding en haalt de kaart weg. De sluitknop die in de hoek van de kaart verschijnt zolang de aanwijzer erop staat, doet hetzelfde. Een computer die je hebt afgewezen, blijft stil, ook als hij offline gaat en terugkomt of van adres verandert, totdat je op **Zoeken** klikt of deze computer opnieuw de hoofdcomputer maakt. De keuze wordt in de configuratie bewaard en geldt dus ook na een herstart van RoamKey.

![Het geopende menu van een kaart met de opties “Toevoegen” en “Niet toevoegen”](/media/window-card-menu.en.webp)

Er kunnen meerdere computers tegelijk wachten, en elke computer wordt apart toegevoegd of afgewezen. Voor toevoegen en afwijzen is er geen equivalent op de opdrachtregel.

## Voordat je hem toevoegt

Totdat je hem toevoegt, maakt de hoofdcomputer geen verbinding met die computer en krijgt hij geen plek op het canvas. De hoofdcomputer stuurt hem geen toetsenbord- of muisinvoer, geen klembordtekst en geen meldingen over bestanden, en negeert elke klembordwijziging die die computer probeert door te voeren.

De kaart blijft staan totdat je iets doet; er is geen time-out. Ze verdwijnt als de computer het netwerk verlaat (ongeveer tien seconden nadat zijn aankondigingen ophouden) en komt terug als de computer nog steeds wacht. Een venster van de hoofdcomputer dat niet zichtbaar is, springt niet naar voren en stuurt geen melding; de kaart staat er als je het venster opent. Als je geen hoofdcomputer meer bent, verdwijnen alle kaarten. Computers die je hebt afgewezen, blijven afgewezen tot de volgende keer **Zoeken**.

Op de computer die wacht om toegevoegd te worden en zich al bij deze hoofdcomputer heeft aangemeld, staat in het venster “Wachten tot de hoofdcomputer verbinding maakt”. Eronder staat een regel met de naam van de hoofdcomputer tussen aanhalingstekens: ‘Sleep op “…” deze computer naar de opstelling’. Dezelfde tekst verschijnt ook als de hoofdcomputer nog niet heeft verbonden, dus hij betekent niet altijd dat er een kaart wacht.

![Het venster van een computer die zich bij een hoofdcomputer heeft aangemeld en wacht tot hij daar naar de opstelling wordt gesleept](/media/window-member-waiting.en.webp)

Een computer die nog niet heeft ingestemd met aanmelden bij deze hoofdcomputer, omdat zijn eigen vraag daarover nog openstaat, wordt niet in het venster van de hoofdcomputer getoond. Zijn kaart verschijnt zodra hij instemt.

## Computers waarover niets wordt gevraagd

Computers waarmee deze hoofdcomputer verbond in een versie die bij nieuwe computers nog niets vroeg, en computers die je via het IP-adres hebt toegevoegd, maken verbinding zonder zo’n kaart. Zie [Hoe RoamKey de verbinding versleutelt](/docs/encryption/#known-risks).

Dat je een computer eerst moet toevoegen, beschermt tegen computers die de hoofdcomputer nooit heeft vertrouwd. Het neemt het vertrouwen niet terug dat deze computer eerder heeft gegeven. Een computer waarbij deze computer zich ooit als hoofdcomputer heeft aangemeld, blijft in de lijst met geautoriseerde computers van deze computer staan (**Instellingen**, Verbindingen van andere computers) totdat je de verbinding ermee verbreekt of je bij een andere hoofdcomputer aanmeldt. Als je van deze computer de hoofdcomputer maakt, wordt hij daar niet uit verwijderd, zodat die oudere hoofdcomputer nog kan verbinden zonder opnieuw te worden toegevoegd. Verwijder hem uit die lijst als hij dat niet meer mag.

## Het toevoegen ongedaan maken

Kies **Verwijderen** op de tegel van de computer, of verwijder de computer in **Instellingen** onder Verbindingen naar andere computers. Na de volgende keer **Zoeken**, of de volgende keer dat deze computer de hoofdcomputer wordt, wordt er opnieuw gevraagd.

## Opnieuw zoeken met Zoeken

**Zoeken** zoekt opnieuw en toont “Zoeken naar computers in de buurt…”. Het zoeken stopt na 15 seconden, of eerder als er nieuwe computers zijn gevonden en er 4 seconden niets nieuws is bijgekomen. Daarna meldt het een van deze resultaten:

- “N computers gevonden”, of “Geen nieuwe computers in de buurt”. De tweede melding verschijnt niet zolang er nog computers wachten om toegevoegd te worden, zodat ze nooit naast hun kaarten staat.
- “N nieuwe computers gevonden; sleep ze naar de opstelling om ze toe te voegen” als alle nieuwe computers wachten om toegevoegd te worden, of “N nieuwe computers gevonden, M wachten om toegevoegd te worden” als slechts een deel ervan wacht. Zodra je ze allemaal hebt toegevoegd of afgewezen, verandert de regel in “N computers gevonden”.

Computers die al in het venster staan, houden hun positie en verbinding. Een computer die je van het canvas hebt verwijderd of in **Instellingen** hebt verwijderd, wordt niet vanzelf opnieuw aangemaakt. Hij komt terug de volgende keer dat je op **Zoeken** klikt of de computer tot hoofdcomputer maakt, en moet opnieuw worden toegevoegd. Met **Zoeken** komen ook de kaarten terug van computers die je had afgewezen.

Een kaart wordt grijs zodra je haar hebt losgelaten. Is de computer niet toegevoegd, dan kun je de kaart na vijf seconden weer gebruiken.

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

---
title: Hoe RoamKey de verbinding versleutelt
description: Wat RoamKey versleutelt, wat de hoofdcomputer controleert voordat hij verbindt, waarom je elke nieuwe computer zelf toevoegt en welke risico’s overblijven op een onbetrouwbaar netwerk.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over versleuteling, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey versleutelt toetsenbord- en muisinvoer met DTLS en bestanden met TLS, en elke computer heeft een eigen certificaat. Elke verbinding is versleuteld. Een nieuw gevonden computer ontvangt niets totdat je hem op de hoofdcomputer toevoegt. Aankondigingen op het lokale netwerk worden niet geauthenticeerd, dus gebruik RoamKey alleen op een netwerk dat je vertrouwt.

## Wat is versleuteld

RoamKey gebruikt de DTLS-implementatie van [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Er zijn momenteel geen maatregelen tegen timing-zijkanaalaanvallen.

Een computer die zich automatisch bij een hoofdcomputer heeft aangemeld, is precies zo beschermd als een computer die je handmatig hebt geautoriseerd: dezelfde DTLS-versleuteling voor toetsenbord, muis en korte klembordtekst en dezelfde TLS voor bestanden en langere tekst. Het aanmelden bepaalt alleen welke vingerafdruk in de lijst met geautoriseerde computers wordt geschreven. De versleutelingsinstellingen zijn hetzelfde.

![Toetsaanslagen en klembordinhoud gaan tussen de hoofdcomputer en de andere computers over versleutelde verbindingen binnen het lokale netwerk; geen enkele lijn leidt naar de cloud daarbuiten](/media/local-only.webp)

Als de hoofdcomputer verbinding maakt met een computer die zich bij hem heeft aangemeld, controleert hij of de vingerafdruk van het certificaat van die computer die is die de computer heeft aangekondigd. Bij een verschil wordt de verbinding verbroken, toont de tegel Offline en wordt een waarschuwing vastgelegd in het logboek. Verbindingen zonder vastgelegde vingerafdruk, dat zijn de verbindingen die via het IP-adres zijn toegevoegd, worden niet gecontroleerd.

## Waarom je elke nieuwe computer zelf toevoegt

De hoofdcomputer maakt niet uit zichzelf verbinding met een nieuwe computer. Een computer die aankondigt “ik hoor bij jou”, wordt alleen als kaart getoond onder **Computers die wachten om toegevoegd te worden** totdat je hem naar de opstelling sleept of in het menu van de kaart **Toevoegen** kiest. Daarvoor maakt de hoofdcomputer er geen verbinding mee, geeft hij hem geen zijde, stuurt hij hem geen toetsenbord- of muisinvoer, klembordtekst of meldingen over bestanden en laat hij hem het klembord van de hoofdcomputer niet wijzigen. Dit is de belangrijkste bescherming tegen een apparaat dat alleen beweert bij de hoofdcomputer te horen.

Een computer toevoegen betekent toestemming om te delen. Een computer die je toevoegt, wordt meteen verbonden en deelt vanaf het eerste moment klembordtekst en bestanden volgens de gebruikelijke schakelaars; de hoofdcomputer wacht er niet op dat de aanwijzer erheen gaat. Dit wordt onthouden in de configuratie van de hoofdcomputer (`entered = true`). Het doorsturen van toetsenbord en muis, en het slepen van bestanden tussen Macs, worden hierdoor niet beïnvloed.

**Niet toevoegen** wordt, net als **Verwijderen**, in de configuratie bewaard, dus de kaart blijft ook na een herstart weg. **Zoeken** of opnieuw hoofdcomputer worden brengt haar terug. Het venster van de hoofdcomputer geeft geen melding als het niet zichtbaar is, dus een wachtende kaart kan onopgemerkt blijven. De stappen staan in [Een computer toevoegen](/docs/adding-a-computer/).

![Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

## Hoe een computer besluit zich aan te melden

- Een computer die al bij een hoofdcomputer hoort, laat nooit een andere hoofdcomputer hem besturen zonder dat je op die computer antwoord hebt gegeven.
- Een computer die bij geen enkele hoofdcomputer hoort, meldt zich alleen uit zichzelf aan als hij sinds het starten van RoamKey precies één hoofdcomputer heeft gezien. Hij onthoudt elke hoofdcomputer die hij tijdens een sessie ziet (tot 32; daarboven telt hij als meerdere gezien). Zodra hij er twee of meer heeft gezien, vraagt hij het in plaats daarvan, ook als er nog maar één over is: een vraag met **Verbinden** en **Niet verbinden** als er één hoofdcomputer op het netwerk is, een lijst om uit te kiezen als er meerdere zijn.
- Dit geheugen wordt gewist als RoamKey opnieuw start. Als je zelf op **Verbinden** of **Opnieuw verbinden** klikt, wordt dat er nooit door geblokkeerd.

Alle situaties staan in [Wie een computer mag besturen](/docs/who-may-control/).

## Aankondigingen worden niet geauthenticeerd

Aankondigingen op het lokale netwerk worden niet geauthenticeerd, dus RoamKey vertrouwt ze niet blindelings. Als meerdere aankondigingen dezelfde vingerafdruk van een certificaat claimen en elkaar tegenspreken, behandelt de hoofdcomputer die computer als betwist. Totdat ze weer overeenkomen, maakt hij op grond van die aankondigingen geen verbinding voor die computer, schakelt hij hem niet uit, wijzigt hij zijn adres niet en neemt hij geen oudere verbinding over. Een computer wordt pas als offline getoond als elke aankondiging die zijn vingerafdruk claimt, is verdwenen.

Dit beschermt alleen tegen onhandige storing. Een apparaat dat de aankondiging van een andere computer exact kopieert, of die in naam van die computer intrekt, kan hem op de hoofdcomputer nog steeds als offline, uitgeschakeld of onbereikbaar laten verschijnen. Het kan op die manier geen controle over iets overnemen, omdat de hoofdcomputer bij het verbinden nog steeds de vingerafdruk van het certificaat controleert.

## Verbindingen uit eerdere versies

Verbindingen die de hoofdcomputer automatisch maakte in een versie die bij nieuwe computers nog niets vroeg, worden behandeld als al toegestaan en vragen niets. Ze houden de oudere regel: zo’n computer krijgt geen klembordtekst of bestanden totdat je de aanwijzer één keer naar die computer hebt bewogen, met de verbinding actief en de versie-uitwisseling gedaan. De eerste beweging ernaartoe opent beide richtingen, en de hoofdcomputer stuurt hem eenmalig de klembordtekst die hij het laatst heeft vastgelegd.

Computers die je via het IP-adres hebt toegevoegd, en oudere verbindingen die de hoofdcomputer overnam toen de computer zich aankondigde, worden niet tegengehouden. De hoofdcomputer dwingt deze regel af; de bestuurde computer controleert haar niet.

## De hoofdcomputer wisselen

Het overdragen van de rol van hoofdcomputer wordt door de oude hoofdcomputer aangekondigd via zijn versleutelde verbinding, en alleen aan computers die bij hem horen. Een bestuurde computer volgt alleen een nieuwe hoofdcomputer die in de door hem bewaarde opstelling staat, en niet nadat je op **Verbreken** hebt geklikt. Computers die in de opstelling stonden die wordt overgedragen, gelden als toegestaan op de nieuwe hoofdcomputer. Computers die later verschijnen, moeten nog steeds worden toegevoegd, en elke computer na een **Verbreken** gevolgd door **Instellen als hoofdcomputer** ook. Zie [Een andere computer de hoofdcomputer maken](/docs/changing-the-host/).

## Achtergrond en de lijst met geautoriseerde computers

De achtergrond van een computer verlaat hem in twee vormen. De 40 gemiddelde kleuren in zijn netwerkaankondiging kan elk apparaat op het lokale netwerk lezen. De scherpe verkleinde versie (langste zijde 640 pixels) gaat alleen via de versleutelde verbinding naar de hoofdcomputer waarmee deze computer verbonden is, en blijft in het geheugen. Details staan in [Schik je computers](/docs/arranging-computers/#wallpaper-on-the-tiles).

Een computer verwijderen uit de lijst met geautoriseerde computers, in **Instellingen** (Verbindingen van andere computers) of door het configuratiebestand te bewerken, sluit meteen de openstaande verbinding van die computer met deze computer en stopt zijn lopende bestandsoverdrachten.

## Bekende risico’s

Aanmelden gebeurt automatisch aan de bestuurde kant, en het zoeken berust op aankondigingen die elk apparaat op het lokale netwerk kan sturen. RoamKey beperkt wat zo’n apparaat kan doen, maar neemt het risico niet weg.

- **Op een hoofdcomputer.** Een hoofdcomputer gelooft nog steeds een aankondiging die zegt “ik hoor bij jou”, dus een onbetrouwbaar apparaat kan in het gedeelte **Computers die wachten om toegevoegd te worden** verschijnen. Totdat je het toevoegt, krijgt het niets. Het resterende risico is dat je een bedrieger toevoegt. De naam en het adres op de kaart kunnen vervalst zijn: een bedrieger kan dezelfde naam gebruiken als een van je computers. De vingerafdruk van het certificaat kan niet worden vervalst, maar de kaart toont haar niet. Eenmaal toegevoegd wordt het apparaat behandeld als elke bestuurde computer: het ontvangt je toetsenbord- en muisinvoer en deelt meteen klembord en bestanden, en het kan je aanwijzer erop laten vastzitten totdat je de toetscombinatie voor vrijgeven indrukt of terugduwt. Voeg alleen computers toe die je herkent.
- **Verbindingen die deze stap overslaan.** Verbindingen die in een eerdere versie via het IP-adres zijn toegevoegd, wachten niet om toegevoegd te worden. Een eerdere handmatige verbinding die het zoeken de eerste keer overneemt als de computer zich aankondigt, ook niet, en een verbinding die de hoofdcomputer maakte in een versie die bij nieuwe computers nog niets vroeg evenmin. Een computer waarbij deze computer zich eerder als hoofdcomputer heeft aangemeld, is een apart geval; zie [Computers waarover niets wordt gevraagd](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Op een computer die bij geen enkele hoofdcomputer hoort.** Een computer die zich nog nooit bij een hoofdcomputer heeft aangemeld, sluit zich na het starten aan bij de enige hoofdcomputer die hij ziet. Als de hoofdcomputer van een aanvaller eerst verschijnt, of als wordt voorkomen dat de echte hoofdcomputer verschijnt, sluit die computer zich aan bij de hoofdcomputer van de aanvaller. Als hij twee of meer hoofdcomputers ziet, vraagt hij het in plaats daarvan, maar dat beschermt alleen als je de vraag opmerkt. Zet op die computer **Vragen voordat je verbindt** aan (**Instellingen**, Verbindingen van andere computers) om dit gat te dichten.
- **Op een netwerk dat je niet vertrouwt**, zoals gastenwifi of een openbaar netwerk. De bovenstaande controles beperken de schade; ze maken deze netwerken niet veilig. Een apparaat kan het zoeken nog steeds verstoren, bijvoorbeeld door een computer er offline te laten uitzien of door het gedeelte **Computers die wachten om toegevoegd te worden** vol te zetten met kaarten. Dat is denial of service, geen overname van controle. Gebruik RoamKey alleen op een netwerk dat je vertrouwt. Waar dat niet kan, zet je **Vragen voordat je verbindt** aan, sluit je de kaarten van computers die je niet herkent (**Niet toevoegen**) en verwijder je een computer in **Instellingen** (Verbindingen naar andere computers) als hij per ongeluk is toegevoegd.

Verwijderen is niet blijvend. Het betekent dat de computer niet langer is toegevoegd. De hoofdcomputer vergeet dat je een computer hebt verwijderd als je op **Zoeken** klikt of deze computer opnieuw de hoofdcomputer maakt; een herstart brengt hem niet terug. Als dat apparaat dan nog steeds aankondigt dat het bij jou hoort, verschijnt het opnieuw onder **Computers die wachten om toegevoegd te worden** en moet het opnieuw worden toegevoegd.

---
title: "Computers vinden elkaar niet of maken geen verbinding: wat je controleert"
description: "Wat je in welke volgorde controleert als RoamKey een computer niet vindt of er geen verbinding mee maakt: de kaart op de hoofdcomputer, het netwerk, de firewall en het IP-adres."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t002
product: 0.19.2
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Controleer deze dingen in volgorde: RoamKey is op elke computer geopend en precies één ervan is de hoofdcomputer; je hebt de nieuwe computer naar de opstelling gesleept; alle computers zitten op hetzelfde lokale netwerk; de firewall laat RoamKey door op poort 4252. Schermt het netwerk apparaten van elkaar af, voeg de computer dan toe via zijn IP-adres.

![Vier dingen om na elkaar te controleren: RoamKey is geopend, de computer is toegevoegd, beide staan op hetzelfde netwerk en de firewall laat RoamKey door](/media/check-connection.webp)

## Lees wat het venster zegt

De tekst in het RoamKey-venster vertelt meestal welke stap ontbreekt.

| Wat je ziet | Wat het betekent |
| --- | --- |
| “Wachten op een hoofdcomputer…” | Er heeft nog geen hoofdcomputer verbinding gemaakt met deze computer. Vaak is geen enkele computer de hoofdcomputer, of kan deze computer hem niet zien. Stap 1 en 3. |
| “Geen andere computers gevonden”, op de hoofdcomputer | Het zoeken vond niets. Stap 1 en 3. |
| “Wacht op toevoeging”, op de hoofdcomputer | De computer is gevonden. Stap 2. |
| “Wachten tot de hoofdcomputer verbinding maakt” | Vaak wacht er een kaart op de hoofdcomputer. Stap 2. |
| Een grijze tegel met “Offline” | De computer is bekend maar nu niet bereikbaar. Stap 3 en 4. |
| “De hoofdcomputer is offline” | De hoofdcomputer is gestopt, in de slaapstand gegaan of van het netwerk verdwenen. Zie het laatste gedeelte. |

## Stap 1: RoamKey is geopend en één computer is de hoofdcomputer

1. Open RoamKey op elke computer. Het venster sluiten stopt het niet: op macOS blijft het in de menubalk en op Windows in het systeemvak.
2. Klik op de computer waarop het toetsenbord en de muis zijn aangesloten op **Instellen als hoofdcomputer**.
3. Zorg ervoor dat geen enkele andere computer een hoofdcomputer is, want een hoofdcomputer meldt zich nooit bij een andere hoofdcomputer aan. Klik op een computer die per ongeluk hoofdcomputer is geworden op **Niet langer hoofdcomputer zijn**.
4. Klik op de hoofdcomputer op **Zoeken**. Het zoeken eindigt uiterlijk na 15 seconden en meldt dan wat het heeft gevonden.
5. Gebruik op alle computers dezelfde versie van RoamKey.

![Het RoamKey-venster voordat er iets is verbonden: de naam en het adres van de computer en de knop “Instellen als hoofdcomputer”](/media/window-home.en.webp)

## Stap 2: Voeg de computer toe op de hoofdcomputer

De hoofdcomputer maakt niet uit zichzelf verbinding met een nieuwe computer. De computer wacht als kaart onder **Computers die wachten om toegevoegd te worden**. Sleep de kaart naar de opstelling erboven. Totdat je dat doet, is de computer niet verbonden.

![Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

- De kaart geeft geen melding. Is het venster van de hoofdcomputer gesloten, open het dan en kijk.
- Als je de kaart hebt gesloten (**Niet toevoegen**), of op een tegel **Verwijderen** hebt gekozen, komt de computer niet vanzelf terug. Klik op **Zoeken**; de kaart komt terug en je kunt haar erin slepen.

De andere kant kan ook vragen. Een computer die al bij een andere hoofdcomputer hoort, of waarop **Vragen voordat je verbindt** aan staat, toont een vraag met **Verbinden** en **Niet verbinden**. Beantwoord die op die computer; tot die tijd heeft hij geen kaart op de hoofdcomputer. Een computer waarop je op **Verbreken** hebt geklikt, wacht totdat je op zijn beginscherm klikt op “Opnieuw verbinden met” en de naam van de hoofdcomputer. De regels staan in [Wie een computer mag besturen](/docs/who-may-control/).

## Stap 3: Alle computers zitten op hetzelfde netwerk

Automatisch zoeken werkt binnen één lokaal netwerk.

- Zorg ervoor dat alle computers op hetzelfde netwerk zitten.
- Sommige netwerken schermen apparaten van elkaar af, bijvoorbeeld sommige gastenwifi. Zoeken kan daar niet werken. Ga naar stap 5.
- Zoeken gebruikt mDNS, een vorm van multicast. In **Instellingen** moet onder Netwerkdetectie **mDNS-detectie** aan staan, op elke computer. Blokkeert iets op het netwerk multicast, ga dan naar stap 5.

![Het venster van de hoofdcomputer als de zoekopdracht geen andere computer heeft gevonden, met dingen om te controleren en een link om er een toe te voegen via het IP-adres](/media/window-not-found.en.webp)

## Stap 4: De firewall laat RoamKey door

RoamKey gebruikt UDP-poort 4252 voor toetsenbord en muis, tenzij je in Instellingen een andere poort hebt gekozen. Het kopiëren van bestanden en lange tekst gebruikt hetzelfde poortnummer via TCP.

- **Windows.** Als RoamKey start en Windows Firewall nog geen regel ervoor heeft, vraagt RoamKey één keer om bevestiging als beheerder en voegt het de regel toe. Als je hebt geweigerd, vraagt het niet opnieuw. Open een opdrachtprompt als beheerder en voer `roamkey firewall` uit.
- **Linux.** Voer `sudo roamkey firewall` uit. Bij ufw of firewalld voegt het de regel zelf toe; bij nftables of iptables toont het alleen de opdracht en voer je die zelf uit. Het opent alleen UDP. Sta voor lange tekst ook zelf hetzelfde poortnummer via TCP toe.
- **Elke andere firewall.** Zorg ervoor dat UDP-poort 4252, of de poort die je hebt gekozen, erin openstaat, en hetzelfde poortnummer via TCP om bestanden en lange tekst te kopiëren.

## Stap 5: Voeg de computer toe via het IP-adres

Als het zoeken een computer niet kan vinden, kun je hem zelf aanwijzen. Elke computer toont zijn naam en zijn adres op het lokale netwerk in het eerste RoamKey-venster.

1. Open op de hoofdcomputer **Instellingen**. Klik onder Verbindingen naar andere computers op **Toevoegen**. Voer de hostnaam of het IP-adres van de andere computer in, bijvoorbeeld `192.168.1.20` of `office-pc.local`, en de poort en de zijde, waar daarom wordt gevraagd.
2. Open op de andere computer **Instellingen**. Klik onder Verbindingen van andere computers op **Autoriseren**. Voer de vingerafdruk van het certificaat van de hoofdcomputer in, die de hoofdcomputer in Instellingen onder Algemeen toont.

Een computer die zo is toegevoegd, verschijnt in het venster van de hoofdcomputer net als de andere. Twee dingen zijn anders: hij maakt verbinding zonder als kaart te wachten, en de hoofdcomputer controleert niet welke computer op dat adres antwoordt. Gebruik dit alleen op een netwerk dat je vertrouwt. Meer details staan in [Een computer toevoegen](/docs/adding-a-computer/).

## Na de slaapstand, een herstart of een netwerkwissel

- Een computer die je hebt toegevoegd, maakt na een herstart of het ontwaken vanzelf weer verbinding. RoamKey start op de achtergrond als je inlogt, tenzij je **Openen bij inloggen** hebt uitgezet.
- Als de hoofdcomputer in de slaapstand gaat of stopt, tonen de andere computers “De hoofdcomputer is offline” en herstellen ze zichzelf zodra hij terugkomt.
- Een computer die naar een ander netwerk is overgestapt, maakt vanzelf weer verbinding zodra hij terug is op hetzelfde lokale netwerk als de hoofdcomputer. In versie 0.19.0 moest RoamKey hiervoor soms opnieuw worden gestart; dat is sindsdien opgelost. Gebeurt het toch nog, stop RoamKey dan op die computer en open het opnieuw.

## Als de verbinding wegvalt terwijl je typt

Een korte onderbreking laat geen toets verloren gaan en verdubbelt er geen: RoamKey herhaalt elke toetsaanslag en elke klik totdat de andere computer hem bevestigt. Blijft de verbinding langer dan 5 seconden weg, dan komen het toetsenbord en de muis terug naar de hoofdcomputer, en een melding zegt hoeveel toetsaanslagen niet zijn aangekomen. Kijk wat er op de andere computer staat en typ opnieuw wat ontbreekt. Beide computers hebben een versie met deze functie nodig; zie [Typen over een slechte verbinding](/docs/arranging-computers/#typing-over-a-poor-connection).

## Als het nog steeds niet werkt

RoamKey schrijft op elke computer een logboek; [Opdrachtregel](/docs/command-line/) zegt waar. [Open een issue op GitHub](https://github.com/xanto-ai/roamkey/issues) en vermeld welke systemen je gebruikt en wat elk venster toont.

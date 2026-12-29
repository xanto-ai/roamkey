---
title: Waarom komt gekopieerde tekst niet aan op de andere computer?
description: "Als gekopieerde tekst de andere computer niet bereikt: een korte test en daarna de oorzaken een voor een, van schakelaars en uitgesloten apps tot lange tekst en de TCP-poort."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: De titel van deze tutorial naast het RoamKey-logo
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Meestal komt het door een van deze dingen: de computers waren niet verbonden toen je kopieerde, op een ervan staat een klembordschakelaar uit, de app staat op de uitsluitingslijst, of de tekst is lang en vraagt iets meer. Kopieer eerst nog eens één korte regel. Of die aankomt, vertelt je waar je moet zoeken.

## Begin met één korte regel

Open een eenvoudige teksteditor, kopieer een paar woorden, beweeg de aanwijzer naar de andere computer en plak daar.

![Een op een Mac gekopieerde regel tekst wordt geplakt in een bericht op een Windows-computer](/media/clipboard.en.webp)

| Wat er gebeurt | Waar je moet kijken |
| --- | --- |
| De korte regel komt aan, en je tekst ook als je hem opnieuw kopieert | De eerste keer is er te vroeg gekopieerd. Zie “Er is te vroeg gekopieerd” |
| De korte regel komt aan, een lange tekst niet | Zie “De tekst is lang” |
| De korte regel komt aan, een kopie uit één bepaalde app niet | Zie “De app is uitgesloten” en “Het was geen platte tekst” |
| Tekst komt maar in één richting aan | Zie “Een schakelaar staat uit” |
| Er komt in geen van beide richtingen iets aan | Zie “De computers zijn niet verbonden” en daarna “Een schakelaar staat uit” |

## De computers zijn niet verbonden

Tekst gaat alleen tussen verbonden computers heen en weer. Kijk in het venster van de hoofdcomputer: op de tegel van de andere computer moet “Verbonden” staan. Staat er “Verbinden…”, “Verbinding verbroken” of “Offline”, los dat dan eerst op; [Computers vinden elkaar niet of maken geen verbinding](/guides/computers-cannot-connect/) doorloopt de stappen.

![Het venster van de hoofdcomputer met vier computers rond de hoofdcomputer: één is verbonden, één maakt verbinding, van één is de verbinding verbroken en één is offline](/media/window-offline.en.webp)

Een computer die nog als kaart wacht onder **Computers die wachten om toegevoegd te worden**, krijgt ook geen tekst, en de hoofdcomputer negeert wat daar wordt gekopieerd. Sleep de kaart naar de opstelling.

Als je tussen twee bestuurde computers kopieert, loopt de tekst via de hoofdcomputer. Ze moeten er allebei mee verbonden zijn.

## Er is te vroeg gekopieerd

RoamKey verstuurt achteraf niet wat het heeft gemist. In deze gevallen moet je de tekst opnieuw kopiëren:

- Je hebt hem gekopieerd voordat je de andere computer toevoegde.
- Je hebt hem gekopieerd terwijl de andere computer in de slaapstand stond, offline was of geen verbinding had. Zo’n kopie wordt niet bewaard voor later, in geen van beide richtingen.
- Je hebt twee dingen vrijwel op hetzelfde moment gekopieerd. RoamKey kijkt met tussenpozen naar het klembord, en twee zeer snelle kopieën kunnen als één tellen.

**Kopieer er iets anders tussendoor.** RoamKey verstuurt dezelfde korte tekst niet twee keer achter elkaar, ook niet als de eerste kopie nooit is aangekomen. Kopieer eerst een willekeurig ander woord, wacht een seconde en kopieer dan je tekst opnieuw. Dit geldt voor elk “opnieuw kopiëren” op deze pagina.

Er is één bijzonder geval. Als de hoofdcomputer uit zichzelf verbinding met een computer heeft gemaakt in een oude versie, die bij nieuwe computers nog niets vroeg, krijgt die computer geen tekst totdat je de aanwijzer er één keer naartoe hebt bewogen.

## Een schakelaar staat uit

Elke richting heeft een eigen schakelaar, en beide computers moeten haar toestaan. Eén schakelaar die uit staat, aan welke kant ook, houdt die richting tegen; de andere blijft werken.

![Twee computers met een schakelaar voor elke richting van het klembord: als er een wordt uitgezet, stopt de kopie bij een slagboom en blijft de andere richting open](/media/clipboard-direction.webp)

Dit zijn de schakelaars als de ene computer de hoofdcomputer is en de andere bestuurt:

| Richting | Op de hoofdcomputer | Op de bestuurde computer |
| --- | --- | --- |
| Van de hoofdcomputer naar de bestuurde computer | **Klembord delen met de andere computer** | **Klembord van de andere computer accepteren** |
| Van de bestuurde computer naar de hoofdcomputer | **Klembord van de andere computer accepteren** | **Klembord terugsturen naar de andere computer** |

1. Open op de hoofdcomputer het menu op de tegel van de computer en kies **Details…**. Instellingen opent met de rij van die computer uitgeklapt.
2. Open op de bestuurde computer **Instellingen** en klap onder Verbindingen van andere computers de rij van de hoofdcomputer uit.
3. Zet aan wat ontbreekt. Het werkt meteen. Kopieer daarna een ander woord en vervolgens je tekst opnieuw.

Bij nieuwe verbindingen staan ze allemaal aan. Drie dingen kunnen er toch voor zorgen dat ze uit staan: iemand heeft ze uitgezet, de verbinding komt uit een versie van vóór 0.18.0, of de vermelding in `config.toml` is met de hand geschreven. In zo’n vermelding telt een ontbrekende klembordsleutel als uit. De sleutels staan in [Standaardinstellingen voor delen](/docs/configuration/#sharing-defaults).

De schakelaars **Bestanden verzenden** en **Bestanden ontvangen** hebben geen invloed op tekst.

## De app is uitgesloten

RoamKey kan wat je in bepaalde apps kopieert, op de computer houden waarop je het kopieert. Het kijkt welke app op het moment van kopiëren vooraan staat.

1. Open **Instellingen** op de computer waarop je hebt gekopieerd.
2. Kies onder Privacy van het klembord **Beheren**.
3. Staat de app in de lijst en hoort hij daar niet, verwijder hem dan. Kopieer daarna een ander woord en vervolgens je tekst opnieuw. De lijst geldt alleen voor deze computer; de andere heeft zijn eigen lijst.

Op een Mac is er een tweede reden. Veel wachtwoordbeheerders markeren hun kopieën als verborgen, en die verstuurt RoamKey nooit, ook niet als de app niet in de lijst staat. Dat is de bedoeling, en er valt niets te repareren. De markering is een [afspraak tussen Mac-apps](https://nspasteboard.org/).

## De tekst is lang

Tekst die langer is dan een paar kilobyte, volgt een andere weg: de andere computer haalt hem op via de versleutelde TCP-verbinding die ook bestanden gebruiken. Korte tekst heeft dat allemaal niet nodig, en daarom kan een korte regel aankomen terwijl een lang document dat niet doet. Controleer drie dingen.

- **De versie.** Beide computers hebben RoamKey 0.19.2 of nieuwer nodig. Daarvoor ging lange tekst zonder melding verloren.
- **De TCP-poort.** TCP gebruikt hetzelfde nummer als de UDP-poort voor toetsenbord en muis: 4252, tenzij je het hebt gewijzigd. Staat in een firewall alleen UDP open, dan werken de aanwijzer en korte tekst wel en lange tekst niet. De poort moet openstaan op de bestuurde computer, voor beide richtingen. Op Windows geldt de regel die RoamKey toevoegt ook voor TCP. Op Linux opent `sudo roamkey firewall` alleen UDP, dus sta de TCP-poort zelf toe. Zie [Firewall en poorten](/docs/command-line/#firewall-and-ports).
- **De grootte.** Eén kopie kan tot 100 MiB tekst bevatten. Alles wat langer is, wordt niet verstuurd. Sla het op als bestand; tussen Macs en Windows-computers kun je in plaats daarvan [het bestand kopiëren](/docs/copying-files/).

Meldingen helpen om deze gevallen uit elkaar te houden. Geen ervan noemt de TCP-poort, en als de computer waarop je hebt gekopieerd de oude versie heeft, verschijnt er niets.

| Melding | Waar ze verschijnt | Wat je doet |
| --- | --- | --- |
| “Deze tekst is te lang om naar je andere computers te kopiëren” | Waar je hebt gekopieerd | Sla de tekst op als bestand |
| “heeft een nieuwere versie van RoamKey nodig om lange tekst te ontvangen” | Waar je hebt gekopieerd | Werk RoamKey bij op de computer die wordt genoemd |
| “is niet aangekomen. Kopieer hem opnieuw.” | Waar je wilt plakken | Kopieer opnieuw; komt de melding terug, controleer dan de TCP-poort |
| “Lange tekst van” | Waar je wilt plakken | Wacht. Daarna volgt “De lange tekst is aangekomen. Je kunt hem nu plakken.” of de melding dat hij niet is aangekomen |

Tussen twee bestuurde computers kunnen alle meldingen behalve de eerste in plaats daarvan op de hoofdcomputer verschijnen. Op Windows en Linux verschijnen deze meldingen alleen zolang het vensterproces van RoamKey draait, niet als alleen de achtergrondservice draait.

Lange tekst is nieuw en tot nu toe alleen op macOS getest, nog niet op een echte Windows- of Linux-computer. Linux heeft enkele eigen beperkingen: daar wordt ook dezelfde lange tekst niet twee keer achter elkaar verstuurd, en onder X11 kunnen sommige programma’s een heel lange tekst mogelijk niet plakken. Zie [Lange tekst](/docs/clipboard-sync/#long-text).

## Het was geen platte tekst

RoamKey synchroniseert platte tekst, en bestanden tussen Macs en Windows-computers. Afbeeldingen, schermafbeeldingen en opmaak worden niet gesynchroniseerd. Wil je een afbeelding tussen Macs en Windows-computers versturen, sla haar dan eerst op en kopieer het opgeslagen bestand in Finder of Verkenner.

## Als de tekst nog steeds niet aankomt

Noteer welke systemen je gebruikt, de versie op elk ervan, de richting die niet werkt en of een korte regel wel doorkomt. RoamKey houdt op elke computer een logboek bij; [Opdrachtregel](/docs/command-line/) zegt waar. [Open met deze gegevens een issue op GitHub](https://github.com/xanto-ai/roamkey/issues). Voeg de gekopieerde tekst niet toe als die privé is.

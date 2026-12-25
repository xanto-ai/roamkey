---
title: "Standaard versleuteld: wat RoamKey beschermt en wat niet"
description: RoamKey versleutelt elke verbinding tussen je computers. Wat dat omvat, wat automatisch aanmelden wel en niet toestaat en welke risico’s overblijven.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van dit bericht naast het RoamKey-logo
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Een programma dat een toetsenbord deelt, voert alles wat je typt van de ene computer naar de andere, ook wachtwoorden. RoamKey versleutelt al dit verkeer. Versleuteling is onderdeel van de ene gratis uitgave; het is geen extra en het kost niets. Dit bericht beschrijft wat er is beschermd, hoe computers zich bij elkaar aanmelden en welke risico’s overblijven.

## Wat is versleuteld

- **Toetsenbord- en muisinvoer** gaat via DTLS. RoamKey gebruikt de DTLS-implementatie van [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Bestanden** gaan via TLS. Klembordtekst gebruikt dezelfde verbinding als het toetsenbord en de muis of, als hij lang is, dezelfde als bestanden.
- **De achtergrond op een tegel.** De hoofdcomputer haalt een verkleinde kopie van de achtergrond van elke computer op via de versleutelde verbinding, en alleen van een computer waarmee hij verbonden is.

Elke computer heeft een eigen certificaat, en de vingerafdruk van het certificaat is hoe computers elkaar herkennen.

Een computer die zich automatisch bij een hoofdcomputer heeft aangemeld, is precies zo beschermd als een computer die je met de hand hebt ingesteld. Het aanmelden bepaalt alleen welke vingerafdruk in de lijst met geautoriseerde computers wordt geschreven. De versleuteling is hetzelfde.

![Toetsaanslagen en klembordinhoud gaan tussen de hoofdcomputer en de andere computers over versleutelde verbindingen binnen het lokale netwerk; geen enkele lijn leidt naar de cloud daarbuiten](/media/local-only.webp)

## Wat openbaar is op je netwerk

Voordat twee computers verbinden, moeten ze elkaar vinden. Elke computer kondigt zich aan op het lokale netwerk, en deze aankondigingen zijn openbaar en niet geauthenticeerd. Elk apparaat op hetzelfde netwerk kan ze zien, en elk apparaat kan er een sturen.

Een aankondiging bevat de naam en adressen van de computer, zijn systeem en rol, de vingerafdruk van zijn certificaat en 40 gemiddelde kleuren van zijn achtergrond, die de hoofdcomputer gebruikt voor een vervaagde tegel. In 40 kleurblokken is geen tekst of gezicht te herkennen, maar andere apparaten op het netwerk kunnen ze zien.

## Wat automatisch aanmelden toestaat

RoamKey stelt zichzelf in zonder ingetypte adressen. Twee regels beperken wat dit toestaat.

**De hoofdcomputer maakt niet uit zichzelf verbinding met een nieuwe computer.** Een computer die aankondigt dat hij bij je hoofdcomputer hoort, wordt alleen als kaart getoond onder **Computers die wachten om toegevoegd te worden**. Totdat je hem naar de opstelling sleept, maakt de hoofdcomputer er geen verbinding mee, stuurt hij hem geen toetsenbord- of muisinvoer, geen klembordtekst en geen meldingen over bestanden, en laat hij hem het klembord van de hoofdcomputer niet wijzigen.

![Het venster van de hoofdcomputer met één verbonden computer op het canvas en daaronder de kaarten van twee nieuwe, die wachten om toegevoegd te worden](/media/window-allow.en.webp)

**Een bestuurde computer meldt zich in één geval uit zichzelf aan.** Hij heeft zich nog nooit bij een hoofdcomputer aangemeld en heeft sinds het starten van RoamKey precies één hoofdcomputer gezien. In elk ander geval vraagt hij het je, of doet hij niets. Een computer die al bij een hoofdcomputer hoort, laat nooit een andere hoofdcomputer hem besturen zonder dat je op die computer antwoord hebt gegeven. Een wissel van hoofdcomputer wordt apart behandeld: de oude hoofdcomputer kondigt hem aan via zijn versleutelde verbinding, alleen aan computers die bij hem horen, en een bestuurde computer volgt alleen een nieuwe hoofdcomputer die in de door hem bewaarde opstelling staat.

Als de hoofdcomputer verbinding maakt met een computer die zich bij hem heeft aangemeld, controleert hij of de vingerafdruk van het certificaat die is die de computer heeft aangekondigd. Zo niet, dan sluit de hoofdcomputer de verbinding, toont de tegel Offline en wordt een waarschuwing in het logboek geschreven.

## Waartegen het niet beschermt

- **De verkeerde computer toevoegen.** De naam en het adres op de kaart kunnen vervalst zijn. De vingerafdruk kan niet worden vervalst, maar de kaart toont haar niet. Zodra je hem hebt toegevoegd, ontvangt die computer je toetsenbord- en muisinvoer en deelt hij meteen klembord en bestanden, en hij kan je aanwijzer erop laten vastzitten totdat je de toetscombinatie voor vrijgeven indrukt of terugduwt.
- **Een valse hoofdcomputer die eerst verschijnt.** Een computer die zich nog nooit bij een hoofdcomputer heeft aangemeld, sluit zich aan bij de enige hoofdcomputer die hij ziet. Als de hoofdcomputer van een aanvaller eerder verschijnt dan de jouwe, of de jouwe wordt verhinderd te verschijnen, sluit de computer zich aan bij die van de aanvaller. Als hij twee of meer hoofdcomputers ziet, vraagt hij het in plaats daarvan, maar dat beschermt alleen als je de vraag opmerkt.
- **Storing op een netwerk dat je niet vertrouwt.** Een apparaat kan een computer er offline uit laten zien, of het gedeelte **Computers die wachten om toegevoegd te worden** vullen met kaarten. Dat is denial of service, geen overname van controle. De controles in RoamKey beperken de schade; ze maken zo’n netwerk niet veilig.
- **Computers die via het IP-adres zijn toegevoegd.** Zo’n verbinding heeft geen vastgelegde vingerafdruk, dus de hoofdcomputer controleert niet welke computer antwoordt en maakt hij verbinding zonder te wachten tot jij de computer toevoegt.
- **Timingaanvallen.** Er zijn momenteel geen maatregelen tegen timing-zijkanaalaanvallen.

## Wat je kunt doen

- Gebruik RoamKey alleen op een netwerk dat je vertrouwt.
- Voeg alleen computers toe die je herkent. Weet je het niet zeker, sluit dan de kaart (**Niet toevoegen**).
- Zet op een computer die zich nooit uit zichzelf bij een hoofdcomputer mag aanmelden **Vragen voordat je verbindt** aan in Instellingen, onder Verbindingen van andere computers. Over elke nieuwe hoofdcomputer wordt dan eerst gevraagd.
- Heb je een computer per ongeluk toegevoegd, verwijder hem dan in Instellingen, onder Verbindingen naar andere computers. Verwijderen is niet blijvend: als dat apparaat nog steeds aankondigt dat het bij jou hoort, verschijnt het opnieuw onder **Computers die wachten om toegevoegd te worden** als je op **Zoeken** klikt of deze computer opnieuw de hoofdcomputer maakt, en moet het opnieuw worden toegevoegd. Een herstart brengt het niet terug. Op een bestuurde computer sluit het verwijderen van een hoofdcomputer uit de lijst met geautoriseerde computers zijn verbinding meteen.

De volledige regels staan in de documentatie: [Versleuteling](/docs/encryption/) en [Wie een computer mag besturen](/docs/who-may-control/). Korte antwoorden op de veelgestelde vragen staan in de [FAQ](/faq/).

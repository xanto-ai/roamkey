---
title: RoamKey-instellingen en hoe je de taal wijzigt
description: Waar elke instelling in het venster Instellingen staat, hoe je de interface tussen 18 talen wisselt en wat de vertalingen niet dekken.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: De titel van deze pagina over instellingen en taal, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.5
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Open **Instellingen** met de knop Instellingen in de koptekstbalk van het RoamKey-venster. De instellingen zijn gesorteerd in negen groepen, van status en Algemeen tot Over. Om de taal te wijzigen, kies je er een onder **Instellingen › Algemeen › Taal**: de interface wisselt meteen, zonder herstart, en de keuze wordt onthouden.

## De groepen in Instellingen

![De groep “Algemeen” van het venster “Instellingen”: taal, hostnaam en poort, vingerafdruk van het certificaat en “Openen bij inloggen”](/media/window-general.en.webp)

De lange instellingenpagina van eerdere versies is nu het venster **Instellingen**. Alles is er nog, in deze groepen:

| Groep | Inhoud |
| --- | --- |
| Status: invoer lezen / uitvoeren | Of het lezen en uitvoeren van invoer aan staat, met **Opnieuw inschakelen** |
| Algemeen | **Taal**, hostnaam en poort, vingerafdruk van het certificaat, **Openen bij inloggen** |
| Automatisch vrijgeven bij besturen | Drempel voor vrijgeven |
| Verbindingen naar andere computers | **Toevoegen** (via het IP-adres), en één rij per verbinding met eigen opties: delen van klembord en bestanden, Command als Control, vereiste extra toets voor overgang, verbindingsadres |
| Verbindingen van andere computers | **Autoriseren**, de lijst met geautoriseerde computers, **Vragen voordat je verbindt** |
| Netwerkdetectie | mDNS-detectie |
| Privacy van het klembord | Uitgesloten apps |
| Toetscombinatie voor vrijgeven | De toetscombinatie die de muis vrijgeeft |
| Over | Versie, build, broncode |

Als je op een tegel van het canvas **Details…** kiest, opent **Instellingen** met de rij van die computer uitgeklapt.

Deze pagina’s leggen de opties uit: [Een computer toevoegen](/docs/adding-a-computer/) voor **Toevoegen** en **Autoriseren**, [Wie een computer mag besturen](/docs/who-may-control/) voor **Vragen voordat je verbindt**, [Hoe klembordsynchronisatie werkt](/docs/clipboard-sync/) voor delen en uitgesloten apps, en [Het configuratiebestand](/docs/configuration/) voor de opties van een verbinding.

## De taal wijzigen

![Het venster van de hoofdcomputer wisselt tussen talen en daarna naar de donkere weergave](/media/languages.webp)

De interface is beschikbaar in 18 talen. Elke taal staat in de taalkiezer onder zijn eigen naam:

English, 简体中文 (Vereenvoudigd Chinees), 繁體中文 (Traditioneel Chinees), Español (Spaans), العربية (Arabisch), Bahasa Indonesia (Indonesisch), Português (Brasil) (Braziliaans Portugees), Français (Frans), 日本語 (Japans), Русский (Russisch), Deutsch (Duits), Italiano (Italiaans), Nederlands (Nederlands), Polski (Pools), Türkçe (Turks), Tiếng Việt (Vietnamees), 한국어 (Koreaans) en हिन्दी (Hindi).

De eerste keuze van de kiezer, **Zoals het systeem**, is de standaard.

De keuze wordt opgeslagen als `ui_language` in `config.toml`, en meldingen die RoamKey verstuurt, gebruiken dezelfde taal. De uitvoer op de opdrachtregel en het logboek blijven in het Engels.

Arabisch wordt van rechts naar links getoond. Het opstellingscanvas wordt niet gespiegeld: een computer aan de rechterkant wordt nog steeds rechts getekend, zodat de echte richtingen kloppen.

## Hoe Zoals het systeem kiest

RoamKey loopt de lijst met voorkeurstalen van het systeem door en gebruikt de eerste die het heeft. Heeft het er geen van, dan gebruikt het Engels. Regionale varianten worden toegewezen aan de taal waartoe ze behoren, en elke taal heeft één vertaling:

- Portugees uit Portugal toont Braziliaans Portugees. Spaans uit elke regio toont de ene Spaanse vertaling.
- Chinees met traditioneel schrift, of uit Taiwan, Hongkong of Macau, toont Traditioneel Chinees. Elk ander Chinees toont Vereenvoudigd Chinees.
- Met de systeemtalen Zweeds en daarna Duits is de interface Duits.

## Bekende beperkingen

- Een paar teksten komen van GTK en libadwaita en volgen de in RoamKey gekozen taal niet: het contextmenu van tekstvelden (Knippen, Kopiëren, Plakken, Alles selecteren, Emoji invoegen), de tip “Zoeken” in de lijst met apps, de tooltip van de sluitknop van meldingen en de namen van knoppen die schermlezers voorlezen.
- Een taal wordt alleen aangeboden als de computer lettertypen heeft waarmee hij kan worden weergegeven. Dit wordt gecontroleerd voor Chinees, Japans, Koreaans, Russisch, Arabisch en Hindi. Ontbreken ze voor de systeemtaal, dan gebruikt RoamKey Engels.
- De tekst van de toestemmingsvragen van macOS volgt de systeemtaal, niet de in RoamKey gekozen taal.
- Het bureaubladbestand en de informatie voor softwarecentra op Linux houden hun bestaande talen (Engels, Duits en Vereenvoudigd Chinees).
- De vertalingen zijn met AI gemaakt en niet door moedertaalsprekers nagelezen. Automatische controles dekken ontbrekende vertalingen, consistente termen en afgekapte tekst, niet of een zin natuurlijk leest. Correcties zijn welkom.

---
title: "RoamKey in 18 talen: de interface en de website"
description: Welke 18 talen RoamKey en de website spreken, hoe de taal wordt gekozen, hoe de vertalingen zijn gemaakt en hoe je een fout in een ervan meldt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van dit bericht naast het RoamKey-logo
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

De RoamKey-interface is er in 18 talen, en deze website ook. Dit bericht somt ze op, legt uit hoe de taal in de app en op de site wordt gekozen en zegt duidelijk hoe de vertalingen zijn gemaakt: door AI, zonder nalezen door moedertaalsprekers. Vind je een fout, laat het ons weten; het laatste gedeelte zegt hoe.

## De talen

English, 简体中文 (Vereenvoudigd Chinees), 繁體中文 (Traditioneel Chinees), Español (Spaans), العربية (Arabisch), Bahasa Indonesia (Indonesisch), Português (Brasil) (Braziliaans Portugees), Français (Frans), 日本語 (Japans), Русский (Russisch), Deutsch (Duits), Italiano (Italiaans), Nederlands (Nederlands), Polski (Pools), Türkçe (Turks), Tiếng Việt (Vietnamees), 한국어 (Koreaans) en हिन्दी (Hindi).

![Het venster van de hoofdcomputer wisselt tussen talen en daarna naar de donkere weergave](/media/languages.webp)

## Hoe de app kiest

Standaard volgt de app het systeem. De instelling heet **Zoals het systeem**. RoamKey loopt de lijst met voorkeurstalen van het systeem door en gebruikt de eerste die het ondersteunt. Ondersteunt het er geen van, dan gebruikt het Engels.

Elke taal heeft één vertaling, dus regionale varianten delen die:

- Portugees uit Portugal toont Braziliaans Portugees. Spaans uit elke regio toont de ene Spaanse vertaling.
- Chinees in traditioneel schrift, of uit Taiwan, Hongkong of Macau, toont Traditioneel Chinees. Elk ander Chinees toont Vereenvoudigd Chinees.
- Staat Zweeds eerst in de lijst van het systeem en Duits tweede, dan is de interface Duits.

Om zelf te kiezen, open je **Instellingen**, ga je naar Algemeen en wijzig je **Taal**. De interface wisselt meteen, zonder herstart, en de keuze wordt onthouden. Meldingen van RoamKey gebruiken dezelfde taal. De uitvoer op de opdrachtregel en het logboek blijven in het Engels.

![De groep “Algemeen” van het venster “Instellingen”: taal, hostnaam en poort, vingerafdruk van het certificaat en “Openen bij inloggen”](/media/window-general.en.webp)

Arabisch wordt van rechts naar links getoond. Het opstellingscanvas wordt niet gespiegeld: een computer aan de rechterkant van je bureau wordt nog steeds rechts getekend.

## Hoe de website kiest

De pagina’s van deze site bestaan in alle 18 talen, elk op een eigen adres. De site stuurt je niet uit zichzelf naar een andere taal. Open je een Engelse pagina en geeft je browser de voorkeur aan een van de andere talen, dan zegt een kleine melding dat de pagina in jouw taal beschikbaar is en verwijst ernaar. Je kunt de melding sluiten, en je browser onthoudt dat. Het taalmenu bovenaan elke pagina wisselt op elk moment.

De vertaalde artikelen horen dezelfde woorden te gebruiken als de interface. Een knop die in de Engelse app **Discover** heet, hoort in een Duits artikel de naam te hebben die hij in de Duitse app heeft.

## Hoe de vertalingen zijn gemaakt

De vertalingen van de interface en van de website zijn door AI gemaakt. Ze zijn niet door moedertaalsprekers nagelezen. Voor de app zorgen automatische controles dat er geen tekst ontbreekt, dat de termen consistent worden gebruikt en dat er geen tekst is afgekapt. Ze kunnen niet bepalen of een zin natuurlijk leest.

Een zin kan dus stijf klinken, of een woord gebruiken dat een moedertaalspreker niet zou kiezen. Waar een vertaalde pagina van deze site afwijkt van de Engelse pagina, geldt de Engelse pagina.

## Wat onvertaald blijft

- Een paar teksten in de app komen van de interfacetoolkit, niet van RoamKey, en volgen de in RoamKey gekozen taal niet: bijvoorbeeld het menu van tekstvelden met Knippen, Kopiëren en Plakken, en de namen van knoppen die schermlezers voorlezen.
- De toestemmingsvragen van macOS volgen de taal van het systeem.
- Een taal wordt alleen aangeboden als de computer lettertypen heeft waarmee hij kan worden weergegeven. Dit wordt gecontroleerd voor Chinees, Japans, Koreaans, Russisch, Arabisch en Hindi.
- Op Linux bestaat het bureaubladbestand alleen in het Engels, Duits en Vereenvoudigd Chinees.

## Een fout melden

Correcties zijn welkom.

- Op deze website heeft elke vertaalde pagina onderaan een link: “Een fout in de vertaling gevonden? Laat het ons weten”. Artikelen hebben een vergelijkbare link onder de tekst.
- Voor de app: [open een issue op GitHub](https://github.com/xanto-ai/roamkey/issues).

Beide leiden naar de issuetracker op GitHub. Vermeld welke taal je bedoelt, waar de tekst verschijnt en wat er in plaats daarvan zou moeten staan.

De taalinstelling en de rest van het venster Instellingen worden beschreven in [Instellingen en taal](/docs/settings-and-language/).

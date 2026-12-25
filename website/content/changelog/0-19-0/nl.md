---
title: RoamKey 0.19.0
description: De eerste openbare release van RoamKey. Tegels tonen de echte achtergrond van elke computer, er is een nieuw pictogram en de installatieprogramma’s bevatten de licenties. Met bekende beperkingen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De woorden RoamKey 0.19.0 naast het RoamKey-logo
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 is uitgebracht op 2026-12-22. Het is de eerste openbare release van RoamKey: één toetsenbord en muis voor elke computer op je bureau. De lijst hieronder zegt wat er sinds 0.18.1 is veranderd.

![Het venster van de hoofdcomputer met een Mac in het midden en vier verbonden computers eromheen: twee met Windows, één met Linux en nog een Mac](/media/window-cross.en.webp)

## Nieuw

- **Echte achtergronden op de tegels.** Een tegel toont nu de echte achtergrond van zijn computer, standaard scherp. Zolang de aanwijzer op een tegel staat, verandert de achtergrond in matglas. Het eerste scherm en het venster van een bestuurde computer doen hetzelfde. Totdat de achtergrond is aangekomen, of als hij niet beschikbaar is, houdt de tegel de kleurblokken of het kleurverloop.
- **Hoe de achtergrond onderweg is.** De hoofdcomputer haalt van elke verbonden computer via de versleutelde verbinding een verkleinde kopie van de achtergrond op, hoogstens 640 pixels aan de langste zijde. De kopie blijft in het geheugen en maakt geen deel uit van de aankondiging op het lokale netwerk. Beide computers hebben deze versie nodig.
- **Licht en donker.** Een achtergrond met een lichte en een donkere versie wordt getoond in de versie die het bureaublad gebruikt, en volgt een wissel tussen de lichte en donkere weergave.
- **Een nieuw pictogram** voor de app, het systeemvak en de menubalk: een toetsdop verdeeld over twee computers, met de aanwijzer die de naad oversteekt.
- **Licenties in de installatieprogramma’s.** De installatieprogramma’s bevatten de licentie van RoamKey en die van de bibliotheken die ze bevatten.

## Opgelost

- Een gebeurtenis die naar het venster wordt gestuurd en groter is dan de socketbuffer, wordt niet meer afgekapt.
- Een venster dat stopt met lezen, wordt losgekoppeld in plaats van de andere op te houden.

## Bekende beperkingen

- Tekst van meer dan ongeveer 4 KB wordt niet naar de andere computer gekopieerd.
- Het kopiëren van bestanden van en naar Windows is nieuw en moet nog beter getest worden.
- Op Windows kan een opdracht die met `roamkey cli` wordt verstuurd, verloren gaan.

## Bijwerken

RoamKey werkt zichzelf nog niet bij. Stop RoamKey, installeer deze versie over de oude heen en doe hetzelfde op je andere computers. Instellingen en verbindingen blijven behouden.

## Downloaden

De installatieprogramma’s staan op de [downloadpagina](/download/).

| Systeem | Vereist |
| --- | --- |
| macOS | Apple silicon, macOS 15 of hoger |
| Windows | 64-bits Windows 10 of hoger, geen beheerdersrechten |
| Linux en Intel-Macs | Bouwen vanuit de broncode; zie [Bouwen vanuit de broncode](/docs/building-from-source/) |

Beide installatieprogramma’s zijn ondertekend en dat voor macOS is door Apple genotariseerd. Hun SHA-256-controlesommen staan in het bestand `SHA256SUMS.txt` van de release. Ze zijn gebouwd vanuit de broncode van deze versie, die onder GPL-3.0-or-later valt. RoamKey is een aangepaste versie van [Mousehop](https://github.com/jondkinney/mousehop).

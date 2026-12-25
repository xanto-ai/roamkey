---
title: Die Einstellungen von RoamKey und wie Sie die Sprache ändern
description: Wo sich jede Einstellung im Fenster Einstellungen befindet, wie Sie die Oberfläche zwischen ihren 18 Sprachen umschalten und was die Übersetzungen nicht abdecken.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über Einstellungen und Sprache neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.0
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Öffnen Sie die **Einstellungen** über die Schaltfläche Einstellungen in der Kopfleiste des RoamKey-Fensters. Die Einstellungen sind in neun Gruppen sortiert, von Status und Allgemein bis Info. Um die Sprache zu ändern, wählen Sie unter **Einstellungen › Allgemein › Sprache** eine aus: Die Oberfläche wechselt sofort, ohne Neustart, und die Wahl wird gemerkt.

## Die Gruppen in den Einstellungen

![Die Gruppe „Allgemein“ im Fenster „Einstellungen“: Sprache, Hostname und Port, Fingerabdruck des Zertifikats und „Beim Anmelden starten“](/media/window-general.en.webp)

Die lange Einstellungsseite früherer Versionen ist jetzt das Fenster **Einstellungen**. Alles ist weiterhin da, in diesen Gruppen:

| Gruppe | Inhalt |
| --- | --- |
| Status: Eingaben lesen / ausführen | Ob das Lesen und Ausführen von Eingaben aktiv ist, mit **Erneut aktivieren** |
| Allgemein | **Sprache**, Hostname und Port, Fingerabdruck des Zertifikats, **Beim Anmelden starten** |
| Automatische Freigabe beim Steuern | Schwellenwert für die Freigabe |
| Verbindungen zu anderen Computern | **Hinzufügen** (per IP-Adresse) und eine Zeile pro Verbindung mit eigenen Optionen: Teilen von Zwischenablage und Dateien, Command als Control, verlangte Zusatztaste zum Wechseln, Verbindungsadresse |
| Verbindungen von anderen Computern | **Autorisieren**, die Liste der autorisierten Computer, **Vor dem Verbinden nachfragen** |
| Netzwerkerkennung | mDNS-Erkennung |
| Datenschutz der Zwischenablage | Ausgeschlossene Apps |
| Tastenkombination zum Freigeben | Die Tastenkombination, die die Maus freigibt |
| Info | Version, Build, Quellcode |

Wenn Sie auf einer Kachel der Anordnungsfläche **Einzelheiten…** wählen, öffnen sich die **Einstellungen** mit aufgeklappter Zeile dieses Computers.

Diese Seiten erklären die Optionen: [Computer hinzufügen](/docs/adding-a-computer/) für **Hinzufügen** und **Autorisieren**, [Wer einen Computer steuern darf](/docs/who-may-control/) für **Vor dem Verbinden nachfragen**, [So funktioniert die Zwischenablage-Synchronisierung](/docs/clipboard-sync/) für das Teilen und ausgeschlossene Apps und [Die Konfigurationsdatei](/docs/configuration/) für die Optionen einer Verbindung.

## Die Sprache ändern

![Das Fenster des Hauptcomputers wechselt zwischen Sprachen und dann in den dunklen Modus](/media/languages.webp)

Die Oberfläche gibt es in 18 Sprachen. Jede steht in der Sprachauswahl unter ihrem eigenen Namen:

English, 简体中文 (Chinesisch, vereinfacht), 繁體中文 (Chinesisch, traditionell), Español (Spanisch), العربية (Arabisch), Bahasa Indonesia (Indonesisch), Português (Brasil) (Portugiesisch, Brasilien), Français (Französisch), 日本語 (Japanisch), Русский (Russisch), Deutsch, Italiano (Italienisch), Nederlands (Niederländisch), Polski (Polnisch), Türkçe (Türkisch), Tiếng Việt (Vietnamesisch), 한국어 (Koreanisch) und हिन्दी (Hindi).

Der erste Eintrag der Auswahl, **Wie das System**, ist die Voreinstellung.

Die Wahl wird als `ui_language` in `config.toml` gespeichert, und Mitteilungen von RoamKey verwenden dieselbe Sprache. Die Ausgabe der Befehlszeile und das Protokoll bleiben auf Englisch.

Arabisch wird von rechts nach links angezeigt. Die Anordnungsfläche wird nicht gespiegelt: Ein Computer rechts wird weiterhin rechts gezeichnet, sodass die wirklichen Richtungen stimmen.

## Wie Wie das System wählt

RoamKey geht die Liste der bevorzugten Sprachen des Systems durch und verwendet die erste, die es hat. Hat es keine davon, verwendet es Englisch. Regionale Varianten werden der Sprache zugeordnet, zu der sie gehören, und jede Sprache hat genau eine Übersetzung:

- Portugiesisch aus Portugal zeigt brasilianisches Portugiesisch. Spanisch aus jeder Region zeigt die eine spanische Übersetzung.
- Chinesisch mit traditioneller Schrift oder aus Taiwan, Hongkong oder Macau zeigt traditionelles Chinesisch. Jedes andere Chinesisch zeigt vereinfachtes Chinesisch.
- Bei den Systemsprachen Schwedisch, dann Deutsch ist die Oberfläche deutsch.

## Bekannte Einschränkungen

- Einige Texte stammen von GTK und libadwaita und folgen nicht der in RoamKey gewählten Sprache: das Kontextmenü von Textfeldern (Ausschneiden, Kopieren, Einfügen, Alles auswählen, Emoji einfügen), der Hinweis „Suchen“ in der Liste der Apps, der Tooltip der Schließen-Schaltfläche von Mitteilungen und die Schaltflächennamen, die Screenreader vorlesen.
- Eine Sprache wird nur angeboten, wenn der Computer Schriften hat, die sie darstellen können. Das wird für Chinesisch, Japanisch, Koreanisch, Russisch, Arabisch und Hindi geprüft. Fehlen sie für die Systemsprache, verwendet RoamKey Englisch.
- Der Text der macOS-Berechtigungsabfragen folgt der Systemsprache, nicht der in RoamKey gewählten Sprache.
- Der Linux-Desktop-Eintrag und die Informationen für Software-Center behalten ihre bisherigen Sprachen (Englisch, Deutsch und vereinfachtes Chinesisch).
- Die Übersetzungen wurden von einer KI erstellt und nicht von Muttersprachlern geprüft. Automatische Prüfungen erfassen fehlende Übersetzungen, einheitliche Begriffe und abgeschnittenen Text, nicht aber, ob ein Satz natürlich klingt. Korrekturen sind willkommen.

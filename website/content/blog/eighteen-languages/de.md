---
title: "RoamKey in 18 Sprachen: die Oberfläche und die Website"
description: In welchen 18 Sprachen RoamKey und seine Website verfügbar sind, wie die Sprache gewählt wird, wie die Übersetzungen entstanden sind und wie Sie einen Fehler in einer davon melden.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Beitrags neben dem RoamKey-Logo
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

Die Oberfläche von RoamKey gibt es in 18 Sprachen, und diese Website ebenso. Dieser Beitrag listet sie auf, erklärt, wie die Sprache in der App und auf der Website gewählt wird, und sagt offen, wie die Übersetzungen entstanden sind: durch KI, ohne Prüfung durch Muttersprachler. Wenn Sie einen Fehler finden, sagen Sie es uns; der letzte Abschnitt erklärt, wie.

## Die Sprachen

English, 简体中文 (Chinesisch, vereinfacht), 繁體中文 (Chinesisch, traditionell), Español (Spanisch), العربية (Arabisch), Bahasa Indonesia (Indonesisch), Português (Brasil) (brasilianisches Portugiesisch), Français (Französisch), 日本語 (Japanisch), Русский (Russisch), Deutsch, Italiano (Italienisch), Nederlands (Niederländisch), Polski (Polnisch), Türkçe (Türkisch), Tiếng Việt (Vietnamesisch), 한국어 (Koreanisch) und हिन्दी (Hindi).

![Das Fenster des Hauptcomputers wechselt zwischen Sprachen und dann in den dunklen Modus](/media/languages.webp)

## Wie die App wählt

Standardmäßig folgt die App dem System. Die Einstellung heißt **Wie das System**. RoamKey geht die Liste der bevorzugten Sprachen des Systems durch und verwendet die erste, die es unterstützt. Unterstützt es keine davon, verwendet es Englisch.

Jede Sprache hat eine Übersetzung, regionale Varianten teilen sie sich daher:

- Portugiesisch aus Portugal zeigt brasilianisches Portugiesisch. Spanisch aus jeder Region zeigt die eine spanische Übersetzung.
- Chinesisch in traditioneller Schrift oder aus Taiwan, Hongkong oder Macau zeigt traditionelles Chinesisch. Jedes andere Chinesisch zeigt vereinfachtes Chinesisch.
- Führt das System zuerst Schwedisch und an zweiter Stelle Deutsch auf, ist die Oberfläche deutsch.

Wenn Sie selbst wählen möchten, öffnen Sie die **Einstellungen**, gehen Sie zu Allgemein und ändern Sie **Sprache**. Die Oberfläche wechselt sofort, ohne Neustart, und die Wahl wird gemerkt. Mitteilungen von RoamKey verwenden dieselbe Sprache. Die Ausgabe der Befehlszeile und das Protokoll bleiben auf Englisch.

![Die Gruppe „Allgemein“ im Fenster „Einstellungen“: Sprache, Hostname und Port, Fingerabdruck des Zertifikats und „Beim Anmelden starten“](/media/window-general.en.webp)

Arabisch wird von rechts nach links angezeigt. Die Anordnungsfläche wird nicht gespiegelt: Ein Computer rechts von Ihrem Schreibtisch wird weiterhin rechts gezeichnet.

## Wie die Website wählt

Die Seiten dieser Website gibt es in allen 18 Sprachen, jeweils unter einer eigenen Adresse. Die Website leitet Sie nicht von selbst in eine andere Sprache um. Öffnen Sie eine englische Seite und Ihr Browser bevorzugt eine der anderen Sprachen, weist ein kleiner Hinweis darauf hin, dass die Seite in Ihrer Sprache verfügbar ist, und verlinkt sie. Sie können den Hinweis schließen, und Ihr Browser merkt sich das. Das Sprachmenü oben auf jeder Seite wechselt jederzeit.

Die übersetzten Artikel sollen dieselben Wörter wie die Oberfläche verwenden. Eine Schaltfläche, die in der englischen App **Discover** heißt, soll in einem deutschen Artikel den Namen tragen, den sie in der deutschen App hat.

## Wie die Übersetzungen entstanden sind

Die Übersetzungen der Oberfläche und der Website wurden von einer KI erstellt. Sie wurden nicht von Muttersprachlern geprüft. Für die App stellen automatische Prüfungen sicher, dass kein Text fehlt, dass die Begriffe einheitlich verwendet werden und dass kein Text abgeschnitten ist. Ob ein Satz natürlich klingt, können sie nicht beurteilen.

Ein Satz kann also steif klingen oder ein Wort verwenden, das ein Muttersprachler nicht wählen würde. Weicht eine übersetzte Seite dieser Website von der englischen Seite ab, gilt die englische Seite.

## Was unübersetzt bleibt

- Einige Texte in der App stammen aus dem Oberflächen-Toolkit, nicht aus RoamKey, und folgen nicht der in RoamKey gewählten Sprache: zum Beispiel das Menü von Textfeldern mit Ausschneiden, Kopieren und Einfügen und die Namen von Schaltflächen, die Screenreader vorlesen.
- Die Berechtigungsabfragen von macOS folgen der Sprache des Systems.
- Eine Sprache wird nur angeboten, wenn der Computer Schriften hat, die sie darstellen können. Das wird für Chinesisch, Japanisch, Koreanisch, Russisch, Arabisch und Hindi geprüft.
- Unter Linux gibt es den Desktop-Eintrag nur auf Englisch, Deutsch und vereinfachtem Chinesisch.

## Einen Fehler melden

Korrekturen sind willkommen.

- Auf dieser Website hat jede übersetzte Seite unten einen Link: „Fehler in der Übersetzung gefunden? Sagen Sie uns Bescheid“. Artikel haben einen ähnlichen Link unter dem Text.
- Für die App [öffnen Sie ein Issue auf GitHub](https://github.com/xanto-ai/roamkey/issues).

Beide führen zum Issue-Tracker auf GitHub. Bitte nennen Sie, welche Sprache Sie meinen, wo der Text erscheint und was stattdessen dort stehen sollte.

Die Spracheinstellung und der Rest des Fensters Einstellungen sind unter [Einstellungen und Sprache](/docs/settings-and-language/) beschrieben.

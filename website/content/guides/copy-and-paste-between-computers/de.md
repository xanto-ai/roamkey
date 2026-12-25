---
title: Zwischen zwei Computern mit RoamKey kopieren und einfügen
description: Was die Zwischenablage-Synchronisierung von RoamKey tut, wo ihre Grenzen liegen (reiner Text bis 4 KiB, Dateien auf macOS und Windows) und wie Sie sie für einen Computer abschalten.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t004
product: 0.19.0
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Kopieren Sie Text auf einem Computer, bewegen Sie den Zeiger zu einem anderen und fügen Sie ein: RoamKey sendet den Text mit. Es verarbeitet reinen Text bis 4 KiB pro Kopiervorgang und auf macOS und Windows auch Dateien und Ordner. Das Teilen ist für neue Verbindungen aktiviert, und jede Richtung hat für jeden Computer einen eigenen Schalter, sodass Sie es abschalten können.

## Text kopieren

1. Markieren Sie auf einem Computer Text und kopieren Sie ihn wie gewohnt.
2. Bewegen Sie den Zeiger zum anderen Computer.
3. Fügen Sie wie gewohnt ein.

![Auf einem Mac kopierter Text wird in ein Fenster auf einem Windows-Computer eingefügt](/media/clipboard.en.webp)

Es funktioniert in beide Richtungen und zwischen verschiedenen Systemen. Es funktioniert auch mit einem Computer, der nicht neben dem Hauptcomputer liegt. Zwischen zwei gesteuerten Computern läuft der Text über den Hauptcomputer.

Das Teilen beginnt, sobald sich ein Computer verbindet. Sie müssen den Zeiger nicht erst auf ihn bewegen. Eine Besonderheit: Text, den Sie kopiert haben, bevor Sie für einen Computer auf **Erlauben** geklickt haben, wird danach nicht gesendet. Kopieren Sie ihn erneut.

## Dateien auf macOS und Windows kopieren

1. Kopieren Sie Dateien oder Ordner im Finder oder im Datei-Explorer.
2. Bewegen Sie den Zeiger zum anderen Computer.
3. Drücken Sie Command+V unter macOS oder Strg+V unter Windows.

Beim Kopieren wird nur die Liste der Dateien angekündigt. Die Dateien selbst werden verschlüsselt gesendet, wenn Sie einfügen. Das heißt, der Computer, von dem Sie kopiert haben, muss in diesem Moment noch verbunden sein und die Dateien noch haben.

![Zwei auf einem Mac kopierte Dateien erscheinen nach dem Einfügen in einem Ordner auf einem anderen Mac](/media/files.en.webp)

- Dauert ein Download unter macOS länger als 15 Sekunden, fügt RoamKey nicht von selbst ein. Es zeigt eine Mitteilung, und Sie drücken erneut Command+V.
- Bei einem Download über 50 MB erscheint beim Start eine Mitteilung.
- Nur das einfache Tastenkürzel zum Einfügen wird so behandelt. Das Einfügen über ein Menü verhält sich wie gewohnt.

Das Kopieren von Dateien von und zu Windows ist neu und braucht mehr Tests. Linux unterstützt das Kopieren von Dateien noch nicht. Die Einzelheiten stehen unter [Dateien kopieren](/docs/copying-files/).

## Die Grenzen

- **Nur reiner Text.** Formatierung bleibt nicht erhalten. Bilder werden nicht synchronisiert, ebenso wenig formatierter Text.
- **Bis 4 KiB pro Kopiervorgang.** Das Limit zählt Bytes in UTF-8, nicht Zeichen, und ein kleiner Teil wird von RoamKey selbst belegt. Ein englischer Buchstabe braucht ein Byte, die meisten chinesischen Zeichen drei, sodass das Limit in manchen Sprachen früher erreicht wird. Längerer Text wird nicht gesendet. Er bleibt in der Zwischenablage des Computers, auf dem Sie ihn kopiert haben.
- **Der andere Computer muss verbunden sein.** Eine Kopie auf einem gesteuerten Computer, während der Hauptcomputer nicht verbunden ist, wird nicht für später aufbewahrt.
- **Sehr schnelle Kopien.** RoamKey sieht in kurzen Abständen in die Zwischenablage. Zwei Kopien fast im selben Moment können als eine ankommen.

## Für einen Computer abschalten

Jede Verbindung hat vier Schalter. Text und Dateien sind getrennt, ebenso die beiden Richtungen.

| Schalter in den Einstellungen | Was er erlaubt |
| --- | --- |
| **Zwischenablage mit dem anderen Computer teilen** | Text, den Sie auf diesem Computer kopieren, geht an jenen Computer |
| **Zwischenablage vom anderen Computer annehmen** | Text, der auf jenem Computer kopiert wird, kommt in die Zwischenablage dieses Computers |
| **Dateien senden** | Dateien, die Sie auf diesem Computer kopieren oder ziehen, können an jenen Computer gehen |
| **Dateien empfangen** | Dateien, die auf jenem Computer kopiert oder gezogen werden, können auf diesem Computer ankommen |

So ändern Sie sie auf dem Hauptcomputer:

1. Öffnen Sie im Fenster des Hauptcomputers das Menü auf der Kachel des Computers und wählen Sie **Einzelheiten…**. Die Einstellungen öffnen sich mit aufgeklappter Zeile dieses Computers.
2. Schalten Sie die Schalter aus, die Sie nicht möchten.

![Die vier Freigabe-Schalter einer Verbindung im Fenster „Einstellungen“: zwei für die Zwischenablage und zwei für Dateien, alle eingeschaltet](/media/window-sharing.en.webp)

Die Änderung wirkt sofort und bleibt nach einem Neustart erhalten. Für jede Richtung werden beide Computer geprüft, eine Richtung ist also geschlossen, sobald einer der beiden sie ausgeschaltet hat. Auf einem gesteuerten Computer stehen die Schalter für den Hauptcomputer in den **Einstellungen** unter Verbindungen von anderen Computern.

Das Ausschalten der Text-Schalter lässt das Kopieren von Dateien aktiviert, und umgekehrt. Bei einem Computer, der keine Dateien annehmen kann, etwa einem Linux-Computer, sind **Dateien senden** und **Dateien empfangen** ausgegraut.

## Passwörter fernhalten

Manche Kopien sollten den Computer nie verlassen.

- Wählen Sie in den **Einstellungen** unter Datenschutz der Zwischenablage **Verwalten** und wählen Sie die Apps, deren Kopien nie geteilt werden, zum Beispiel einen Passwortmanager. RoamKey prüft, welche App im Moment des Kopierens im Vordergrund ist.
- Unter macOS werden Kopien, die eine App als verborgen kennzeichnet, automatisch ausgelassen. Die meisten Passwortmanager kennzeichnen ihre Kopien so.

![Das Fenster „Datenschutz der Zwischenablage“ mit zwei ausgeschlossenen Apps und einer Auswahl zum Hinzufügen einer weiteren](/media/window-clipboard-privacy.en.webp)

Die Liste gilt für jeden Computer einzeln; legen Sie sie daher auf jedem Computer an, auf dem Sie Passwörter kopieren.

## Wo Sie mehr lesen

- [Zwischenablage-Synchronisierung](/docs/clipboard-sync/) beschreibt jeden Schalter und die passenden Schlüssel in der Konfigurationsdatei.
- [Dateien kopieren](/docs/copying-files/) behandelt das Ziehen von Dateien über den Bildschirmrand und die Grenzen unter Windows.
- [Verschlüsselung](/docs/encryption/) erklärt, wie die Verbindung zwischen den Computern geschützt ist.

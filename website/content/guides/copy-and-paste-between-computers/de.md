---
title: Zwischen zwei Computern mit RoamKey kopieren und einfügen
description: Was die Zwischenablage-Synchronisierung von RoamKey tut, wo ihre Grenzen liegen (reiner Text bis 100 MiB, Dateien auf macOS und Windows) und wie Sie sie für einen Computer abschalten.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t004
product: 0.19.5
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Kopieren Sie Text auf einem Computer, bewegen Sie den Zeiger zu einem anderen und fügen Sie ein: RoamKey sendet den Text mit. Es verarbeitet reinen Text bis 100 MiB pro Kopiervorgang und auf macOS und Windows auch Dateien und Ordner. Das Teilen ist für neue Verbindungen aktiviert, und jede Richtung hat für jeden Computer einen eigenen Schalter, sodass Sie es abschalten können.

## Text kopieren

1. Markieren Sie auf einem Computer Text und kopieren Sie ihn wie gewohnt.
2. Bewegen Sie den Zeiger zum anderen Computer.
3. Fügen Sie wie gewohnt ein.

![Auf einem Mac kopierter Text wird in ein Fenster auf einem Windows-Computer eingefügt](/media/clipboard.en.webp)

Es funktioniert in beide Richtungen und zwischen verschiedenen Systemen. Es funktioniert auch mit einem Computer, der nicht neben dem Hauptcomputer liegt. Zwischen zwei gesteuerten Computern läuft der Text über den Hauptcomputer.

Das Teilen beginnt, sobald sich ein Computer verbindet. Sie müssen den Zeiger nicht erst auf ihn bewegen. Eine Besonderheit: Text, den Sie kopiert haben, bevor Sie einen Computer hinzugefügt haben, wird danach nicht gesendet. Kopieren Sie ihn erneut.

## Dateien auf macOS und Windows kopieren

1. Kopieren Sie Dateien oder Ordner im Finder oder im Datei-Explorer.
2. Bewegen Sie den Zeiger zum anderen Computer.
3. Drücken Sie Command+V unter macOS oder Strg+V unter Windows.

Beim Kopieren wird nur die Liste der Dateien angekündigt. Die Dateien selbst werden verschlüsselt gesendet, wenn Sie einfügen. Das heißt, der Computer, von dem Sie kopiert haben, muss in diesem Moment noch verbunden sein und die Dateien noch haben.

![Zwei auf einem Mac kopierte Dateien erscheinen nach dem Einfügen in einem Ordner auf einem anderen Mac](/media/files.en.webp)

- Fügen Sie auf einem Mac einmal in einem Finder-Fenster oder auf dem Schreibtisch ein und machen Sie mit etwas anderem weiter. Die Dateien erscheinen in diesem Ordner, wenn sie vollständig sind. Beim ersten Mal fragt macOS, ob RoamKey den Finder steuern darf.
- In jeder anderen App auf einem Mac fügt RoamKey nicht von selbst ein, wenn der Download länger als 15 Sekunden dauert. Es sagt Ihnen, wenn die Dateien bereit sind, und Sie drücken erneut Command+V.
- Auf einem Mac zeigt ein kleines Fenster in der oberen rechten Ecke, was gerade ankommt, mit einer Schaltfläche zum Abbrechen. Unter Windows erscheint bei einem Download über 50 MB beim Start ein Hinweis.
- Nur das einfache Tastenkürzel zum Einfügen wird so behandelt. Das Einfügen über ein Menü verhält sich wie gewohnt.

![Das kleine Fenster in der Ecke eines Mac: eine laufende Übertragung mit Fortschrittsbalken und eine abgeschlossene](/media/window-transfer.en.webp)

Das Kopieren von Dateien von und zu Windows ist neu und braucht mehr Tests. Linux unterstützt das Kopieren von Dateien noch nicht. Die Einzelheiten stehen unter [Dateien kopieren](/docs/copying-files/).

## Die Grenzen

- **Nur reiner Text.** Formatierung bleibt nicht erhalten. Bilder werden nicht synchronisiert, ebenso wenig formatierter Text.
- **Bis 100 MiB pro Kopiervorgang.** Das Limit zählt Bytes in UTF-8, nicht Zeichen: Ein englischer Buchstabe braucht ein Byte, die meisten chinesischen Zeichen drei. Längerer Text wird nicht gesendet, und eine Mitteilung weist darauf hin. Er bleibt in der Zwischenablage des Computers, auf dem Sie ihn kopiert haben.
- **Lange Texte brauchen etwas mehr.** Das Kopieren von Text, der länger als ein paar Kilobyte ist, ist neu und wurde nur auf macOS getestet, noch nicht unter Windows oder Linux. Beide Computer brauchen eine Version, die lange Texte unterstützt, und der TCP-Port von RoamKey muss offen sein. Unter Linux gelten einige eigene Grenzen. Siehe [Lange Texte](/docs/clipboard-sync/#long-text).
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

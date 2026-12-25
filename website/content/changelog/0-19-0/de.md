---
title: RoamKey 0.19.0
description: Die erste öffentliche Version von RoamKey. Kacheln zeigen das echte Hintergrundbild jedes Computers, es gibt ein neues Symbol, und die Installer enthalten die Lizenzen. Mit bekannten Einschränkungen.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Die Worte RoamKey 0.19.0 neben dem RoamKey-Logo
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 wurde am 2026-12-22 veröffentlicht. Es ist die erste öffentliche Version von RoamKey: eine Tastatur und Maus für jeden Computer auf Ihrem Schreibtisch. Die Liste unten sagt, was sich seit 0.18.1 geändert hat.

![Das Fenster des Hauptcomputers mit einem Mac in der Mitte und vier verbundenen Computern darum herum: zwei mit Windows, einer mit Linux und ein weiterer Mac](/media/window-cross.en.webp)

## Neu

- **Echte Hintergrundbilder auf den Kacheln.** Eine Kachel zeigt jetzt das echte Hintergrundbild ihres Computers, standardmäßig scharf. Solange der Zeiger auf einer Kachel ist, wird das Hintergrundbild zu Milchglas. Der erste Bildschirm und das Fenster eines gesteuerten Computers verhalten sich genauso. Bis das Hintergrundbild angekommen ist oder wenn es nicht zu bekommen ist, behält die Kachel die Farbblöcke oder den Farbverlauf.
- **Wie das Hintergrundbild übertragen wird.** Der Hauptcomputer holt von jedem verbundenen Computer über die verschlüsselte Verbindung eine verkleinerte Kopie des Hintergrundbilds, höchstens 640 Pixel an der längsten Seite. Die Kopie bleibt im Arbeitsspeicher und ist nicht Teil der Ankündigung im lokalen Netzwerk. Beide Computer brauchen diese Version.
- **Hell und dunkel.** Ein Hintergrundbild mit einer hellen und einer dunklen Version wird in der Version gezeigt, die der Desktop verwendet, und folgt einem Wechsel zwischen hellem und dunklem Modus.
- **Ein neues Symbol** für die App, den Tray und die Menüleiste: eine Tastenkappe, die zwischen zwei Computern geteilt ist, mit dem Zeiger, der die Naht überquert.
- **Lizenzen in den Installern.** Die Installer enthalten die Lizenz von RoamKey und die der enthaltenen Bibliotheken.

## Behoben

- Ein an das Fenster gesendetes Ereignis, das größer als der Socket-Puffer ist, wird nicht mehr abgeschnitten.
- Ein Fenster, das aufhört zu lesen, wird getrennt, statt die anderen aufzuhalten.

## Bekannte Einschränkungen

- Text mit mehr als etwa 4 KB wird nicht auf den anderen Computer kopiert.
- Das Kopieren von Dateien von und zu Windows ist neu und braucht mehr Tests.
- Unter Windows kann ein mit `roamkey cli` gesendeter Befehl verloren gehen.

## Aktualisieren

RoamKey aktualisiert sich noch nicht selbst. Beenden Sie RoamKey, installieren Sie diese Version über die alte und tun Sie dasselbe auf Ihren anderen Computern. Einstellungen und Verbindungen bleiben erhalten.

## Download

Die Installer stehen auf der [Download-Seite](/download/).

| System | Voraussetzungen |
| --- | --- |
| macOS | Apple Silicon, macOS 15 oder neuer |
| Windows | 64-Bit-Windows 10 oder neuer, keine Administratorrechte |
| Linux und Intel-Macs | Aus dem Quellcode bauen; siehe [Aus dem Quellcode bauen](/docs/building-from-source/) |

Beide Installer sind signiert, und der für macOS ist von Apple notarisiert. Ihre SHA-256-Prüfsummen stehen in der Datei `SHA256SUMS.txt` der Version. Sie werden aus dem Quellcode dieser Version gebaut, der unter GPL-3.0-or-later steht. RoamKey ist eine veränderte Version von [Mousehop](https://github.com/jondkinney/mousehop).

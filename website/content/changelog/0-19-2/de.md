---
title: RoamKey 0.19.2
description: Neue Computer in die Anordnung ziehen, Text bis 100 MiB kopieren, Dateien auf dem Mac im Hintergrund empfangen und bei schlechter Verbindung tippen, ohne Tasten zu verlieren.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: Die Worte RoamKey 0.19.2 neben dem RoamKey-Logo
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 wurde am 2026-12-25 veröffentlicht. Es verbessert vier Dinge: das Hinzufügen eines Computers, das Kopieren langer Texte, das Empfangen von Dateien auf einem Mac und das Tippen bei schlechter Verbindung. Die öffentliche Version davor war 0.19.0.

Das [Änderungsprotokoll im Quellcode](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) führt dazwischen noch eine weitere Version auf, mit zwei Korrekturen für Computer, die in ein anderes Netzwerk wechseln. Sie wurde nie einzeln veröffentlicht. Ihre Korrekturen kommen mit dieser Version, und alles, was unten steht, ist neu seit 0.19.0.

## Neue Computer an ihren Platz ziehen

Ziehen Sie die Karte eines neuen Computers aus **Computer, die aufs Hinzufügen warten** in die Anordnung und lassen Sie los. Der Computer wird verbunden und landet dort, wo Sie loslassen, auch zwischen zwei anderen. Das ersetzt die Schaltflächen **Erlauben** und **Ignorieren**.

![Eine Karte wird an eine freie Stelle auf der Anordnungsfläche gezogen; eine gestrichelte Umrandung zeigt, wo der Computer landet](/media/window-drag-card.en.webp)

Soll ein Computer draußen bleiben, schließen Sie seine Karte (**Nicht hinzufügen**). Um ihn ohne Ziehen hinzuzufügen, wählen Sie **Hinzufügen** im Menü der Karte. Mehr steht unter [Computer hinzufügen](/docs/adding-a-computer/).

## Text bis 100 MiB kopieren

Text bis 100 MiB lässt sich jetzt auf einen anderen Computer kopieren. In 0.19.0 ging Text mit mehr als etwa 4 KB ohne jeden Hinweis verloren. Langer Text wird über dieselbe verschlüsselte Verbindung übertragen wie Dateien.

- Eine Mitteilung sagt Ihnen, wenn ein Text zu lang ist, wenn der andere Computer eine zu alte Version hat und wenn ein Text nicht angekommen ist. Während einer langsamen Übertragung sagt eine Mitteilung, dass der Text empfangen wird, und die nächste, dass Sie ihn jetzt einfügen können.
- Beide Computer brauchen 0.19.2. Ein Computer mit einer älteren Version erhält weiterhin kurzen Text.
- Das Kopieren langer Texte wurde bisher nur auf macOS getestet, noch nicht unter Windows oder Linux.

Die Bedingungen und Grenzen stehen unter [So funktioniert die Zwischenablage-Synchronisierung](/docs/clipboard-sync/#long-text).

## Dateien kommen auf dem Mac im Hintergrund an

Legen Sie Dateien in einem Finder-Fenster oder auf dem Schreibtisch eines Mac ab, oder drücken Sie dort einmal ⌘V, und machen Sie mit etwas anderem weiter. Die Dateien erscheinen in diesem Ordner, sobald sie vollständig sind. Wenn Sie zum ersten Mal so einfügen, fragt macOS, ob RoamKey den Finder steuern darf.

![Dateien werden in einem Ordner abgelegt, die Arbeit geht woanders weiter, und die Dateien erscheinen im Ordner, sobald sie vollständig sind](/media/files-background.webp)

Ein kleines Fenster in der Ecke des Bildschirms zeigt, was kommt, von welchem Computer und wie viel schon da ist, mit einer Schaltfläche zum Abbrechen. Danach sagt es, wohin die Dateien gelegt wurden oder warum sie nicht angekommen sind. Es gehört zu RoamKey selbst und hängt daher nicht von den Mitteilungseinstellungen des Mac ab. Mehr steht unter [Dateien kopieren und ziehen](/docs/copying-files/#the-transfer-window-on-a-mac).

![Das kleine Fenster in der Ecke eines Mac: eine laufende Übertragung mit Fortschrittsbalken und eine abgeschlossene](/media/window-transfer.en.webp)

## Tippen bei schlechter Verbindung

Solange Sie einen anderen Computer steuern, wird jeder Tastendruck und jeder Klick wiederholt, bis dieser Computer ihn bestätigt. Ein kurzer Aussetzer im Netzwerk verschluckt oder verdoppelt deshalb keine Taste mehr: Was Sie getippt haben, wird der Reihe nach ausgeführt.

- Bleibt die Verbindung länger als 5 Sekunden weg, kommen Maus und Tastatur zum Hauptcomputer zurück. Eine Mitteilung sagt, wie viele Tastendrücke nicht angekommen sind und für welchen Computer. Sie werden später nicht von selbst nachgeholt.
- Die Tastenkombination, die die Maus zurückholt, funktioniert immer, auch bei unterbrochener Verbindung.
- Beide Computer brauchen 0.19.2. Mit einer älteren Version auf einer der beiden Seiten verhalten sich die Tasten wie bisher.
- Das wurde zwischen Macs getestet, aber noch nicht auf einem echten Windows- oder Linux-Computer.

Die Einzelheiten stehen unter [Tippen bei schlechter Verbindung](/docs/arranging-computers/#typing-over-a-poor-connection).

## Weitere Änderungen und Korrekturen

- **Netzwerkwechsel.** Computer verbinden sich von selbst wieder, nachdem sie in ein anderes Netzwerk oder zurück gewechselt sind. In 0.19.0 musste RoamKey dafür manchmal neu gestartet werden.
- **Verbindungen aus der Zeit vor der automatischen Suche.** Sie finden ihren Computer wieder, wenn sich sein Hostname mit dem Netzwerk ändert, und verwechseln ihn nicht mehr mit einem anderen Computer gleichen Namens.
- **Einen Computer zwischen zwei andere setzen.** Eine Kachel, die Sie zwischen zwei anderen ablegen, kommt jetzt mit einem einzigen Ziehen dazwischen. Legen Sie sie mitten auf einer Kachel ab, tauschen die beiden weiterhin die Plätze.
- **Der Zeiger auf einem gesteuerten Mac.** Er bleibt dort nicht mehr hängen, wenn das Loslassen einer rechten, mittleren oder seitlichen Maustaste unterwegs verloren ging.
- **In einem Finder-Fenster abgelegte Dateien.** Unter neueren macOS-Versionen gingen sie verloren, wenn Sie während der Übertragung Maus oder Tastatur berührten. Das passiert nicht mehr.
- **In einer anderen App auf dem Mac abgelegte Dateien.** Bricht ein Klick, ein Tastendruck oder ein Scrollen die Übergabe ab, werden die Dateien jetzt einen Tag lang aufbewahrt, statt gelöscht zu werden.
- **exFAT-Datenträger.** Auf dem Mac lassen sich Dateien jetzt auch in einem Ordner auf einem exFAT-Datenträger ablegen.
- **Computer, die dem Beitritt noch nicht zugestimmt haben.** Sie erscheinen nicht mehr im Fenster des Hauptcomputers. Ihre Karte erscheint, sobald sie zustimmen.

## Bekannte Einschränkungen

- Das Kopieren von Dateien von und zu Windows ist noch neu. Es wurde noch nicht von Anfang bis Ende auf einem echten Windows-Desktop durchgespielt.
- Unter Windows kann ein mit `roamkey cli` gesendeter Befehl verloren gehen.

## Aktualisieren

Aktualisieren Sie alle Ihre Computer zusammen. Das Kopieren langer Texte und das Wiederholen verlorener Tastendrücke funktionieren nur, wenn beide Computer 0.19.2 haben.

RoamKey sucht nicht nach neuen Versionen und aktualisiert sich nicht selbst. Laden Sie den Installer von der [Download-Seite](/download/), beenden Sie RoamKey, installieren Sie diese Version über die alte und tun Sie dasselbe auf Ihren anderen Computern. Einstellungen und Verbindungen bleiben erhalten. Unter Linux und auf Intel-Macs bauen Sie RoamKey aus dem Quellcode; siehe [Aus dem Quellcode bauen](/docs/building-from-source/).

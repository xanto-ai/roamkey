---
title: Eine Tastatur und Maus zwischen einem Mac und einem Windows-PC teilen
description: Schritt für Schritt vom Download bis zum ersten Wechsel. RoamKey auf Mac und Windows-PC installieren, den Hauptcomputer wählen, den anderen hineinziehen und hinüberwechseln.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t003
product: 0.19.2
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Installieren Sie RoamKey auf beiden Computern und öffnen Sie es auf beiden. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**. Wenn der andere Computer erscheint, ziehen Sie ihn in die Anordnung. Schieben Sie dann den Zeiger über den Bildschirmrand: Er setzt sich auf dem anderen Computer fort, und die Tastatur folgt. RoamKey ist kostenlos.

![Der Zeiger wechselt von einem Mac zu einem Windows-Computer, dort wird mit derselben Tastatur Text getippt, und der Zeiger geht zurück](/media/mac-windows.webp)

## Was Sie brauchen

- Einen Mac mit Apple Silicon und macOS 15 oder neuer. Auf einem Intel-Mac muss RoamKey aus dem Quellcode gebaut werden; siehe [Aus dem Quellcode bauen](/docs/building-from-source/).
- Einen PC mit 64-Bit-Windows 10 oder neuer.
- Beide Computer im selben lokalen Netzwerk, per Kabel oder WLAN. Verwenden Sie ein Netzwerk, dem Sie vertrauen.
- Einen Bildschirm für jeden Computer. RoamKey teilt Tastatur und Maus, nicht das Bild.
- Dieselbe Version von RoamKey auf beiden.

## Schritt 1: RoamKey auf dem Mac installieren

1. Laden Sie die `.dmg`-Datei von der [Download-Seite](/download/) herunter.
2. Öffnen Sie sie und ziehen Sie RoamKey in „Programme“.
3. Starten Sie RoamKey. Die App ist mit einer Developer ID signiert und von Apple notarisiert.
4. Ein Fenster **RoamKey einrichten** listet zwei Berechtigungen auf, Bedienungshilfen und Eingabeüberwachung, jeweils mit einer Schaltfläche **Einstellungen öffnen**. Erlauben Sie sie in den Systemeinstellungen. RoamKey startet von selbst neu, wenn sie erlaubt sind. „Bedienungshilfen“ allein genügt, damit RoamKey funktioniert.

![Das Einrichtungsfenster auf einem Mac mit den beiden Berechtigungen, die RoamKey anfordert, „Bedienungshilfen“ und „Eingabeüberwachung“, beide noch nicht erlaubt](/media/window-permissions.en.webp)

RoamKey läuft in der Menüleiste und hat kein Dock-Symbol. Öffnen Sie sein Fenster über den Eintrag in der Menüleiste.

## Schritt 2: RoamKey auf dem Windows-PC installieren

1. Laden Sie die Datei `-setup.exe` von der [Download-Seite](/download/) herunter und führen Sie sie aus. Sie installiert für den aktuellen Benutzer und braucht keine Administratorrechte.
2. Starten Sie RoamKey von der letzten Seite des Installers oder aus dem Startmenü.
3. Beim ersten Start bittet RoamKey einmal um Bestätigung als Administrator, damit es der Windows-Firewall eine Regel hinzufügen kann. Bestätigen Sie sie. Ohne die Regel erreichen sich die beiden Computer möglicherweise nicht.

Das Schließen des Fensters beendet RoamKey nicht. Es bleibt im Infobereich. Windows 11 legt neue Symbole in den Überlaufbereich hinter dem kleinen Pfeil; Sie können das RoamKey-Symbol auf die Taskleiste ziehen.

## Schritt 3: Den Hauptcomputer wählen

Beide Computer zeigen jetzt dasselbe kleine Fenster: den Namen des Computers, seine Adresse im lokalen Netzwerk und eine Schaltfläche **Als Hauptcomputer festlegen**.

Der Hauptcomputer ist der Computer mit Tastatur und Maus. Sowohl der Mac als auch der Windows-PC kann der Hauptcomputer sein. Klicken Sie auf diesem auf **Als Hauptcomputer festlegen**. Sein Fenster wächst und beginnt, nach Computern in der Nähe zu suchen.

## Schritt 4: Den anderen Computer hineinziehen

Der andere Computer erscheint im Fenster des Hauptcomputers als Karte unter **Computer, die aufs Hinzufügen warten**. Sie geben keine Adresse ein. Ziehen Sie die Karte in die Anordnung darüber und lassen Sie sie auf der Seite des Hauptcomputers los, auf der dieser Computer auf Ihrem Schreibtisch steht. Der Hauptcomputer verbindet sich mit ihm und legt seine Kachel dort ab. Von da an verbindet er sich von selbst, und Sie werden nicht mehr gefragt.

![Klick auf „Als Hauptcomputer festlegen“, dann werden die Karten von zwei Computern in die Anordnung gezogen, wo sie zu verbundenen Kacheln werden](/media/setup.en.webp)

Fügen Sie nur Computer hinzu, die Sie kennen. Ein Computer, den Sie hinzufügen, erhält Ihre Tastatur- und Mauseingaben und teilt Zwischenablage und Dateien mit dem Hauptcomputer.

## Schritt 5: Die Seite prüfen

Liegt die Kachel nicht auf der Seite, auf der der andere Computer steht, ziehen Sie sie auf die richtige Seite der Kachel des Hauptcomputers und lassen Sie los. Eine gestrichelte Umrandung zeigt, wo sie landet. Die Änderung wirkt sofort und wird gespeichert.

![Die Kachel eines Computers wird auf der Anordnungsfläche auf eine andere Seite gezogen; eine gestrichelte Umrandung zeigt, wo sie landet](/media/arrange.en.webp)

## Schritt 6: Hinüberwechseln

Schieben Sie den Zeiger über den Bildschirmrand, an dem sich die beiden Kacheln berühren. Er setzt sich auf dem anderen Computer fort, und was Sie jetzt tippen, geht dorthin. Schieben Sie über denselben Rand zurück, um zurückzukehren.

Bleibt der Zeiger einmal auf dem anderen Computer hängen, drücken Sie die Tastenkombination zum Freigeben. Standardmäßig ist es Strg + Umschalt + Alt + Super, und sie bringt Tastatur und Maus zum Hauptcomputer zurück.

## Mac und Windows: was Sie wissen sollten

- **Command und Control.** Ist der Mac der Hauptcomputer, können Sie für den Windows-PC **Command als Control verwenden** aktivieren. Command+C, V, A und Z kommen dann unter Windows als Strg+C, V, A und Z an. Die Control-Taste funktioniert weiterhin als Control. Öffnen Sie auf der Kachel des Windows-PCs das Menü und wählen Sie **Einzelheiten…**, um den Schalter zu finden. Er ist standardmäßig aus.
- **Ein unsichtbarer Zeiger unter Windows.** Ist am Windows-PC keine echte Maus angeschlossen, ist der Zeiger dort unsichtbar, solange ein anderer Computer ihn steuert. Das ist ein bekanntes Problem.
- **Kopieren und Einfügen.** Text, den Sie auf einem Computer kopieren, lässt sich auf dem anderen einfügen, bis zu 100 MiB pro Kopiervorgang. Das Kopieren langer Texte ist neu und wurde unter Windows noch nicht getestet. Siehe [Zwischen Computern kopieren und einfügen](/guides/copy-and-paste-between-computers/).
- **Dateien.** Kopieren Sie Dateien im Finder und fügen Sie sie im Datei-Explorer mit Strg+V ein, oder umgekehrt mit Command+V. Der Mac empfängt sie im Hintergrund, sodass Sie mit etwas anderem weitermachen können. Das Kopieren von Dateien von und zu Windows ist neu und braucht mehr Tests. Siehe [Dateien kopieren](/docs/copying-files/).

## Wenn der andere Computer nicht erscheint

Klicken Sie auf dem Hauptcomputer auf **Suchen**. Wird nichts gefunden, gehen Sie [Computer finden sich nicht oder verbinden sich nicht](/guides/computers-cannot-connect/) durch.

## Mehr als zwei Computer

Dieselben Schritte funktionieren für einen dritten und vierten Computer. Siehe [Drei oder mehr Computer](/guides/three-or-more-computers/).

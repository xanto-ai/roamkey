---
title: Computer so anordnen, wie sie auf Ihrem Schreibtisch stehen
description: Kacheln auf dem Hauptcomputer ziehen und festlegen, welcher Bildschirmrand zu welchem Computer führt. Wie sich Kacheln bewegen, wie der Zeiger wechselt und welche Grenzen gelten.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über das Anordnen von Computern neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Auf dem Hauptcomputer zeigt das Hauptfenster eine Anordnungsfläche mit einer Kachel pro Computer. Ziehen Sie die Kacheln, bis sie dazu passen, wo die Computer auf Ihrem Schreibtisch stehen. Zwei Kacheln mit gemeinsamem Rand sind Nachbarn: Schieben Sie den Zeiger über diesen Rand, und er wechselt zum anderen Computer. Die Anordnung wird automatisch gespeichert.

![Die Kachel eines Computers wird auf der Anordnungsfläche auf eine andere Seite gezogen; eine gestrichelte Umrandung zeigt, wo sie landet](/media/arrange.en.webp)

## Die Kacheln

Die Kachel des Hauptcomputers selbst ist mit **Hauptcomputer** markiert. Jede Kachel zeigt den Namen des Computers über dessen eigenem Desktop-Hintergrund, standardmäßig scharf. Bewegen Sie den Zeiger auf eine Kachel, und der Hintergrund wird innerhalb von etwa 0,2 Sekunden zu Milchglas; bewegen Sie ihn weg, wird er wieder scharf. Die Kachel dieses Computers auf dem ersten Bildschirm und im Fenster eines gesteuerten Computers verhält sich genauso. Eine Kachel ohne Verbindung ist ausgegraut und trägt die Aufschrift „Offline“.

## Wo ein neuer Computer landet

Die Kacheln liegen auf einem Raster gleich großer Zellen, eine pro Computer. Wie viele Computer Sie anordnen können, ist nicht begrenzt.

Ein Computer, den Sie hineinziehen, landet dort, wo Sie seine Karte loslassen. Ein Computer, den Sie mit **Hinzufügen** im Menü seiner Karte hinzufügen, bekommt die freie Zelle, die dem Hauptcomputer am nächsten liegt und an einen Computer auf der Anordnungsfläche grenzt. Nacheinander so hinzugefügte Computer landen daher in der Reihenfolge, in der Sie sie hinzufügen. Die ersten vier landen rechts, dann links, dann unterhalb, dann oberhalb des Hauptcomputers. Spätere füllen die Ecken und den nächsten Ring weiter außen.

![Eine Anordnung wächst von drei Computern in einer Reihe auf fünf und dann auf neun rund um den Hauptcomputer, und der Zeiger besucht sie über die Kanten, die sie gemeinsam haben](/media/grid-nine.webp)

## Eine Kachel verschieben

- Ziehen Sie eine Kachel (auch die des Hauptcomputers) und lassen Sie los. Eine gestrichelte Umrandung zeigt, wo sie landet. Legen Sie sie mitten auf einer anderen Kachel ab, tauschen die beiden die Plätze. Legen Sie sie zwischen zwei Kacheln ab, die neben- oder übereinander liegen, nahe an ihrem gemeinsamen Rand, kommt sie zwischen die beiden: Die Kacheln auf einer Seite rücken eine Zelle nach außen, und die Reihenfolge bleibt erhalten. Legen Sie sie im leeren Raum ab, landet sie an der nächsten Stelle, die an einen anderen Computer grenzt.
- Oder wählen Sie eine Kachel aus und drücken eine Pfeiltaste, oder öffnen Sie das Menü der Kachel und wählen **Nach links bewegen**, **Nach rechts bewegen**, **Nach oben bewegen** oder **Nach unten bewegen**. Die Kachel rückt eine Zelle weiter oder tauscht mit dem Computer in dieser Zelle. Ist diese Zelle nicht nutzbar, kommt die Kachel an die nächste nutzbare Stelle in dieser Richtung. Gibt es keine, sehen Sie „Auf dieser Seite ist kein Platz mehr“.
- Die Computer bleiben immer ein zusammenhängender Block. Würde ein Zug einen Computer allein stehen lassen, wird er wieder an die anderen herangezogen. Die gestrichelte Umrandung zeigt die endgültige Stelle.
- Die neue Anordnung gilt sofort für den Zeiger und wird automatisch gespeichert. Sie bleibt nach einem Neustart gleich und auch dann, wenn ein Computer offline geht und wiederkommt.

![Eine Kachel wird zwischen zwei Computer gezogen, und die Kacheln auf einer Seite machen ihr Platz](/media/window-insert.en.webp)

## Den Zeiger zwischen Computern bewegen

Schieben Sie den Zeiger über den Rand, den zwei Kacheln gemeinsam haben, und er wechselt zum Nachbarn, auf gleicher Höhe oder Breite. Ecken verbinden nicht, und ein Rand ohne Nachbarn hält den Zeiger im Bildschirm.

Der Zeiger kann mehrere Computer hintereinander durchqueren (Hauptcomputer, dann B, dann C) und denselben Weg zurückkehren. Es bleiben stets Tastatur und Maus des Hauptcomputers. Ein Computer mit mehreren Monitoren zählt als eine Kachel; der Zeiger wechselt am äußeren Rand seines gesamten Desktops.

Text aus der Zwischenablage wird unter den üblichen Schaltern auch mit Computern geteilt, die nicht neben dem Hauptcomputer liegen. Das Kopieren und Ziehen von Dateien funktioniert zwischen Macs und Windows-Computern; siehe [Dateien kopieren und ziehen](/docs/copying-files/).

Ist ein Computer auf dem Weg offline, läuft der Zeiger geradlinig über ihn hinweg zum nächsten Computer, der online ist. Ein Computer, der nur über einen Umweg um den Offline-Computer erreichbar wäre, ist vorerst nicht erreichbar. Seine Kachel zeigt „Ein Computer dazwischen ist offline, dieser ist gerade nicht erreichbar“.

![Ein Computer ist offline, und die Kachel dahinter zeigt, dass sie gerade nicht erreichbar ist](/media/window-unreachable.en.webp)

## Das Menü einer Kachel

- **Identifizieren** lässt diesen Computer einige Sekunden lang seinen Namen auf seinem eigenen Bildschirm zeigen. Es wird nur für Computer angeboten, auf denen eine Version mit dieser Funktion läuft.
- **Einzelheiten…** öffnet die **Einstellungen** mit aufgeklappter Zeile dieses Computers.
- **Entfernen** lässt Sie bestätigen und nimmt den Computer dann von der Anordnungsfläche; auf diesem Hauptcomputer gilt er nicht mehr als hinzugefügt. Der Computer kehrt zu seinem Startbildschirm zurück, und die anderen rücken zusammen. Er kommt nicht von selbst wieder: Nach dem nächsten **Suchen** erscheint er erneut unter **Computer, die aufs Hinzufügen warten**, und Sie müssen ihn erneut hinzufügen. Dann wird er neu platziert, nicht in seiner alten Zelle. Der Hauptcomputer lässt sich nicht entfernen, ebenso wenig ein Computer, den Sie per IP-Adresse hinzugefügt haben (löschen Sie diesen in den **Einstellungen**).

![Das geöffnete Menü einer Kachel mit den vier Befehlen zum Verschieben sowie „Identifizieren“, „Einzelheiten“ und „Entfernen“](/media/window-menu.en.webp)

**An Fenstergröße anpassen**, eine Schaltfläche auf der Anordnungsfläche, skaliert die Fläche neu. Bei vielen Kacheln können Sie hineinzoomen und scrollen.

Die Option **Lage** einer Verbindung (in den **Einstellungen** und in der Befehlszeile) funktioniert weiterhin. Sie bedeutet jetzt „die Zelle direkt neben dem Hauptcomputer auf dieser Seite“. Steht dort schon ein Computer, tauschen die beiden.

## Hintergrundbild auf den Kacheln

Eine Kachel kann zwei Dinge zeigen, und sie werden auf verschiedenen Wegen übertragen.

- **Das scharfe Hintergrundbild.** Jeder Computer erzeugt eine verkleinerte Version seines Hintergrundbilds, höchstens 640 Pixel an der längsten Seite. Der Hauptcomputer holt sie über die verschlüsselte Verbindung, und nur von einem Computer, mit dem er in diesem Moment verbunden ist. Sie wird nie in die Ankündigung im lokalen Netzwerk gelegt und nie einem Computer angeboten, der noch aufs Hinzufügen wartet, oder sonst einem Computer. Sie liegt nur im Arbeitsspeicher, nicht auf dem Datenträger und nicht im Protokoll. Die Hintergrunddatei selbst verlässt den Computer nie. Der Hauptcomputer holt sie, wenn ein Computer sich verbindet und wenn sich dessen Farben ändern, und fragt alle 30 Sekunden erneut an; ohne geöffnetes Fenster holt er nichts. Beide Computer brauchen diese Version: Gegenüber einer älteren behält die Kachel die Farbblöcke.
- **Die Farbblöcke.** Jeder Computer berechnet außerdem 40 Farbblöcke (8 in der Breite, 5 in der Höhe; jeder ist die Durchschnittsfarbe seines Teils des Hintergrundbilds) und legt sie in seine Ankündigung im lokalen Netzwerk. Nur diese 40 Farben sind öffentlich. In 40 Blöcken lässt sich weder Text noch ein Gesicht erkennen, aber jedes andere Gerät im selben Netzwerk kann sie sehen.

Bis die scharfe Version angekommen ist, zeigt die Kachel eine unscharfe Version aus den 40 Farbblöcken. Ist gar kein Hintergrundbild verfügbar, bekommt die Kachel eine eigene Farbe, die sich für diesen Computer nie ändert.

Gibt es ein Hintergrundbild in einer hellen und einer dunklen Version, zeigt die Kachel die Version, die auf dem Desktop dieses Computers gilt: die in den Systemeinstellungen festgelegte oder sonst die, die zum hellen oder dunklen Modus gehört. Ein Wechsel des Hintergrundbilds oder des hellen und dunklen Modus erreicht den Hauptcomputer in etwa 20 Sekunden, bei der scharfen Version, falls eine Ankündigung verloren geht, in bis zu etwa 50 Sekunden.

Ein Hintergrundbild lässt sich nicht lesen, wenn es eine einfarbige Fläche, ein Videohintergrund oder in einem von wenigen Dateiformaten ist. Es wird auch nicht gelesen, wenn die Datei an einem Ort liegt, an dem macOS um Erlaubnis fragen würde: externe oder Netzwerkdatenträger, die Ordner Schreibtisch, Dokumente oder Downloads und iCloud. RoamKey liest von dort nicht, damit keine Berechtigungsabfrage erscheint. Die Kachel zeigt ihre eigene Farbe, bis Sie die Datei an einen anderen Ort legen.

Dafür gibt es in der Oberfläche keinen Schalter. Die Umgebungsvariable `ROAMKEY_NO_WALLPAPER`, die für Tests gedacht ist, bewirkt, dass sich ein Computer verhält, als hätte er kein lesbares Hintergrundbild: Er sendet keine der beiden Formen.

## Tippen bei schlechter Verbindung

Solange Sie einen anderen Computer steuern, wird jeder Tastendruck und jeder Klick nummeriert und wiederholt, bis dieser Computer ihn bestätigt. Ein kurzer Aussetzer im Netzwerk verschluckt oder verdoppelt deshalb keine Taste: Was Sie getippt haben, wird der Reihe nach ausgeführt, sobald die Verbindung wieder steht.

- Bleibt die Verbindung länger als 5 Sekunden weg, kommen Maus und Tastatur zum Hauptcomputer zurück. Eine Mitteilung sagt, wie viele Tastendrücke nicht angekommen sind und für welchen Computer, aber nie, welche Tasten. Sie werden später nicht von selbst nachgeholt, weil Sie dann vielleicht schon woanders arbeiten. Sehen Sie nach, was auf jenem Computer steht, und tippen Sie das Fehlende noch einmal.
- Die Tastenkombination, die die Maus zurückholt, funktioniert immer, auch bei unterbrochener Verbindung.
- Beide Computer brauchen eine Version mit dieser Funktion. Mit einer älteren Version auf einer der beiden Seiten verhalten sich die Tasten wie bisher.
- Das wurde zwischen Macs getestet, aber noch nicht auf einem echten Windows- oder Linux-Computer.

## Grenzen

- Das Ziehen von Dateien von einem gesteuerten Computer auf einen anderen gesteuerten Computer wird nicht unterstützt; kopieren und fügen Sie stattdessen ein. Das Ziehen von Dateien vom Hauptcomputer über einen Computer hinweg zu einem weiter entfernten ist nicht überprüft.
- Solange eine Maustaste gedrückt ist, etwa beim Markieren von Text oder Ziehen eines Fensters, wechselt der Zeiger nicht von einem gesteuerten Computer zum nächsten. Er bleibt innerhalb des Bildschirmrands des ersten. Lassen Sie die Taste los und schieben Sie erneut. Eine Dateiziehaktion, die auf dem Hauptcomputer beginnt, ist die Ausnahme.
- Ein Computer mit einer Version aus der Zeit vor der Anordnungsfläche funktioniert wie zuvor. Er lässt sich nur betreten, wenn er direkt neben dem Hauptcomputer steht, und er kann nicht als Durchgang zu einem weiteren Computer dienen. Er hat kein **Identifizieren** und kann die Rolle des Hauptcomputers weder übernehmen noch abgeben.
- Das Anordnen mehrerer Computer wurde unter Linux noch nicht getestet. Die Anordnungsfläche, der Wechsel über mehrere Computer und die Hintergrundkacheln funktionieren dort möglicherweise nicht wie beschrieben.
- Bearbeiten Sie die Tabelle `[arrangement]` in der Konfigurationsdatei nur von Hand, solange RoamKey nicht läuft. Eine Änderung während des Betriebs wird nicht wirksam und beim nächsten Speichern der Anordnung durch RoamKey überschrieben. Siehe [Die Konfigurationsdatei](/docs/configuration/).

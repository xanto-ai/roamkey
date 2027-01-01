---
title: Eine Tastatur und Maus mit drei oder mehr Computern verwenden
description: Wie Sie in RoamKey drei oder mehr Computer in einer Reihe oder einem Raster anordnen, was an einem Rand ohne Nachbarn passiert und wie Sie den Hauptcomputer später wechseln.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t006
product: 0.19.5
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Machen Sie einen Computer zum Hauptcomputer und ziehen Sie jeden der anderen in die Anordnung. Jeder Computer wird zu einer Kachel auf einem Raster, und Sie legen die Kacheln so, dass sie zu Ihrem Schreibtisch passen. Der Zeiger wechselt überall dort, wo zwei Kacheln einen Rand teilen, und er kann mehrere Computer hintereinander durchqueren. Die Anzahl ist nicht begrenzt.

## Die Computer hinzufügen

1. Öffnen Sie RoamKey auf jedem Computer.
2. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**.
3. Die anderen erscheinen als Karten unter **Computer, die aufs Hinzufügen warten**. Ziehen Sie jeden, den Sie kennen, in die Anordnung und lassen Sie ihn dort los, wo er auf Ihrem Schreibtisch steht. Eine gestrichelte Umrandung zeigt, wo er landet; das kann auch zwischen zwei Computern sein.

Wählen Sie **Hinzufügen** im Menü einer Karte, bekommt der Computer die freie Zelle, die dem Hauptcomputer am nächsten liegt. Der erste so hinzugefügte landet rechts vom Hauptcomputer, der zweite links, der dritte darunter und der vierte darüber. Spätere füllen die Ecken, dann den nächsten Ring. Sie können die Anordnung jederzeit ändern.

![Eine Anordnung wächst von drei Computern in einer Reihe auf fünf und dann auf neun rund um den Hauptcomputer, und der Zeiger besucht sie über die Kanten, die sie gemeinsam haben](/media/grid-nine.webp)

## Wie das Raster funktioniert

- Die Anordnungsfläche ist ein Raster gleich großer Zellen, und jeder Computer belegt eine Zelle.
- Ein Computer mit mehreren Monitoren ist eine Kachel. Der Zeiger wechselt am äußeren Rand seines gesamten Desktops.
- Zwei Kacheln mit gemeinsamem Rand sind Nachbarn. Der Zeiger überquert diesen Rand auf entsprechender Höhe oder Breite.
- Ecken verbinden nicht. Der Zeiger erreicht eine Kachel, die diagonal neben einer anderen liegt, nur über Kacheln, die einen Rand teilen.
- Die Computer bleiben immer ein zusammenhängender Block. Würde ein Zug einen Computer allein stehen lassen, wird er wieder an die anderen herangezogen.

## Eine Reihe

Drei Bildschirme nebeneinander sind ein einfaches Beispiel: der Hauptcomputer in der Mitte, ein Computer links, einer rechts.

Der Hauptcomputer muss nicht in der Mitte stehen. Steht er links, dann Computer B, dann Computer C, erreichen Sie C über B: Schieben Sie den Zeiger über den rechten Rand des Hauptcomputers und dann über den rechten Rand von B. Auf demselben Weg kommt er zurück. Wo auch immer der Zeiger ist, es sind weiterhin Tastatur und Maus des Hauptcomputers.

![Die Kachel eines Computers wird auf der Anordnungsfläche auf eine andere Seite gezogen; eine gestrichelte Umrandung zeigt, wo sie landet](/media/arrange.en.webp)

## Ein Raster

Computer können auch oberhalb und unterhalb stehen. Ein Laptop, der unter einem Monitor steht, bekommt die Zelle unter der Kachel dieses Computers.

![Neun Computer in einem Raster auf der Anordnungsfläche: der Hauptcomputer in der Mitte und acht verbundene Computer darum herum](/media/window-nine.en.webp)

## Eine Kachel verschieben

- Ziehen Sie eine Kachel und lassen Sie los. Eine gestrichelte Umrandung zeigt, wo sie landet. Das funktioniert auch für die Kachel des Hauptcomputers.
- Legen Sie eine Kachel mitten auf einer anderen Kachel ab, tauschen die beiden die Plätze.
- Legen Sie eine Kachel zwischen zwei anderen ab, nahe an ihrem gemeinsamen Rand, kommt sie zwischen die beiden. Die Kacheln auf einer Seite machen Platz.
- Oder wählen Sie eine Kachel aus und drücken eine Pfeiltaste, oder öffnen Sie das Menü der Kachel und wählen **Nach links bewegen**, **Nach rechts bewegen**, **Nach oben bewegen** oder **Nach unten bewegen**. Ist in dieser Richtung kein Platz frei, sagt RoamKey „Auf dieser Seite ist kein Platz mehr“.
- Bei vielen Kacheln skaliert **An Fenstergröße anpassen** die Anordnungsfläche neu.

![Eine Kachel wird zwischen zwei Computer gezogen, und die Kacheln auf einer Seite machen ihr Platz](/media/window-insert.en.webp)

Die neue Anordnung wirkt sofort und wird gespeichert. Sie ist nach einem Neustart noch da und auch nachdem ein Computer offline ging und wiederkam.

Jede Kachel zeigt das Hintergrundbild ihres Computers. Wenn Sie trotzdem nicht sicher sind, welcher welcher ist, lässt **Identifizieren** im Menü einer Kachel diesen Computer einige Sekunden lang seinen Namen auf seinem eigenen Bildschirm zeigen.

## Ränder ohne Nachbarn

Ein Rand ohne Kachel daneben verhält sich wie der Rand eines gewöhnlichen Bildschirms: Der Zeiger bleibt dort stehen.

Ist ein Computer in der Mitte offline, läuft der Zeiger geradlinig über ihn hinweg zum nächsten Computer, der online ist. Ein Computer, der nur über einen Umweg um den Offline-Computer erreichbar wäre, ist vorerst nicht erreichbar. Seine Kachel sagt das.

![Ein Computer ist offline, und die Kachel dahinter zeigt, dass sie gerade nicht erreichbar ist](/media/window-unreachable.en.webp)

## Zwischenablage und Dateien mit mehreren Computern

Text aus der Zwischenablage wird mit jedem verbundenen Computer geteilt, auch mit denen, die nicht neben dem Hauptcomputer liegen. Zwischen zwei gesteuerten Computern läuft er über den Hauptcomputer.

Dateien lassen sich zwischen Macs und Windows-Computern auf dieselbe Weise kopieren und einfügen. Das Ziehen von Dateien hat Grenzen:

- Das Ziehen von Dateien von einem gesteuerten Computer auf einen anderen gesteuerten Computer wird nicht unterstützt. Kopieren und fügen Sie sie ein.
- Das Ziehen von Dateien vom Hauptcomputer über einen Computer hinweg zu einem weiter entfernten ist nicht überprüft.

## Weitere Grenzen

- Solange eine Maustaste gedrückt ist, wechselt der Zeiger nicht von einem gesteuerten Computer zum nächsten. Lassen Sie die Taste los und schieben Sie erneut. Eine Dateiziehaktion, die auf dem Hauptcomputer beginnt, ist die Ausnahme.
- Das Anordnen mehrerer Computer wurde unter Linux noch nicht getestet.

## Den Hauptcomputer wechseln

Um mit Tastatur und Maus eines anderen Computers zu arbeiten, klicken Sie in dessen RoamKey-Fenster auf **Selbst Hauptcomputer werden**.

- Die Anordnung bleibt. Alle Computer behalten ihre Positionen zueinander.
- Die anderen Computer folgen dem neuen Hauptcomputer von selbst, und Sie müssen sie nicht erneut hinzufügen. Ein Computer, bei dem **Vor dem Verbinden nachfragen** aktiviert ist, fragt zuerst, und ein Computer, auf dem Sie **Trennen** gedrückt haben, folgt nicht.
- Ist der bisherige Hauptcomputer offline, ist die Schaltfläche deaktiviert. Klicken Sie auf **Trennen**, dann auf **Als Hauptcomputer festlegen**. Das ist ein Neuanfang, und die anderen Computer müssen erneut hinzugefügt werden.

Die Einzelheiten und die Meldungen, die Sie sehen können, stehen unter [Den Hauptcomputer wechseln](/docs/changing-the-host/).

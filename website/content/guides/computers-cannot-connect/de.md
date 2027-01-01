---
title: "Computer finden sich nicht oder verbinden sich nicht: was Sie prüfen sollten"
description: "Was Sie der Reihe nach prüfen, wenn RoamKey einen Computer nicht findet oder sich nicht mit ihm verbindet: die Karte auf dem Hauptcomputer, das Netzwerk, die Firewall, die IP-Adresse."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t002
product: 0.19.5
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Prüfen Sie der Reihe nach: RoamKey ist auf jedem Computer geöffnet, und genau einer davon ist der Hauptcomputer; Sie haben den neuen Computer in die Anordnung gezogen; alle Computer sind im selben lokalen Netzwerk; die Firewall lässt RoamKey auf Port 4252 durch. Wenn das Netzwerk Geräte voneinander abschirmt, fügen Sie den Computer per IP-Adresse hinzu.

![Vier Dinge, die nacheinander zu prüfen sind: RoamKey ist geöffnet, der Computer wurde hinzugefügt, beide sind im selben Netzwerk, und die Firewall lässt RoamKey durch](/media/check-connection.webp)

## Lesen Sie, was das Fenster sagt

Der Text im RoamKey-Fenster verrät meist, welcher Schritt fehlt.

| Was Sie sehen | Was es bedeutet |
| --- | --- |
| „Warten auf einen Hauptcomputer…“ | Noch kein Hauptcomputer hat sich mit diesem Computer verbunden. Oft ist kein Computer der Hauptcomputer, oder dieser Computer kann ihn nicht sehen. Schritte 1 und 3. |
| „Keine anderen Computer gefunden“, auf dem Hauptcomputer | Die Suche hat nichts gefunden. Schritte 1 und 3. |
| „Wartet aufs Hinzufügen“, auf dem Hauptcomputer | Der Computer wurde gefunden. Schritt 2. |
| „Warten auf die Verbindung des Hauptcomputers“ | Oft wartet auf dem Hauptcomputer eine Karte. Schritt 2. |
| Eine graue Kachel mit „Offline“ | Der Computer ist bekannt, aber derzeit nicht erreichbar. Schritte 3 und 4. |
| „Der Hauptcomputer ist offline“ | Der Hauptcomputer wurde beendet, ging in den Ruhezustand oder hat das Netzwerk verlassen. Siehe den letzten Abschnitt. |

## Schritt 1: RoamKey ist geöffnet, und ein Computer ist der Hauptcomputer

1. Öffnen Sie RoamKey auf jedem Computer. Das Schließen des Fensters beendet es nicht: Unter macOS bleibt es in der Menüleiste, unter Windows im Infobereich.
2. Klicken Sie auf dem Computer, an dem Tastatur und Maus angeschlossen sind, auf **Als Hauptcomputer festlegen**.
3. Stellen Sie sicher, dass kein anderer Computer ein Hauptcomputer ist, denn ein Hauptcomputer tritt nie einem anderen Hauptcomputer bei. Klicken Sie auf einem Computer, der versehentlich zum Hauptcomputer wurde, auf **Nicht mehr Hauptcomputer sein**.
4. Klicken Sie auf dem Hauptcomputer auf **Suchen**. Die Suche endet spätestens nach 15 Sekunden und meldet dann, was sie gefunden hat.
5. Verwenden Sie auf allen Computern dieselbe Version von RoamKey.

![Das RoamKey-Fenster, bevor etwas verbunden ist: der Name und die Adresse des Computers und die Schaltfläche „Als Hauptcomputer festlegen“](/media/window-home.en.webp)

## Schritt 2: Den Computer auf dem Hauptcomputer hinzufügen

Der Hauptcomputer verbindet sich nicht von selbst mit einem neuen Computer. Der Computer wartet als Karte unter **Computer, die aufs Hinzufügen warten**. Ziehen Sie die Karte in die Anordnung darüber. Bis dahin ist der Computer nicht verbunden.

![Das Fenster des Hauptcomputers mit einem verbundenen Computer auf der Anordnungsfläche und darunter den Karten von zwei neuen, die aufs Hinzufügen warten](/media/window-allow.en.webp)

- Die Karte löst keine Benachrichtigung aus. Ist das Fenster des Hauptcomputers geschlossen, öffnen Sie es und sehen Sie nach.
- Haben Sie die Karte geschlossen (**Nicht hinzufügen**) oder auf einer Kachel **Entfernen** gewählt, kommt der Computer nicht von selbst zurück. Klicken Sie auf **Suchen**; die Karte kehrt zurück, und Sie können sie hineinziehen.

Auch die andere Seite kann fragen. Ein Computer, der bereits zu einem anderen Hauptcomputer gehört oder bei dem **Vor dem Verbinden nachfragen** aktiviert ist, zeigt eine Frage mit **Verbinden** und **Nicht verbinden**. Beantworten Sie sie auf diesem Computer; bis dahin hat er auf dem Hauptcomputer keine Karte. Ein Computer, auf dem Sie **Trennen** gedrückt haben, wartet, bis Sie auf seinem Startbildschirm auf „Erneut mit“ und den Namen des Hauptcomputers klicken (also „Erneut mit ‚NAME‘ verbinden“). Die Regeln stehen unter [Wer einen Computer steuern darf](/docs/who-may-control/).

## Schritt 3: Alle Computer sind im selben Netzwerk

Die automatische Erkennung funktioniert innerhalb eines lokalen Netzwerks.

- Stellen Sie sicher, dass alle Computer im selben Netzwerk sind.
- Manche Netzwerke schirmen Geräte voneinander ab, zum Beispiel manche Gast-WLANs. Dort kann die Erkennung nicht funktionieren. Gehen Sie zu Schritt 5.
- Die Erkennung nutzt mDNS, eine Form von Multicast. In den **Einstellungen** muss unter Netzwerkerkennung **mDNS-Erkennung** auf jedem Computer aktiviert sein. Blockiert etwas im Netzwerk Multicast, gehen Sie zu Schritt 5.

![Das Fenster des Hauptcomputers, wenn die Suche keinen weiteren Computer gefunden hat, mit Punkten zum Überprüfen und einem Link zum Hinzufügen per IP-Adresse](/media/window-not-found.en.webp)

## Schritt 4: Die Firewall lässt RoamKey durch

RoamKey verwendet für Tastatur und Maus den UDP-Port 4252, es sei denn, Sie haben in den Einstellungen einen anderen Port gewählt. Das Kopieren von Dateien und langen Texten nutzt dieselbe Portnummer über TCP.

- **Windows.** Wenn RoamKey startet und die Windows-Firewall noch keine Regel dafür hat, bittet RoamKey einmal um Bestätigung als Administrator und fügt die Regel hinzu. Haben Sie abgelehnt, fragt es nicht erneut. Öffnen Sie eine Eingabeaufforderung als Administrator und führen Sie `roamkey firewall` aus.
- **Linux.** Führen Sie `sudo roamkey firewall` aus. Bei ufw oder firewalld fügt der Befehl die Regel selbst hinzu; bei nftables oder iptables gibt er den nötigen Befehl nur aus, und Sie führen ihn selbst aus. Er öffnet nur UDP. Geben Sie für lange Texte dieselbe Portnummer auch über TCP selbst frei.
- **Jede andere Firewall.** Stellen Sie sicher, dass der UDP-Port 4252 oder der von Ihnen gewählte Port in ihr offen ist, und für das Kopieren von Dateien und langen Texten dieselbe Portnummer über TCP.

## Schritt 5: Den Computer per IP-Adresse hinzufügen

Findet die Suche einen Computer nicht, können Sie ihn selbst benennen. Jeder Computer zeigt im ersten RoamKey-Fenster seinen Namen und seine Adresse im lokalen Netzwerk.

1. Öffnen Sie auf dem Hauptcomputer die **Einstellungen**. Klicken Sie unter Verbindungen zu anderen Computern auf **Hinzufügen**. Geben Sie den Hostnamen oder die IP-Adresse des anderen Computers ein, zum Beispiel `192.168.1.20` oder `office-pc.local`, und, wenn danach gefragt wird, Port und Seite.
2. Öffnen Sie auf dem anderen Computer die **Einstellungen**. Klicken Sie unter Verbindungen von anderen Computern auf **Autorisieren**. Geben Sie den Fingerabdruck des Zertifikats des Hauptcomputers ein, den dieser in den Einstellungen unter Allgemein anzeigt.

Ein so hinzugefügter Computer erscheint im Fenster des Hauptcomputers wie die anderen. Zwei Dinge sind anders: Er verbindet sich, ohne als Karte zu warten, und der Hauptcomputer prüft nicht, welcher Computer unter dieser Adresse antwortet. Verwenden Sie das nur in einem Netzwerk, dem Sie vertrauen. Mehr dazu steht unter [Computer hinzufügen](/docs/adding-a-computer/).

## Nach dem Ruhezustand, einem Neustart oder einem Netzwerkwechsel

- Ein Computer, den Sie hinzugefügt haben, verbindet sich nach einem Neustart oder Aufwachen von selbst wieder. RoamKey startet im Hintergrund, wenn Sie sich anmelden, es sei denn, Sie haben **Beim Anmelden starten** ausgeschaltet.
- Geht der Hauptcomputer in den Ruhezustand oder wird beendet, zeigen die anderen Computer „Der Hauptcomputer ist offline“ und erholen sich von selbst, wenn er zurückkehrt.
- Ein Computer, der in ein anderes Netzwerk gewechselt ist, verbindet sich von selbst wieder, sobald er zurück im selben lokalen Netzwerk wie der Hauptcomputer ist. In Version 0.19.0 musste RoamKey dafür manchmal neu gestartet werden; das ist inzwischen behoben. Passiert es trotzdem noch, beenden Sie RoamKey auf diesem Computer und öffnen Sie es erneut.

## Wenn die Verbindung beim Tippen abreißt

Ein kurzer Aussetzer verschluckt oder verdoppelt keine Taste: RoamKey wiederholt jeden Tastendruck und jeden Klick, bis der andere Computer ihn bestätigt. Bleibt die Verbindung länger als 5 Sekunden weg, kommen Tastatur und Maus zum Hauptcomputer zurück, und eine Mitteilung sagt, wie viele Tastendrücke nicht angekommen sind. Sehen Sie nach, was auf dem anderen Computer steht, und tippen Sie das Fehlende noch einmal. Beide Computer brauchen eine Version mit dieser Funktion; siehe [Tippen bei schlechter Verbindung](/docs/arranging-computers/#typing-over-a-poor-connection).

## Wenn es trotzdem nicht funktioniert

RoamKey schreibt auf jedem Computer ein Protokoll; wo es liegt, steht unter [Befehlszeile](/docs/command-line/). [Öffnen Sie ein Issue auf GitHub](https://github.com/xanto-ai/roamkey/issues) und nennen Sie, welche Systeme Sie verwenden und was jedes Fenster zeigt.

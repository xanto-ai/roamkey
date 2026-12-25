---
title: "Computer finden sich nicht oder verbinden sich nicht: was Sie prüfen sollten"
description: "Was Sie der Reihe nach prüfen, wenn RoamKey einen Computer nicht findet oder sich nicht mit ihm verbindet: die Abfrage Erlauben, das Netzwerk, die Firewall, Hinzufügen per IP-Adresse."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t002
product: 0.19.0
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Prüfen Sie der Reihe nach: RoamKey ist auf jedem Computer geöffnet, und genau einer davon ist der Hauptcomputer; Sie haben auf dem Hauptcomputer auf **Erlauben** geklickt; alle Computer sind im selben lokalen Netzwerk; die Firewall lässt RoamKey auf Port 4252 durch. Wenn das Netzwerk Geräte voneinander abschirmt, fügen Sie den Computer per IP-Adresse hinzu.

![Vier Dinge, die nacheinander zu prüfen sind: RoamKey ist geöffnet, der Computer ist erlaubt, beide sind im selben Netzwerk, und die Firewall lässt RoamKey durch](/media/check-connection.webp)

## Lesen Sie, was das Fenster sagt

Der Text im RoamKey-Fenster verrät meist, welcher Schritt fehlt.

| Was Sie sehen | Was es bedeutet |
| --- | --- |
| „Warten auf einen Hauptcomputer…“ | Noch kein Hauptcomputer hat sich mit diesem Computer verbunden. Oft ist kein Computer der Hauptcomputer, oder dieser Computer kann ihn nicht sehen. Schritte 1 und 3. |
| „Keine anderen Computer gefunden“, auf dem Hauptcomputer | Die Suche hat nichts gefunden. Schritte 1 und 3. |
| „Wartet auf Ihre Erlaubnis“, auf dem Hauptcomputer | Der Computer wurde gefunden. Schritt 2. |
| „Warten auf die Verbindung des Hauptcomputers“ | Oft wartet auf dem Hauptcomputer eine Abfrage. Schritt 2. |
| Eine graue Kachel mit „Offline“ | Der Computer ist bekannt, aber derzeit nicht erreichbar. Schritte 3 und 4. |
| „Der Hauptcomputer ist offline“ | Der Hauptcomputer wurde beendet, ging in den Ruhezustand oder hat das Netzwerk verlassen. Siehe den letzten Abschnitt. |

## Schritt 1: RoamKey ist geöffnet, und ein Computer ist der Hauptcomputer

1. Öffnen Sie RoamKey auf jedem Computer. Das Schließen des Fensters beendet es nicht: Unter macOS bleibt es in der Menüleiste, unter Windows im Infobereich.
2. Klicken Sie auf dem Computer, an dem Tastatur und Maus angeschlossen sind, auf **Als Hauptcomputer festlegen**.
3. Stellen Sie sicher, dass kein anderer Computer ein Hauptcomputer ist, denn ein Hauptcomputer tritt nie einem anderen Hauptcomputer bei. Klicken Sie auf einem Computer, der versehentlich zum Hauptcomputer wurde, auf **Nicht mehr Hauptcomputer sein**.
4. Klicken Sie auf dem Hauptcomputer auf **Suchen**. Die Suche endet spätestens nach 15 Sekunden und meldet dann, was sie gefunden hat.
5. Verwenden Sie auf allen Computern dieselbe Version von RoamKey.

![Das RoamKey-Fenster, bevor etwas verbunden ist: der Name und die Adresse des Computers und die Schaltfläche „Als Hauptcomputer festlegen“](/media/window-home.en.webp)

## Schritt 2: Auf dem Hauptcomputer auf Erlauben klicken

Der Hauptcomputer verbindet sich nicht von selbst mit einem neuen Computer. Der Computer steht unter **Neue Computer gefunden**, mit einer Schaltfläche **Erlauben** und einer Schaltfläche **Ignorieren**. Bis Sie auf **Erlauben** klicken, ist er nicht verbunden.

![Das Fenster des Hauptcomputers mit einem verbundenen Computer und zwei neuen in der Liste darunter, jeweils mit den Schaltflächen „Ignorieren“ und „Erlauben“](/media/window-allow.en.webp)

- Die Abfrage löst keine Benachrichtigung aus. Ist das Fenster des Hauptcomputers geschlossen, öffnen Sie es und sehen Sie nach.
- Haben Sie auf **Ignorieren** geklickt oder auf einer Kachel **Entfernen** gewählt, kommt der Computer nicht von selbst zurück. Klicken Sie auf **Suchen**; die Abfrage kehrt zurück, und Sie können ihn erlauben.

Auch die andere Seite kann fragen. Ein Computer, der bereits zu einem anderen Hauptcomputer gehört oder bei dem **Vor dem Verbinden nachfragen** aktiviert ist, zeigt eine Frage mit **Verbinden** und **Nicht verbinden**. Beantworten Sie sie auf diesem Computer. Ein Computer, auf dem Sie **Trennen** gedrückt haben, wartet, bis Sie auf seinem Startbildschirm auf „Erneut mit“ und den Namen des Hauptcomputers klicken (also „Erneut mit ‚NAME‘ verbinden“). Die Regeln stehen unter [Wer einen Computer steuern darf](/docs/who-may-control/).

## Schritt 3: Alle Computer sind im selben Netzwerk

Die automatische Erkennung funktioniert innerhalb eines lokalen Netzwerks.

- Stellen Sie sicher, dass alle Computer im selben Netzwerk sind.
- Manche Netzwerke schirmen Geräte voneinander ab, zum Beispiel manche Gast-WLANs. Dort kann die Erkennung nicht funktionieren. Gehen Sie zu Schritt 5.
- Die Erkennung nutzt mDNS, eine Form von Multicast. In den **Einstellungen** muss unter Netzwerkerkennung **mDNS-Erkennung** auf jedem Computer aktiviert sein. Blockiert etwas im Netzwerk Multicast, gehen Sie zu Schritt 5.

![Das Fenster des Hauptcomputers, wenn die Suche keinen weiteren Computer gefunden hat, mit Punkten zum Überprüfen und einem Link zum Hinzufügen per IP-Adresse](/media/window-not-found.en.webp)

## Schritt 4: Die Firewall lässt RoamKey durch

RoamKey verwendet für Tastatur und Maus den UDP-Port 4252, es sei denn, Sie haben in den Einstellungen einen anderen Port gewählt. Das Kopieren von Dateien nutzt dieselbe Portnummer über TCP.

- **Windows.** Wenn RoamKey startet und die Windows-Firewall noch keine Regel dafür hat, bittet RoamKey einmal um Bestätigung als Administrator und fügt die Regel hinzu. Haben Sie abgelehnt, fragt es nicht erneut. Öffnen Sie eine Eingabeaufforderung als Administrator und führen Sie `roamkey firewall` aus.
- **Linux.** Führen Sie `roamkey firewall` aus. Es fügt eine Regel für die erkannte Firewall hinzu.
- **Jede andere Firewall.** Stellen Sie sicher, dass der UDP-Port 4252 oder der von Ihnen gewählte Port in ihr offen ist, und für das Kopieren von Dateien dieselbe Portnummer über TCP.

## Schritt 5: Den Computer per IP-Adresse hinzufügen

Findet die Suche einen Computer nicht, können Sie ihn selbst benennen. Jeder Computer zeigt im ersten RoamKey-Fenster seinen Namen und seine Adresse im lokalen Netzwerk.

1. Öffnen Sie auf dem Hauptcomputer die **Einstellungen**. Klicken Sie unter Verbindungen zu anderen Computern auf **Hinzufügen**. Geben Sie den Hostnamen oder die IP-Adresse des anderen Computers ein, zum Beispiel `192.168.1.20` oder `office-pc.local`, und, wenn danach gefragt wird, Port und Seite.
2. Öffnen Sie auf dem anderen Computer die **Einstellungen**. Klicken Sie unter Verbindungen von anderen Computern auf **Autorisieren**. Geben Sie den Fingerabdruck des Zertifikats des Hauptcomputers ein, den dieser in den Einstellungen unter Allgemein anzeigt.

Ein so hinzugefügter Computer erscheint im Fenster des Hauptcomputers wie die anderen. Zwei Dinge sind anders: Der Hauptcomputer fragt nicht, ob Sie ihn **Erlauben** wollen, und er prüft nicht, welcher Computer unter dieser Adresse antwortet. Verwenden Sie das nur in einem Netzwerk, dem Sie vertrauen. Mehr dazu steht unter [Computer hinzufügen](/docs/adding-a-computer/).

## Nach dem Ruhezustand, einem Neustart oder einem Netzwerkwechsel

- Ein Computer, den Sie erlaubt haben, verbindet sich nach einem Neustart oder Aufwachen von selbst wieder. RoamKey startet im Hintergrund, wenn Sie sich anmelden, es sei denn, Sie haben **Beim Anmelden starten** ausgeschaltet.
- Geht der Hauptcomputer in den Ruhezustand oder wird beendet, zeigen die anderen Computer „Der Hauptcomputer ist offline“ und erholen sich von selbst, wenn er zurückkehrt.
- Eine Ausnahme in der aktuellen Version: Wechselt ein Computer in ein anderes Netzwerk oder kommt aus einem zurück, verbindet er sich möglicherweise nicht von selbst wieder. Beenden Sie RoamKey auf diesem Computer und öffnen Sie es erneut.

## Wenn es trotzdem nicht funktioniert

RoamKey schreibt auf jedem Computer ein Protokoll; wo es liegt, steht unter [Befehlszeile](/docs/command-line/). [Öffnen Sie ein Issue auf GitHub](https://github.com/xanto-ai/roamkey/issues) und nennen Sie, welche Systeme Sie verwenden und was jedes Fenster zeigt.

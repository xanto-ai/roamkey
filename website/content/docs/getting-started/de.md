---
title: RoamKey auf zwei oder mehr Computern einrichten
description: RoamKey auf jedem Computer öffnen, einen davon zum Hauptcomputer machen, die anderen hineinziehen und den Bildschirmrand überqueren. Mit den drei Rollen, die ein Computer haben kann.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über die erste Einrichtung neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Öffnen Sie RoamKey auf jedem Computer. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**. Die anderen Computer erscheinen von selbst, und Sie ziehen jeden, den Sie kennen, in die Anordnung. Schieben Sie dann den Zeiger über den Bildschirmrand, um den nächsten Computer zu steuern. Eine Adresse müssen Sie nicht eingeben.

## Bevor Sie beginnen

Installieren Sie RoamKey auf jedem Computer; siehe [RoamKey installieren](/docs/installation/). Die Computer müssen im selben lokalen Netzwerk sein. Verwenden Sie RoamKey nur in einem Netzwerk, dem Sie vertrauen; die Gründe stehen unter [So verschlüsselt RoamKey die Verbindung](/docs/encryption/).

![Das RoamKey-Fenster, bevor etwas verbunden ist: der Name und die Adresse des Computers und die Schaltfläche „Als Hauptcomputer festlegen“](/media/window-home.en.webp)

## Den Hauptcomputer einrichten und die anderen Computer verbinden

1. Öffnen Sie RoamKey auf jedem Computer. Jeder zeigt dasselbe kleine Fenster: den Namen des Computers, seine Adresse im lokalen Netzwerk, eine Schaltfläche **Als Hauptcomputer festlegen** und den Hinweis „Der Hauptcomputer ist der Computer mit Tastatur und Maus“. Die Statuszeile lautet „Warten auf einen Hauptcomputer…“.
2. Klicken Sie auf dem Computer, an dem Tastatur und Maus angeschlossen sind, auf **Als Hauptcomputer festlegen**. Das Fenster wächst und beginnt mit „Suche nach Computern in der Nähe…“.
3. Die anderen Computer erscheinen nacheinander in diesem Fenster, als Karten in einem Abschnitt **Computer, die aufs Hinzufügen warten** unterhalb der Anordnungsfläche. Der Status auf jeder Karte lautet „Wartet aufs Hinzufügen“. Ein Computer, der noch nie einem Hauptcomputer beigetreten ist, hat auf seiner Seite nichts zu bestätigen, aber der Hauptcomputer verbindet sich noch nicht mit ihm.
4. Ziehen Sie die Karte jedes Computers, den Sie kennen, nach oben in die Anordnung und lassen Sie dort los, wo dieser Computer stehen soll. Der Hauptcomputer verbindet sich mit ihm, legt seine Kachel dort ab und merkt ihn sich. Von da an verbindet er sich von selbst, und Sie werden nicht mehr gefragt. Die Schaltfläche zum Schließen auf einer Karte (**Nicht hinzufügen**) lässt den Computer unverbunden und entfernt die Karte.
5. Ziehen Sie die Kacheln, bis sie dazu passen, wie die Computer auf Ihrem Schreibtisch stehen.
6. Bewegen Sie den Zeiger über den Bildschirmrand, an dem die Kachel eines Computers die Kachel dieses Computers berührt. Tastatur und Maus steuern jetzt jenen Computer. Sie können weitermachen: Eine Kachel dahinter erreichen Sie, indem Sie wiederum den Rand jenes Computers überqueren.

![Klick auf „Als Hauptcomputer festlegen“, dann werden die Karten von zwei Computern in die Anordnung gezogen, wo sie zu verbundenen Kacheln werden](/media/setup.en.webp)

Die Schritte 3 und 4 sind ausführlich unter [Computer hinzufügen](/docs/adding-a-computer/) beschrieben, Schritt 5 unter [Computer anordnen](/docs/arranging-computers/). Ein Computer, der bereits zu einem anderen Hauptcomputer gehört oder der zuerst fragt, verhält sich anders; siehe [Wer einen Computer steuern darf](/docs/who-may-control/).

## Nach der ersten Einrichtung

Das Schließen des Fensters trennt nichts: RoamKey läuft in der Menüleiste oder im Tray weiter.

Ein Computer, der RoamKey später öffnet, während das Fenster des Hauptcomputers zu sehen ist, erscheint von selbst als Karte, die aufs Hinzufügen wartet. Drücken Sie **Suchen**, falls einer übersehen wurde.

Findet die automatische Erkennung einen Computer nicht, zum Beispiel in einem Gast-WLAN, das Geräte voneinander abschirmt, fügen Sie ihn von Hand hinzu. Siehe [Computer per IP-Adresse hinzufügen](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Die drei Rollen

Jeder Computer befindet sich in genau einem von drei Zuständen.

| Rolle | Was Sie sehen | Was sie bedeutet |
| --- | --- | --- |
| Bereitschaft | Der Startbildschirm mit **Als Hauptcomputer festlegen** | Nichts wird geteilt. Der Computer kann von einem Hauptcomputer gefunden werden. |
| Hauptcomputer | Ein größeres Fenster mit der Anordnungsfläche (eine Kachel pro Computer), darunter ein Abschnitt **Computer, die aufs Hinzufügen warten** mit einer Karte für jeden neuen Computer, sowie **Suchen** und **Nicht mehr Hauptcomputer sein** | Tastatur und Maus sind hier angeschlossen. Nur Tastatur und Maus des Hauptcomputers können zu anderen Computern wechseln. Der Hauptcomputer hält zu jedem aktivierten Computer eine Verbindung offen, sodass jede Kachel zeigt, ob sie verbunden ist. Ein Computer, der noch nicht hinzugefügt wurde, ist nicht verbunden. |
| Gesteuert | „Mit dem Hauptcomputer verbunden“, der Name des Hauptcomputers, **Selbst Hauptcomputer werden** und **Trennen** | Ein Hauptcomputer steuert diesen Computer; Tastatur, Maus, Zwischenablage und Dateien werden geteilt. Tastatur und Maus dieses Computers bedienen nur diesen Computer. |

![Das Fenster eines gesteuerten Computers: mit seinem Hauptcomputer verbunden, mit den Schaltflächen „Trennen“ und „Selbst Hauptcomputer werden“](/media/window-member.en.webp)

Wie Sie die Rolle des Hauptcomputers auf einen gesteuerten Computer übertragen, steht unter [Einen anderen Computer zum Hauptcomputer machen](/docs/changing-the-host/).

## Nicht mehr Hauptcomputer sein

**Nicht mehr Hauptcomputer sein** bringt den Hauptcomputer zum Startbildschirm zurück, und die Computer, die er gesteuert hat, gehen in Bereitschaft. Die vom Hauptcomputer angelegten Verbindungen bleiben abgeschaltet in seinen Einstellungen, ebenso die Anordnung. Die Positionen sind noch da, wenn dieser Computer das nächste Mal Hauptcomputer wird.

Verbindungen, die Sie in einer früheren Version von Hand eingerichtet haben, funktionieren weiterhin in beide Richtungen wie zuvor; siehe [Aktualisieren](/docs/installation/#upgrade-to-a-new-version).

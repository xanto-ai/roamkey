---
title: "Computer hinzufügen: hineinziehen, Suchen verwenden oder IP-Adresse eingeben"
description: Wie Sie einen neuen Computer auf dem Hauptcomputer in die Anordnung ziehen oder auslassen, wann Sie Suchen drücken und wie Sie einen Computer, der nicht gefunden wird, per IP-Adresse hinzufügen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über das Hinzufügen eines Computers neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.5
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Ein neuer Computer erscheint auf dem Hauptcomputer als Karte unter **Computer, die aufs Hinzufügen warten**. Ziehen Sie die Karte in die Anordnung, um ihn zu verbinden, oder schließen Sie sie (**Nicht hinzufügen**), um ihn auszulassen. Fehlt ein Computer, drücken Sie **Suchen**, um erneut zu suchen. Findet die Suche ihn nicht, fügen Sie ihn in den **Einstellungen** per IP-Adresse hinzu.

![Klick auf „Als Hauptcomputer festlegen“, dann werden die Karten von zwei Computern in die Anordnung gezogen, wo sie zu verbundenen Kacheln werden](/media/setup.en.webp)

## Einen neuen Computer in die Anordnung ziehen

Ein Computer, der auf diesem Hauptcomputer noch nie hinzugefügt wurde und „Ich gehöre zu dir“ meldet, wird nicht verbunden. Er erscheint als Karte im Abschnitt **Computer, die aufs Hinzufügen warten** im Fenster des Hauptcomputers, unterhalb der Anordnungsfläche. Eine Karte sieht aus wie eine Kachel: Sie zeigt das Hintergrundbild des Computers, unscharf, bis der Computer hinzugefügt ist, seinen Namen, sein System und seine Adresse sowie den Status „Wartet aufs Hinzufügen“. Solange Sie noch keinen Computer hineingezogen haben, zeigt eine kurze Animation, wie es geht.

![Das Fenster des Hauptcomputers mit einem verbundenen Computer auf der Anordnungsfläche und darunter den Karten von zwei neuen, die aufs Hinzufügen warten](/media/window-allow.en.webp)

Ziehen Sie die Karte in die Anordnung und lassen Sie los. Eine gestrichelte Umrandung zeigt, wo der Computer landet; das kann auch zwischen zwei Computern sein. Lassen Sie ihn auf einem Computer los, der schon da ist, kommt er an die nächste freie Stelle und verschiebt sonst nichts. Lassen Sie außerhalb der Anordnung los oder drücken Sie Esc, wird nichts hinzugefügt, und die Karte bleibt.

![Eine Karte wird an eine freie Stelle auf der Anordnungsfläche gezogen; eine gestrichelte Umrandung zeigt, wo der Computer landet](/media/window-drag-card.en.webp)

Der Hauptcomputer verbindet sich sofort mit dem Computer, legt ihn dort ab, wo Sie losgelassen haben, und merkt ihn sich. Der Eintrag ist die Verbindung selbst in der Konfiguration des Hauptcomputers. Startet dieser Computer neu oder ändert er seine Adresse, oder hören Sie auf, Hauptcomputer zu sein, und werden es wieder, verbindet er sich ohne Nachfrage erneut. Zwischenablage und Dateien werden ab der Verbindung nach den üblichen Schaltern geteilt (siehe [Voreinstellungen zum Teilen](/docs/configuration/#sharing-defaults)); Sie müssen den Zeiger nicht erst auf ihn bewegen. Was Sie vor dem Hinzufügen kopiert haben, wird danach nicht gesendet; kopieren Sie es erneut.

Einen Computer hinzuzufügen bedeutet, dass er Ihre Tastatur- und Mauseingaben erhält und die Zwischenablage und Dateien mit diesem Computer teilt. Fügen Sie nur Computer hinzu, die Sie kennen.

## Über das Menü hinzufügen oder auslassen

Das Menü einer Karte öffnet sich mit einem Rechtsklick oder mit der Eingabetaste, wenn die Karte über die Tastatur ausgewählt ist.

- **Hinzufügen** bewirkt dasselbe ohne Ziehen. Der Computer kommt an die automatisch bestimmte Stelle, die unter [Computer anordnen](/docs/arranging-computers/#where-a-new-computer-lands) beschrieben ist.
- **Nicht hinzufügen** verbindet nicht und entfernt die Karte. Dasselbe bewirkt die Schaltfläche zum Schließen, die in der Ecke der Karte erscheint, solange der Zeiger darauf steht. Ein abgelehnter Computer bleibt still, auch wenn er offline geht und wiederkommt oder seine Adresse ändert, bis Sie **Suchen** drücken oder diesen Computer erneut zum Hauptcomputer machen. Die Wahl wird in der Konfiguration gespeichert und gilt daher auch nach einem Neustart von RoamKey.

![Das geöffnete Menü einer Karte mit den Einträgen „Hinzufügen“ und „Nicht hinzufügen“](/media/window-card-menu.en.webp)

Mehrere Computer können gleichzeitig warten, und jeder wird für sich hinzugefügt oder abgelehnt. Für das Hinzufügen und Ablehnen gibt es keine Entsprechung in der Befehlszeile.

## Bevor Sie ihn hinzufügen

Solange Sie ihn nicht hinzugefügt haben, verbindet sich der Hauptcomputer nicht mit dem Computer und gibt ihm keinen Platz in der Anordnung. Er sendet ihm keine Tastatur- und Mauseingaben, keinen Text aus der Zwischenablage und keine Dateihinweise, und er ignoriert jede Änderung der Zwischenablage, die dieser Computer versucht.

Die Karte bleibt, bis Sie handeln; sie läuft nicht ab. Sie verschwindet, wenn der Computer das Netzwerk verlässt (etwa zehn Sekunden nachdem seine Ankündigungen aufhören), und kommt wieder, wenn der Computer noch wartet. Ein Fenster des Hauptcomputers, das nicht zu sehen ist, springt nicht auf und sendet keine Benachrichtigung; die Karte ist da, wenn Sie das Fenster öffnen. Wenn Sie nicht mehr Hauptcomputer sind, werden alle Karten gelöscht. Abgelehnte Computer bleiben bis zum nächsten **Suchen** abgelehnt.

Auf dem Computer, der aufs Hinzufügen wartet und diesem Hauptcomputer bereits beigetreten ist, steht im Fenster „Warten auf die Verbindung des Hauptcomputers“. Darunter steht eine Zeile mit dem Namen des Hauptcomputers zwischen den Anführungszeichen: „Ziehen Sie auf ‚…‘ diesen Computer in die Anordnung“. Derselbe Text erscheint auch, wenn der Hauptcomputer noch keine Verbindung aufgebaut hat. Er bedeutet also nicht immer, dass eine Karte wartet.

![Das Fenster eines Computers, der einem Hauptcomputer beigetreten ist und darauf wartet, dort in die Anordnung gezogen zu werden](/media/window-member-waiting.en.webp)

Ein Computer, der dem Beitritt zu diesem Hauptcomputer noch nicht zugestimmt hat, weil seine eigene Frage dazu noch offen ist, erscheint nicht im Fenster des Hauptcomputers. Seine Karte erscheint, sobald er zustimmt.

## Computer, bei denen nicht nachgefragt wird

Computer, mit denen sich dieser Hauptcomputer in einer Version verbunden hat, die bei neuen Computern noch nicht nachfragte, und Computer, die Sie per IP-Adresse hinzugefügt haben, verbinden sich ohne eine solche Karte. Siehe [So verschlüsselt RoamKey die Verbindung](/docs/encryption/#known-risks).

Dass Sie einen Computer erst hinzufügen müssen, schützt vor Computern, denen der Hauptcomputer nie vertraut hat. Es nimmt kein Vertrauen zurück, das dieser Computer früher gegeben hat. Ein Computer, dem dieser Computer einmal als Hauptcomputer beigetreten ist, bleibt in der Liste der autorisierten Computer dieses Computers (**Einstellungen**, Verbindungen von anderen Computern), bis Sie die Verbindung zu ihm trennen oder einem anderen Hauptcomputer beitreten. Wenn Sie diesen Computer zum Hauptcomputer machen, wird er nicht entfernt; jener ältere Hauptcomputer kann sich also weiterhin verbinden, ohne erneut hinzugefügt zu werden. Entfernen Sie ihn aus dieser Liste, wenn er das nicht mehr können soll.

## Das Hinzufügen rückgängig machen

Wählen Sie **Entfernen** auf der Kachel des Computers oder löschen Sie den Computer in den **Einstellungen** unter Verbindungen zu anderen Computern. Danach wird nach dem nächsten **Suchen** wieder gefragt, oder wenn dieser Computer das nächste Mal Hauptcomputer wird.

## Mit Suchen erneut suchen

**Suchen** sucht erneut und zeigt „Suche nach Computern in der Nähe…“. Die Suche endet nach 15 Sekunden oder früher, wenn neue Computer gefunden wurden und 4 Sekunden lang nichts Neues erschienen ist. Dann meldet sie eines dieser Ergebnisse:

- „N Computer gefunden“ oder „Keine neuen Computer in der Nähe“. Die zweite Meldung erscheint nicht, solange noch Computer aufs Hinzufügen warten, damit sie nie neben deren Karten steht.
- „N neue Computer gefunden; ziehen Sie sie in die Anordnung, um sie hinzuzufügen“, wenn alle neuen Computer aufs Hinzufügen warten, oder „N neue Computer gefunden, M warten aufs Hinzufügen“, wenn nur ein Teil von ihnen wartet. Haben Sie alle hinzugefügt oder abgelehnt, ändert sich die Zeile zu „N Computer gefunden“.

Computer, die schon im Fenster sind, behalten Position und Verbindung. Ein Computer, den Sie aus der Anordnung entfernt oder in den **Einstellungen** gelöscht haben, wird nicht von selbst neu angelegt. Er kommt wieder, wenn Sie das nächste Mal **Suchen** drücken oder den Computer zum Hauptcomputer machen, und muss erneut hinzugefügt werden. **Suchen** bringt auch die Karten abgelehnter Computer zurück.

Eine Karte wird ausgegraut, gleich nachdem Sie sie losgelassen haben. Wurde der Computer nicht hinzugefügt, lässt sich die Karte nach fünf Sekunden wieder verwenden.

## Wenn kein Computer gefunden wird

RoamKey zeigt „Keine anderen Computer gefunden“ mit drei Dingen zum Prüfen:

- Stellen Sie sicher, dass sie im selben Netzwerk sind wie dieser Computer.
- Stellen Sie sicher, dass RoamKey auf ihnen geöffnet ist.
- Sie können auch einen per IP-Adresse hinzufügen.

![Das Fenster des Hauptcomputers, wenn die Suche keinen weiteren Computer gefunden hat, mit Punkten zum Überprüfen und einem Link zum Hinzufügen per IP-Adresse](/media/window-not-found.en.webp)

Prüfen Sie außerdem, ob **mDNS-Erkennung** in den **Einstellungen** (Netzwerkerkennung) auf jedem Computer aktiviert ist und ob nichts Multicast im lokalen Netzwerk blockiert. Auch die Firewall jedes Computers muss RoamKey durchlassen; siehe [Firewall und Ports](/docs/command-line/#firewall-and-ports).

## Computer per IP-Adresse hinzufügen

Das ist der Ausweg, wenn die Suche einen Computer nicht findet. Es ist das manuelle Verfahren früherer Versionen.

1. Öffnen Sie auf dem Hauptcomputer die **Einstellungen** und drücken Sie unter Verbindungen zu anderen Computern auf **Hinzufügen**. Geben Sie den Hostnamen oder die IP-Adresse des anderen Computers ein (und, wenn danach gefragt wird, Port und Seite).
2. Öffnen Sie auf dem anderen Computer die **Einstellungen** und drücken Sie unter Verbindungen von anderen Computern auf **Autorisieren**. Geben Sie den Fingerabdruck des Zertifikats des Hauptcomputers ein, den dieser unter Allgemein anzeigt.

Bei einer so hinzugefügten Verbindung ist kein Fingerabdruck gespeichert, der Hauptcomputer prüft also nicht, welcher Computer antwortet; er verhält sich wie in früheren Versionen. Der Computer erscheint im Fenster des Hauptcomputers wie jeder andere.

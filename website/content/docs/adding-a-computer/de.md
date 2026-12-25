---
title: Computer mit Erlauben, Suchen oder IP-Adresse hinzufügen
description: Wie ein neuer Computer zum Hauptcomputer kommt. Was Erlauben und Ignorieren bewirken, wann Sie Suchen drücken und wie Sie einen Computer per IP-Adresse hinzufügen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über das Hinzufügen eines Computers neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Ein neuer Computer erscheint auf dem Hauptcomputer unter **Neue Computer gefunden**. Klicken Sie auf **Erlauben**, um ihn zu verbinden, oder auf **Ignorieren**, um ihn auszulassen. Fehlt ein Computer, drücken Sie **Suchen**, um erneut zu suchen. Findet die Suche ihn nicht, fügen Sie ihn in den **Einstellungen** per IP-Adresse hinzu.

![Klick auf „Als Hauptcomputer festlegen“, dann auf „Erlauben“ bei zwei gefundenen Computern, die danach als verbundene Kacheln erscheinen](/media/setup.en.webp)

## Neuen Computer erlauben oder ignorieren

Ein Computer, der auf diesem Hauptcomputer noch nie erlaubt wurde und „Ich gehöre zu dir“ meldet, wird nicht verbunden. Er steht im Fenster des Hauptcomputers im Abschnitt **Neue Computer gefunden**. Der Abschnitt erklärt: „Sobald Sie einen Computer erlauben, erhält er Ihre Tastatur- und Mauseingaben und teilt die Zwischenablage und Dateien mit diesem Computer. Erlauben Sie nur Computer, die Sie kennen.“ Jede Zeile zeigt Name und Adresse des Computers und zwei Schaltflächen.

- **Erlauben** verbindet sofort mit dem Computer, legt ihn in der Anordnung ab und merkt ihn sich. Der Eintrag ist die Verbindung selbst in der Konfiguration des Hauptcomputers. Startet dieser Computer neu oder ändert er seine Adresse, oder hören Sie auf, Hauptcomputer zu sein, und werden es wieder, verbindet er sich ohne Nachfrage erneut. Zwischenablage und Dateien werden ab der Verbindung nach den üblichen Schaltern geteilt (siehe [Voreinstellungen zum Teilen](/docs/configuration/#sharing-defaults)); Sie müssen den Zeiger nicht erst auf ihn bewegen. Was Sie vor dem Drücken von **Erlauben** kopiert haben, wird danach nicht gesendet; kopieren Sie es erneut. Wo die Kachel landet, steht unter [Computer anordnen](/docs/arranging-computers/).
- **Ignorieren** verbindet nicht und entfernt die Abfrage. Ein ignorierter Computer bleibt still, auch wenn er offline geht und wiederkommt oder seine Adresse ändert, bis Sie **Suchen** drücken oder diesen Computer erneut zum Hauptcomputer machen. Die Wahl wird in der Konfiguration gespeichert und gilt daher auch nach einem Neustart von RoamKey.

Mehrere Computer können gleichzeitig warten, und jeder wird für sich erlaubt oder ignoriert. Für **Erlauben** und **Ignorieren** gibt es keine Entsprechung in der Befehlszeile.

![Das Fenster des Hauptcomputers mit einem verbundenen Computer und zwei neuen in der Liste darunter, jeweils mit den Schaltflächen „Ignorieren“ und „Erlauben“](/media/window-allow.en.webp)

## Bevor Sie auf Erlauben klicken

Solange Sie **Erlauben** nicht gedrückt haben, verbindet sich der Hauptcomputer nicht mit dem Computer und gibt ihm keinen Platz in der Anordnung. Er sendet ihm keine Tastatur- und Mauseingaben, keinen Text aus der Zwischenablage und keine Dateihinweise, und er ignoriert jede Änderung der Zwischenablage, die dieser Computer versucht.

Die Abfrage bleibt, bis Sie handeln; sie läuft nicht ab. Sie verschwindet, wenn der Computer das Netzwerk verlässt (etwa zehn Sekunden nachdem seine Ankündigungen aufhören), und kommt wieder, wenn der Computer noch wartet. Ein Fenster des Hauptcomputers, das nicht zu sehen ist, springt nicht auf und sendet keine Benachrichtigung; die Abfrage ist da, wenn Sie das Fenster öffnen. Wenn Sie nicht mehr Hauptcomputer sind, werden alle Abfragen gelöscht. Ignorierte Computer bleiben bis zum nächsten **Suchen** ignoriert.

Auf dem Computer, der erlaubt werden soll und diesem Hauptcomputer bereits beigetreten ist, steht im Fenster „Warten auf die Verbindung des Hauptcomputers“. Darunter steht eine Zeile mit dem Namen des Hauptcomputers zwischen den Anführungszeichen: „Falls ‚…‘ eine Rückfrage anzeigt, klicken Sie dort auf ‚Erlauben‘“. Derselbe Text erscheint auch, wenn der Hauptcomputer noch keine Verbindung aufgebaut hat. Er bedeutet also nicht immer, dass eine Abfrage wartet.

![Das Fenster eines Computers, der einen Hauptcomputer gewählt hat und wartet, bis dort auf „Erlauben“ geklickt wird](/media/window-member-waiting.en.webp)

## Computer, bei denen nicht nachgefragt wird

Computer, mit denen sich dieser Hauptcomputer in einer Version vor **Erlauben** verbunden hat, und Computer, die Sie per IP-Adresse hinzugefügt haben, werden nicht abgefragt. Siehe [So verschlüsselt RoamKey die Verbindung](/docs/encryption/#known-risks).

**Erlauben** schützt vor Computern, denen der Hauptcomputer nie vertraut hat. Es nimmt kein Vertrauen zurück, das dieser Computer früher gegeben hat. Ein Computer, dem dieser Computer einmal als Hauptcomputer beigetreten ist, bleibt in der Liste der autorisierten Computer dieses Computers (**Einstellungen**, Verbindungen von anderen Computern), bis Sie die Verbindung zu ihm trennen oder einem anderen Hauptcomputer beitreten. Wenn Sie diesen Computer zum Hauptcomputer machen, wird er nicht entfernt; jener ältere Hauptcomputer kann sich also weiterhin ohne **Erlauben** verbinden. Entfernen Sie ihn aus dieser Liste, wenn er das nicht mehr können soll.

## Eine Erlaubnis zurücknehmen

Wählen Sie **Entfernen** auf der Kachel des Computers oder löschen Sie den Computer in den **Einstellungen** unter Verbindungen zu anderen Computern. Danach wird nach dem nächsten **Suchen** wieder gefragt, oder wenn dieser Computer das nächste Mal Hauptcomputer wird.

## Mit Suchen erneut suchen

**Suchen** sucht erneut und zeigt „Suche nach Computern in der Nähe…“. Die Suche endet nach 15 Sekunden oder früher, wenn neue Computer gefunden wurden und 4 Sekunden lang nichts Neues erschienen ist. Dann meldet sie eines dieser Ergebnisse:

- „N Computer gefunden“ oder „Keine neuen Computer in der Nähe“. Die zweite Meldung erscheint nicht, solange noch Computer auf Ihr **Erlauben** warten, damit sie nie neben deren Abfragen steht.
- „N neue Computer gefunden, warten auf Ihre Erlaubnis“, wenn die neuen Computer auf Ihr **Erlauben** warten, oder „N neue Computer gefunden, M warten auf Ihre Erlaubnis“, wenn nur ein Teil von ihnen wartet. Haben Sie alle erlaubt oder ignoriert, ändert sich die Zeile zu „N Computer gefunden“.

Computer, die schon im Fenster sind, behalten Position und Verbindung. Ein Computer, den Sie aus der Anordnung entfernt oder in den **Einstellungen** gelöscht haben, wird nicht von selbst neu angelegt. Er kommt wieder, wenn Sie das nächste Mal **Suchen** drücken oder den Computer zum Hauptcomputer machen, und muss erneut erlaubt werden. **Suchen** bringt auch die Abfragen für ignorierte Computer zurück.

Wenn nach dem Drücken einer Schaltfläche fünf Sekunden lang nichts passiert, lassen sich die Schaltflächen wieder anklicken, damit Sie die Wahl wiederholen können.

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

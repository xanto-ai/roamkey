---
title: "Verschlüsselung als Standard: was RoamKey schützt und was nicht"
description: RoamKey verschlüsselt jede Verbindung zwischen Ihren Computern. Was das abdeckt, was das automatische Beitreten erlaubt und was nicht, und welche Risiken bleiben.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Beitrags neben dem RoamKey-Logo
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Ein Programm, das eine Tastatur teilt, trägt alles, was Sie tippen, von einem Computer zum anderen, auch Passwörter. RoamKey verschlüsselt diesen gesamten Datenverkehr. Die Verschlüsselung gehört zur einen kostenlosen Edition; sie ist kein Extra und kostet nichts. Dieser Beitrag beschreibt, was geschützt ist, wie Computer einander beitreten und welche Risiken bleiben.

## Was verschlüsselt wird

- **Tastatur- und Mauseingaben** laufen über DTLS. RoamKey verwendet die DTLS-Implementierung von [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Dateien** laufen über TLS. Text aus der Zwischenablage nutzt dieselbe Verbindung wie Tastatur und Maus oder, wenn er lang ist, dieselbe wie Dateien.
- **Das Hintergrundbild auf einer Kachel.** Der Hauptcomputer holt eine verkleinerte Kopie des Hintergrundbilds jedes Computers über die verschlüsselte Verbindung, und nur von einem Computer, mit dem er verbunden ist.

Jeder Computer hat sein eigenes Zertifikat, und der Fingerabdruck des Zertifikats ist die Art, wie Computer einander erkennen.

Ein Computer, der einem Hauptcomputer automatisch beigetreten ist, ist genauso geschützt wie einer, den Sie von Hand eingerichtet haben. Das Beitreten entscheidet nur, welcher Fingerabdruck in die Liste der autorisierten Computer geschrieben wird. Die Verschlüsselung ist dieselbe.

![Tastenanschläge und Inhalte der Zwischenablage laufen zwischen dem Hauptcomputer und den anderen Computern über verschlüsselte Verbindungen innerhalb des lokalen Netzwerks; keine Leitung führt zur Cloud außerhalb](/media/local-only.webp)

## Was in Ihrem Netzwerk öffentlich ist

Bevor sich zwei Computer verbinden, müssen sie einander finden. Jeder Computer kündigt sich im lokalen Netzwerk an, und diese Ankündigungen sind öffentlich und nicht authentifiziert. Jedes Gerät im selben Netzwerk kann sie sehen, und jedes Gerät kann eine senden.

Eine Ankündigung enthält Name und Adressen des Computers, sein System und seine Rolle, den Fingerabdruck seines Zertifikats und 40 Durchschnittsfarben seines Hintergrundbilds, die der Hauptcomputer für eine unscharfe Kachel nutzt. In 40 Farbblöcken lässt sich weder Text noch ein Gesicht erkennen, aber andere Geräte im Netzwerk können sie sehen.

## Was das automatische Beitreten erlaubt

RoamKey richtet sich ohne eingetippte Adressen ein. Zwei Regeln begrenzen, was das erlaubt.

**Der Hauptcomputer verbindet sich nicht von selbst mit einem neuen Computer.** Ein Computer, der ankündigt, dass er zu Ihrem Hauptcomputer gehört, wird nur als Karte unter **Computer, die aufs Hinzufügen warten** angezeigt. Bis Sie ihn in die Anordnung ziehen, verbindet sich der Hauptcomputer nicht mit ihm, sendet ihm keine Tastatur- und Mauseingaben, keinen Text aus der Zwischenablage und keine Dateihinweise und lässt ihn die Zwischenablage des Hauptcomputers nicht ändern.

![Das Fenster des Hauptcomputers mit einem verbundenen Computer auf der Anordnungsfläche und darunter den Karten von zwei neuen, die aufs Hinzufügen warten](/media/window-allow.en.webp)

**Ein gesteuerter Computer tritt nur in einem Fall von selbst bei.** Er ist noch nie einem Hauptcomputer beigetreten und hat seit dem Start von RoamKey genau einen Hauptcomputer gesehen. In jedem anderen Fall fragt er Sie oder tut nichts. Ein Computer, der bereits zu einem Hauptcomputer gehört, lässt nie einen anderen Hauptcomputer ohne Ihre Antwort auf diesem Computer steuern. Ein Wechsel des Hauptcomputers wird gesondert behandelt: Der bisherige Hauptcomputer kündigt ihn über seine verschlüsselte Verbindung an, nur an Computer, die zu ihm gehören, und ein gesteuerter Computer folgt nur einem neuen Hauptcomputer, der in der von ihm gespeicherten Anordnung steht.

Verbindet sich der Hauptcomputer mit einem Computer, der ihm beigetreten ist, prüft er, ob der Fingerabdruck des Zertifikats der ist, den der Computer angekündigt hat. Ist er es nicht, schließt der Hauptcomputer die Verbindung, die Kachel zeigt Offline, und eine Warnung wird ins Protokoll geschrieben.

## Wovor es nicht schützt

- **Den falschen Computer hinzufügen.** Name und Adresse auf der Karte lassen sich fälschen. Der Fingerabdruck lässt sich nicht fälschen, aber die Karte zeigt ihn nicht. Sobald Sie ihn hinzugefügt haben, erhält dieser Computer Ihre Tastatur- und Mauseingaben und teilt Zwischenablage und Dateien sofort, und er kann Ihren Zeiger auf sich festhalten, bis Sie die Tastenkombination zum Freigeben drücken oder zurückschieben.
- **Ein falscher Hauptcomputer, der zuerst erscheint.** Ein Computer, der noch nie einem Hauptcomputer beigetreten ist, tritt dem einzigen Hauptcomputer bei, den er sieht. Erscheint der Hauptcomputer eines Angreifers vor Ihrem oder wird verhindert, dass Ihrer erscheint, tritt der Computer dem Hauptcomputer des Angreifers bei. Sieht er zwei oder mehr Hauptcomputer, fragt er stattdessen, aber das schützt nur, wenn Sie die Frage bemerken.
- **Störungen in einem nicht vertrauenswürdigen Netzwerk.** Ein Gerät kann einen Computer offline erscheinen lassen oder den Abschnitt **Computer, die aufs Hinzufügen warten** mit Karten füllen. Das ist ein Dienstausfall, keine Kontrolle. Die Prüfungen in RoamKey verringern den Schaden; sie machen ein solches Netzwerk nicht sicher.
- **Per IP-Adresse hinzugefügte Computer.** Eine solche Verbindung hat keinen gespeicherten Fingerabdruck, der Hauptcomputer prüft also nicht, welcher Computer antwortet, und er verbindet sich, ohne darauf zu warten, dass Sie den Computer hinzufügen.
- **Timing-Angriffe.** Gegen Timing-Seitenkanalangriffe gibt es derzeit keine Gegenmaßnahmen.

## Was Sie tun können

- Verwenden Sie RoamKey nur in einem Netzwerk, dem Sie vertrauen.
- Fügen Sie nur Computer hinzu, die Sie kennen. Sind Sie nicht sicher, schließen Sie die Karte (**Nicht hinzufügen**).
- Aktivieren Sie auf einem Computer, der nie von selbst einem Hauptcomputer beitreten soll, in den Einstellungen unter Verbindungen von anderen Computern **Vor dem Verbinden nachfragen**. Bei jedem neuen Hauptcomputer wird dann zuerst gefragt.
- Haben Sie einen Computer versehentlich hinzugefügt, löschen Sie ihn in den Einstellungen unter Verbindungen zu anderen Computern. Das Löschen ist nicht dauerhaft: Kündigt dieses Gerät weiterhin an, dass es zu Ihnen gehört, erscheint es erneut unter **Computer, die aufs Hinzufügen warten**, wenn Sie **Suchen** drücken oder diesen Computer erneut zum Hauptcomputer machen, und muss erneut hinzugefügt werden. Ein Neustart bringt es nicht zurück. Auf einem gesteuerten Computer schließt das Entfernen eines Hauptcomputers aus der Liste der autorisierten Computer dessen Verbindung sofort.

Die vollständigen Regeln stehen in der Dokumentation: [Verschlüsselung](/docs/encryption/) und [Wer einen Computer steuern darf](/docs/who-may-control/). Kurze Antworten auf häufige Fragen stehen in den [FAQ](/faq/).

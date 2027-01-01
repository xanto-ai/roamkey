---
title: Einen anderen Computer zum Hauptcomputer machen, ohne die Anordnung zu verlieren
description: Mit Selbst Hauptcomputer werden auf einem gesteuerten Computer geben Sie die Rolle des Hauptcomputers weiter. Was die anderen Computer tun und was bei einem Offline-Hauptcomputer zu tun ist.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über den Wechsel des Hauptcomputers neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.5
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Klicken Sie auf einem gesteuerten Computer auf **Selbst Hauptcomputer werden**. Dieser Computer wird zum Hauptcomputer, und der bisherige Hauptcomputer wird zu einem gesteuerten Computer. Die Anordnung bleibt gleich: Alle Computer behalten ihre relative Lage. Die anderen Computer folgen dem neuen Hauptcomputer von selbst.

![Ein gesteuerter Computer wird mit einem Klick zum Hauptcomputer und zeigt dieselbe Anordnung](/media/handover.en.webp)

## Was die anderen Computer tun

Der bisherige Hauptcomputer informiert die anderen Computer über seine verschlüsselten Verbindungen, und zwar nur Computer, die zu ihm gehören. Sie verbinden sich ohne Nachfrage mit dem neuen Hauptcomputer, unter zwei Bedingungen: Der neue Hauptcomputer steht in der Anordnung, die sie gespeichert haben, und Sie haben auf ihnen nicht **Trennen** gedrückt.

- Ein Computer, auf dem **Vor dem Verbinden nachfragen** aktiviert ist, fragt stattdessen: „Der Hauptcomputer hat die Rolle an ‚…‘ übergeben. Mit diesem verbinden?“, mit dem Namen des neuen Hauptcomputers zwischen den Anführungszeichen.
- Ein Computer, der zu diesem Zeitpunkt offline war, folgt, wenn er zurückkommt.

![Die Frage auf einem gesteuerten Computer, nachdem sein Hauptcomputer die Rolle an einen anderen übergeben hat, mit den Schaltflächen „Nicht verbinden“ und „Verbinden“](/media/window-handed-over.en.webp)

## Welche Computer als erlaubt gelten

Die Computer, die schon in der Anordnung waren, gelten auf dem neuen Hauptcomputer als erlaubt. Sie zeigen nicht „Wartet aufs Hinzufügen“, verbinden sich sofort und nehmen ihre alten Zellen ein.

Computer, die nach der Übergabe erscheinen, warten wie üblich aufs Hinzufügen, und Sie ziehen sie hinein. Siehe [Computer hinzufügen](/docs/adding-a-computer/).

## Wenn der bisherige Hauptcomputer offline ist

Ist der bisherige Hauptcomputer offline, ist die Schaltfläche deaktiviert und trägt die Aufschrift „Der Hauptcomputer ist offline. Trennen Sie zuerst die Verbindung und machen Sie dann diesen Computer zum Hauptcomputer“.

1. Drücken Sie **Trennen**.
2. Drücken Sie **Als Hauptcomputer festlegen**.

![Das Fenster eines gesteuerten Computers, dessen Hauptcomputer offline ist](/media/window-host-offline.en.webp)

Das ist keine Übergabe, daher müssen die anderen Computer auf dem neuen Hauptcomputer erneut hinzugefügt werden.

## Weitere Meldungen

- „Übernahme nicht möglich: Der Hauptcomputer hat nicht geantwortet“
- „Übernahme nicht möglich: Der Hauptcomputer hat abgelehnt“
- „Der Hauptcomputer verwendet eine ältere Version von RoamKey, die keine Übergabe unterstützt“
- „Der Hauptcomputer übergibt gerade an einen anderen Computer“

## Grenzen

Ein Computer mit einer Version aus der Zeit vor der Anordnungsfläche kann die Rolle des Hauptcomputers weder übernehmen noch abgeben. Die übrigen Grenzen der Anordnung stehen unter [Computer anordnen](/docs/arranging-computers/#limits).

Was ein gesteuerter Computer tut, wenn ohne Übergabe ein anderer Hauptcomputer erscheint, steht unter [Wer einen Computer steuern darf](/docs/who-may-control/).

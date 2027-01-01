---
title: Wer einen Computer steuern darf und wann er zuerst fragt
description: Wann ein Computer von selbst einem Hauptcomputer beitritt, wann er zuerst fragt, was Trennen bewirkt und was passiert, wenn der Hauptcomputer offline geht oder wechselt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über das Beitreten zu einem Hauptcomputer neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.5
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Ein Computer tritt nur in einer Situation von selbst einem Hauptcomputer bei: Er ist noch nie einem Hauptcomputer beigetreten, sieht genau einen und hat seit dem Start von RoamKey keinen anderen gesehen. In jeder anderen Situation fragt er Sie oder tut nichts. Ein Computer, der schon einmal einem Hauptcomputer beigetreten ist, akzeptiert nur diesen.

![Das Fenster eines gesteuerten Computers: mit seinem Hauptcomputer verbunden, mit den Schaltflächen „Trennen“ und „Selbst Hauptcomputer werden“](/media/window-member.en.webp)

## Was in welcher Situation passiert

Die Tabelle beschreibt den Computer, der gesteuert würde. In den Meldungen steht NAME für den Namen des Hauptcomputers.

| Situation | Was passiert |
| --- | --- |
| Er ist noch nie einem Hauptcomputer beigetreten, sieht genau einen und hat seit dem Start von RoamKey keinen anderen gesehen | Er tritt diesem Hauptcomputer automatisch bei, nachdem er etwa 3 Sekunden beobachtet hat, falls im selben Moment ein anderer Hauptcomputer erscheint. |
| Er ist noch nie einem Hauptcomputer beigetreten, sieht genau einen, hat aber seit dem Start von RoamKey zwei oder mehr gesehen | Er tritt nicht von selbst bei. Er fragt, so wie bei einem neuen Hauptcomputer, wenn **Vor dem Verbinden nachfragen** aktiviert ist: „NAME möchte diesen Computer steuern. Stattdessen mit ihm verbinden?“ mit **Verbinden** und **Nicht verbinden**. |
| Er ist noch nie einem Hauptcomputer beigetreten und sieht mehrere | Er listet sie auf („In der Nähe gibt es mehrere Hauptcomputer. Wählen Sie einen aus“) und wartet, bis Sie mit **Verbinden** einen auswählen. Lehnen Sie einen ab, werden die übrigen trotzdem nicht automatisch verbunden. |
| Er ist schon einmal einem Hauptcomputer beigetreten | Er akzeptiert nur diesen Hauptcomputer. Kommt der Hauptcomputer zurück, wird die Verbindung von selbst fortgesetzt. |
| Ein anderer Hauptcomputer erscheint | Er tritt nicht bei. Er fragt: „NAME möchte diesen Computer steuern. Stattdessen mit ihm verbinden?“ mit **Verbinden** und **Nicht verbinden**. Wenn Sie beitreten, verliert der bisherige Hauptcomputer sofort den Zugriff. **Nicht verbinden** wird bis zum Neustart von RoamKey gemerkt. |
| **Vor dem Verbinden nachfragen** ist aktiviert | Bei jedem neuen Hauptcomputer wird zuerst gefragt. Hauptcomputer, zu denen er schon gehört, verbinden sich ohne Nachfrage erneut. |
| Sie haben **Trennen** gedrückt | Der Hauptcomputer verliert sofort den Zugriff, und der Computer kehrt zum Startbildschirm zurück. Er verbindet sich nie von selbst erneut: Ist dieser Hauptcomputer im Netzwerk, bietet der Startbildschirm „Erneut mit NAME verbinden“, und nur ein Klick darauf stellt die Verbindung wieder her. Auch ein Klick auf **Als Hauptcomputer festlegen** auf diesem Computer beendet den getrennten Zustand. |

![Die Frage, die ein Computer stellt, bevor er sich mit einem Hauptcomputer verbindet, zu dem er nicht gehört, mit den Schaltflächen „Nicht verbinden“ und „Verbinden“](/media/window-stranger-host.en.webp)

## Vor dem Verbinden nachfragen

Der Schalter **Vor dem Verbinden nachfragen** befindet sich in den **Einstellungen** in der Gruppe Verbindungen von anderen Computern. Aktivieren Sie ihn, wenn ein Computer nie ohne Ihre Antwort einem neuen Hauptcomputer beitreten soll. Solange Sie nicht geantwortet haben, erscheint der Computer nicht im Fenster dieses Hauptcomputers.

![Der Schalter „Vor dem Verbinden nachfragen“ im Fenster „Einstellungen“, eingeschaltet](/media/window-ask-before.en.webp)

Die Aufzeichnung der Hauptcomputer, die ein Computer gesehen hat, wird nur gehalten, solange RoamKey läuft. Der Grund steht unter [So verschlüsselt RoamKey die Verbindung](/docs/encryption/#how-a-computer-decides-to-join).

## Wenn der Hauptcomputer offline geht oder nicht mehr Hauptcomputer ist

Verschwindet der Hauptcomputer aus dem Netzwerk, weil er beendet wurde oder in den Ruhezustand ging, bleibt der gesteuerte Computer auf seinem Bildschirm und zeigt „Der Hauptcomputer ist offline“. Er erholt sich von selbst, wenn der Hauptcomputer zurückkehrt.

Hört der Hauptcomputer auf, Hauptcomputer zu sein, kehrt der Computer zum Startbildschirm zurück, erinnert sich aber an ihn und tritt ihm wieder bei, wenn er erneut Hauptcomputer wird.

## Zwei Hauptcomputer gleichzeitig

Ein Computer, der selbst Hauptcomputer ist, tritt nie einem anderen Hauptcomputer bei. Werden zwei Computer etwa gleichzeitig zu Hauptcomputern gemacht, bleiben beide Hauptcomputer, und die anderen fragen Sie, welchen Sie wählen.

![Das Fenster eines Computers, der zwei Hauptcomputer in der Nähe sieht und fragt, mit welchem er sich verbinden soll](/media/window-choose-host.en.webp)

Wie Sie die Rolle des Hauptcomputers absichtlich von einem Computer auf einen anderen übertragen, steht unter [Einen anderen Computer zum Hauptcomputer machen](/docs/changing-the-host/). Wie der Hauptcomputer einen Computer behandelt, der sich ankündigt, steht unter [Computer hinzufügen](/docs/adding-a-computer/).

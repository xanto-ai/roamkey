---
title: Was ist eine Software-KVM, und wie unterscheidet sie sich von einem KVM-Switch?
description: Eine Software-KVM teilt eine Tastatur und Maus zwischen Computern über das lokale Netzwerk. Wie sie sich von einem Hardware-KVM-Switch unterscheidet und was sie nicht kann.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Eine Software-KVM ist ein Programm, mit dem eine Tastatur und Maus über das lokale Netzwerk auf mehreren Computern funktionieren. Jeder Computer behält seinen eigenen Bildschirm, und der Zeiger wechselt am Bildschirmrand zum nächsten. Ein Hardware-KVM-Switch ist eine Box mit Kabeln, die Tastatur, Maus und Monitor gemeinsam umschaltet.

## Was die Buchstaben bedeuten

KVM steht für Keyboard, Video und Mouse (Tastatur, Bild und Maus). Ein Hardware-KVM-Switch ist meist eine Box auf dem Schreibtisch. Eine Tastatur, eine Maus und ein Monitor sind daran angeschlossen, und Kabel führen von der Box zu jedem Computer. Eine Taste an der Box oder eine Tastenkombination wählt den Computer, mit dem alle drei in diesem Moment verbunden sind. Die Computer wissen nichts voneinander, und meist muss auf ihnen kein Programm installiert werden.

![Beim KVM-Switch holt ein Tastendruck den anderen Computer auf den gemeinsamen Bildschirm; bei einem Software-KVM behalten beide Computer ihren eigenen Bildschirm, und der Zeiger überquert die Kante zwischen ihnen](/media/switch-box.webp)

Eine Software-KVM leiht sich den Namen, behandelt aber nur zwei der drei Buchstaben. Sie teilt Tastatur und Maus. Das Videosignal transportiert sie nicht.

## Wie eine Software-KVM funktioniert

RoamKey ist eine Software-KVM und dient hier als Beispiel.

1. RoamKey ist auf jedem Computer installiert und geöffnet.
2. Ein Computer ist der Hauptcomputer: der, an dem Tastatur und Maus angeschlossen sind.
3. Der Hauptcomputer liest, was Sie tippen und wie Sie die Maus bewegen. Solange der Zeiger auf einem anderen Computer ist, sendet der Hauptcomputer diese Eingaben über das lokale Netzwerk an diesen Computer, und RoamKey dort gibt sie wieder.
4. Sie sagen dem Hauptcomputer, wo die Computer auf Ihrem Schreibtisch stehen, indem Sie in seinem Fenster Kacheln anordnen. Wo zwei Kacheln einen Rand teilen, wechselt der Zeiger von einem Bildschirm zum anderen.

![Ein Zeiger verlässt den mittleren Mac, betritt rechts den Windows-Computer, wo Text getippt wird, und wandert dann weiter bis zum MacBook links, alles mit einer Tastatur und Maus](/media/hero.en.webp)

Es wird nichts umgeschaltet. Alle Bildschirme bleiben an, und die Tastatur folgt dem Zeiger. Die Schritte stehen unter [Erste Schritte](/docs/getting-started/).

## Die Unterschiede im Vergleich

| | Hardware-KVM-Switch | Software-KVM wie RoamKey |
| --- | --- | --- |
| Was Sie brauchen | Eine Box und ein Kabelsatz für jeden Computer | Das Programm auf jedem Computer und ein lokales Netzwerk |
| Bildschirme | Meist zeigt ein Monitor jeweils einen Computer | Jeder Computer hat seinen eigenen Bildschirm, und alle sind gleichzeitig sichtbar |
| Computer wechseln | Eine Taste oder Tastenkombination drücken | Den Zeiger über den Bildschirmrand bewegen |
| Text und Dateien | Werden meist nicht zwischen den Computern weitergegeben | Text aus der Zwischenablage wird geteilt; Dateien lassen sich zwischen macOS und Windows kopieren |
| Bevor das System gestartet ist | Funktioniert meist, weil der Computer eine gewöhnliche Tastatur sieht | Funktioniert nicht, weil das Programm noch nicht läuft |
| Netzwerk | Meist nicht nötig | Alle Computer müssen im selben lokalen Netzwerk sein |

## Was eine Software-KVM nicht kann

- **Sie schaltet kein Video um.** Jeder Computer braucht seinen eigenen Bildschirm. Wollen Sie einen Monitor für zwei Computer, muss ein Hardware-Switch oder die Eingangstaste des Monitors diesen Teil übernehmen.
- **Jeder Computer muss laufen.** RoamKey startet, wenn Sie sich am Computer anmelden. Während ein Computer startet, in seinem Firmware-Setup oder bevor sich nach einem Neustart jemand angemeldet hat, läuft RoamKey dort nicht. Für diese Momente brauchen Sie eine Tastatur, die an diesen Computer angeschlossen ist.
- **Sie braucht das Netzwerk.** Die Computer müssen im selben lokalen Netzwerk sein. RoamKey funktioniert nicht über das Internet, und es gibt keinen Server dazwischen. Wie flott sich der Zeiger anfühlt, hängt von Ihrem Netzwerk ab.
- **Sie hängt vom Hauptcomputer ab.** Wird der Hauptcomputer beendet oder geht in den Ruhezustand, zeigen die anderen Computer **Der Hauptcomputer ist offline** und erholen sich von selbst, wenn er zurückkehrt. Tastatur und Maus jedes Computers funktionieren weiterhin an diesem Computer.
- **Sie unterstützt einige Systeme, nicht alle.** RoamKey läuft unter macOS, Windows und Linux, mit Einschränkungen unter Linux. Die Tabelle steht unter [Betriebssystem-Unterstützung](/docs/os-support/). Ein Hardware-Switch hängt meist nicht davon ab, welches System ein Computer ausführt.

## Was eine Software-KVM hinzufügt

Weil die Computer miteinander sprechen, kann eine Software-KVM Dinge, die eine Box mit Kabeln meist nicht kann.

- Text, den Sie auf einem Computer kopieren, lässt sich auf einem anderen einfügen. In RoamKey ist das reiner Text, bis 100 MiB pro Kopiervorgang. Siehe [Zwischenablage-Synchronisierung](/docs/clipboard-sync/).
- Dateien und Ordner lassen sich auf einem Computer kopieren und auf einem anderen einfügen. In RoamKey funktioniert das unter macOS und Windows; Linux unterstützt es noch nicht. Siehe [Dateien kopieren](/docs/copying-files/).
- Die Anordnung folgt Ihrem Schreibtisch: beliebig viele Computer, auf jeder Seite. Siehe [Computer anordnen](/docs/arranging-computers/).
- RoamKey ist kostenlos und Open Source, und die Verbindung zwischen den Computern ist verschlüsselt.

## Was passt

Wählen Sie einen Hardware-KVM-Switch, wenn sich die Computer einen Monitor teilen, wenn Sie die Tastatur brauchen, bevor das System gestartet ist, oder wenn die Computer nicht im selben Netzwerk sein oder keine zusätzlichen Programme haben dürfen.

Wählen Sie eine Software-KVM, wenn jeder Computer seinen eigenen Bildschirm hat, zum Beispiel ein Desktop-Computer neben einem Laptop, und Sie eine Tastatur und Maus, eine gemeinsame Zwischenablage und keine zusätzlichen Kabel wollen.

## Nächste Schritte

- [Laden Sie RoamKey herunter](/download/) und folgen Sie [Erste Schritte](/docs/getting-started/).
- Für einen Mac und einen Windows-Computer siehe [die Schritt-für-Schritt-Anleitung](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Es gibt mehrere Software-KVMs. [Die Übersicht](/compare/software-kvm-overview/) stellt sie nebeneinander, mit einer Quelle für jede Tatsache.

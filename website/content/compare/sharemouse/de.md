---
title: RoamKey und ShareMouse im Vergleich
description: ShareMouse ist kommerzielle Software für Windows und macOS mit einer kostenlosen Edition für den privaten Gebrauch. Wie sich die Editionen mit RoamKey vergleichen, mit Quellen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse ist kommerzielle Software für Windows und macOS, die in den Editionen Free, Standard und Professional erhältlich ist[^shop][^dl]. RoamKey ist kostenlose Open-Source-Software für macOS, Windows und Linux mit nur einer Edition. ShareMouse ist für Menschen unter Windows und macOS, die eine reichhaltigere Zwischenablage, Monitorfunktionen und eine Einrichtung ohne Hauptcomputer wollen und dafür eine kostenpflichtige Edition in Kauf nehmen. RoamKey ist für Menschen, die ein kostenloses Programm mit immer aktiver Verschlüsselung wollen, auch bei der Arbeit und unter Linux.

![RoamKey: Drei Computer mit drei Tastaturen und drei Mäusen; zwei der Sets verlassen den Schreibtisch, und eines reicht für alle drei Computer](/media/one-desk.webp)

## Im direkten Vergleich

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. Keine kostenpflichtige Stufe und keine Begrenzung der Computeranzahl. | Kommerzielle Software in drei Editionen: Free, Standard und Professional. Die kostenpflichtigen Editionen sind eine Einmalzahlung für eine lebenslang gültige Lizenz, die 12 Monate Wartung enthält; es gibt keine Rückerstattungsregelung[^shop]. Preise von Standard und Professional: Nicht überprüft. Die Edition Free ist für den privaten Gebrauch[^home]. Anzahl der Computer: Free 2, Standard 2, Professional bis zu 9[^shop]. Mit dem Download lassen sich alle Funktionen 30 Minuten lang testen und nach einem Neustart weitere 30[^dl]. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut, für Wayland-Desktops; unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Nicht mit Linux kompatibel, ohne derzeitige Pläne dafür; kein iPhone, iPad oder Android[^faq]. |
| Konto oder besondere Hardware | Kein Konto und kein Lizenzschlüssel. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind. | Ob ein Konto nötig ist: Nicht überprüft; die Seiten, die wir gelesen haben, erwähnen keines. Die kostenpflichtigen Editionen brauchen bei der Aktivierung der Lizenz kurz eine Internetverbindung. ShareMouse ist für das lokale Netzwerk gedacht und lässt sich nicht über das Internet verwenden[^faq]. |
| Zwischenablage und Dateien | Reiner Text, bis 4 KiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | In den kostenpflichtigen Editionen enthält die Zwischenablage "formatted text, bitmaps, files and folders containing multiple files"[^features]. Dateien und Ordner lassen sich per Drag and Drop ziehen[^drag], auch zwischen Mac und Windows[^shop]. Die Zwischenablage wird übertragen, wenn Sie auf dem Zielcomputer ein eigenes Einfüge-Tastenkürzel drücken, nicht im Moment des Kopierens[^clip]. Die Edition Free hat kein Teilen der Zwischenablage und kein Drag and Drop von Dateien[^shop]. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. | Die Verschlüsselung gehört zum optionalen Passwortschutz[^features]. Das Setzen eines Passworts schaltet die AES-128-Verschlüsselung (CBC-Modus) der Netzwerkdaten ein: Tastatureingaben, Mauskoordinaten, Zwischenablage-Übertragung und Dateiübertragung[^net]. Der Passwortschutz ist nur in Standard und Professional enthalten[^shop]. |
| Einrichtung | RoamKey auf jedem Computer öffnen und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; bei jedem auf **Erlauben** klicken, dann die Kacheln so ziehen, dass sie zu Ihrem Schreibtisch passen. | Standardmäßig fügt ShareMouse jede andere ShareMouse-Installation im lokalen Netzwerk automatisch zur Einrichtung hinzu[^net]. Es beschreibt sich selbst als "Zero configuration" und ermittelt die Monitorpositionen selbst. Es gibt keinen festen Hauptcomputer: Jeder Computer kann die anderen steuern[^features]. Monitore von Hand anordnen: Nicht überprüft. |
| Wartung | Version 0.19.0, veröffentlicht am 2026-12-22, ist die erste öffentliche Version. RoamKey aktualisiert sich nicht selbst. | Die Download-Seite zeigt Version 7.0.33 für Windows und für Mac, beide veröffentlicht am 12/15/2026[^dl]. |

## Wann ShareMouse die bessere Wahl ist

- **Sie wollen formatierten Text, Bilder und Ordner in der Zwischenablage.** Die kostenpflichtigen Editionen von ShareMouse tragen formatierten Text, Bitmaps, Dateien und Ordner[^features]. RoamKey synchronisiert reinen Text und Dateien, keine Bilder oder formatierten Text.
- **Sie wollen von jeder Tastatur aus steuern.** ShareMouse hat keinen festen Hauptcomputer, jeder Computer kann also die anderen steuern[^features]. In RoamKey wechseln nur Tastatur und Maus des Hauptcomputers zu anderen Computern; ein anderer Computer übernimmt mit **Selbst Hauptcomputer werden**.
- **Sie wollen, dass es sich selbst einrichtet.** ShareMouse fügt andere Installationen im lokalen Netzwerk von selbst hinzu[^net] und ermittelt die Monitorpositionen[^features].
- **Sie brauchen seine Monitorfunktionen.** Die Editionstabelle nennt in der Edition Professional das Teilen eines Monitors zwischen mehreren Computern, das gemeinsame Sperren der Computer und Starten ihrer Bildschirmschoner und das Senden von CTRL-ALT-DEL an einen entfernten Windows-Computer[^shop].
- **Ihr Mac läuft mit macOS 14.** ShareMouse nennt macOS 14-15 und 26-27[^dl]. Der RoamKey-Installer braucht macOS 15 oder neuer auf Apple Silicon.
- **Sie wollen eine portable Edition.** Die ShareMouse-Download-Seite bietet eine Portable Edition für Windows und für Mac an[^dl].

## Wann RoamKey die bessere Wahl ist

- **Sie verwenden es bei der Arbeit.** RoamKey hat eine Lizenz für alle. Die Edition Free von ShareMouse ist für private Nutzer[^home]; eine kostenpflichtige Edition ist nötig bei insgesamt mehr als zwei Bildschirmen, in einem Unternehmen oder einer Organisation, wenn eine kostenpflichtige Funktion genutzt wird oder wenn Sie mit der Arbeit Einkommen erzielen[^freeware].
- **Sie wollen in jedem Fall Verschlüsselung.** RoamKey verschlüsselt Tastatur- und Mauseingaben immer mit DTLS und Dateien mit TLS. Bei ShareMouse beginnt die Verschlüsselung, wenn ein Passwort gesetzt wird[^net], und der Passwortschutz gehört zu den kostenpflichtigen Editionen[^shop].
- **Auf dem Schreibtisch steht ein Linux-Computer.** RoamKey wird unter Linux aus dem Quellcode gebaut und unterstützt Wayland-Desktops. ShareMouse ist nicht mit Linux kompatibel[^faq].
- **Sie haben viele Computer.** RoamKey begrenzt die Computeranzahl nicht. ShareMouse Professional erlaubt bis zu 9, die anderen beiden Editionen 2[^shop].
- **Sie wollen den Quellcode lesen.** RoamKey ist freie Software unter der Lizenz GPL-3.0-or-later, und sein Code ist öffentlich.

RoamKey hat eigene Grenzen: Text aus der Zwischenablage ist auf 4 KiB pro Kopiervorgang begrenzt, und das Kopieren von Dateien von und zu Windows ist neu.

## So wechseln Sie

RoamKey hat einen Hauptcomputer, entscheiden Sie also zuerst, welcher Computer Tastatur und Maus hat.

1. Installieren Sie RoamKey auf jedem Computer von der [Download-Seite](/download/).
2. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**.
3. Klicken Sie bei jedem Computer, den Sie kennen, auf **Erlauben**. Ein neuer Computer bekommt vor diesem Klick nichts.
4. Ziehen Sie die Kacheln, bis sie zu Ihrem Schreibtisch passen.

Um später von einer anderen Tastatur aus zu arbeiten, klicken Sie dort auf **Selbst Hauptcomputer werden**; die Anordnung bleibt gleich. Siehe [Den Hauptcomputer wechseln](/docs/changing-the-host/) und [Zwischenablage-Synchronisierung](/docs/clipboard-sync/). Die anderen Programme stehen in der [Übersicht](/compare/software-kvm-overview/).

![RoamKey: Das Fenster eines gesteuerten Computers: mit seinem Hauptcomputer verbunden, mit den Schaltflächen „Trennen“ und „Selbst Hauptcomputer werden“](/media/window-member.en.webp)

[^home]: ShareMouse-Website, Startseite, <https://www.sharemouse.com/>.
[^shop]: ShareMouse-Website, Shop-Seite mit der Editionstabelle, <https://www.sharemouse.com/shop/>.
[^freeware]: ShareMouse-Website, Bedingungen der Edition Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: ShareMouse-Website, Download-Seite, <https://www.sharemouse.com/download/>.
[^faq]: ShareMouse-Website, häufig gestellte Fragen, <https://www.sharemouse.com/faq/>.
[^features]: ShareMouse-Website, Funktionen, <https://www.sharemouse.com/features/>.
[^clip]: ShareMouse-Website, Teilen der Zwischenablage, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: ShareMouse-Dokumentation, Drag and Drop, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: ShareMouse-Dokumentation, Netzwerkeinstellungen, <https://www.sharemouse.com/doc/settings/network/>.

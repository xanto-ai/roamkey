---
title: "Mouse Without Borders und ein Mac: wie RoamKey abschneidet"
description: Mouse Without Borders ist Teil von PowerToys, dessen Anforderungen nur Windows nennen. Wie es sich mit RoamKey unter macOS, Windows und Linux vergleicht, mit Quellen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders ist ein Werkzeug in Microsoft PowerToys, einer Sammlung kostenloser Open-Source-Hilfsprogramme von Microsoft[^pt]. Es steuert bis zu vier Computer mit einer Tastatur und Maus[^mwb], und die Systemanforderungen von PowerToys nennen nur Windows[^ptinstall]. RoamKey läuft unter macOS, Windows und Linux. Läuft auf jedem Computer am Schreibtisch Windows und sind es vier oder weniger, passt Mouse Without Borders gut[^mwb]. RoamKey ist für Schreibtische, auf denen auch ein Mac oder ein Linux-Computer steht oder die mehr als vier Computer haben.

![RoamKey: Der Zeiger wechselt von einem Mac zu einem Windows-Computer, dort wird mit derselben Tastatur Text getippt, und der Zeiger geht zurück](/media/mac-windows.webp)

## Im direkten Vergleich

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. | Kostenlos und Open Source, als Teil von Microsoft PowerToys[^pt]. PowerToys steht unter der MIT License[^ptlicense]. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut, für Wayland-Desktops; unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | Windows 11 oder Windows 10 Version 2004 (20H1, Build 19041) oder neuer, auf einem x64- oder ARM64-Prozessor. Die Anforderungen nennen nur Windows; die Seite erwähnt weder macOS noch Linux[^ptinstall]. |
| Konto oder besondere Hardware | Kein Konto. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind. Keine Begrenzung der Computeranzahl. | Ob ein Konto nötig ist: Nicht überprüft; die Seite erwähnt keines. Zwei Computer werden mit einem Sicherheitsschlüssel verbunden: Er wird auf einem Computer erzeugt und auf dem anderen eingegeben, zusammen mit dem Namen des ersten Computers. Bis zu vier Computer[^mwb]. |
| Zwischenablage und Dateien | Reiner Text, bis 100 MiB pro Kopiervorgang. Dateien und Ordner beliebiger Größe auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Die Zwischenablage wird geteilt, und Dateien werden zwischen den Rechnern übertragen. Dateien werden über die Zwischenablage kopiert, mit einer Grenze von 100 MB. Kopieren und Einfügen funktioniert mit einer einzelnen Datei, ebenso Drag and Drop, das mit Netzwerkdateien nicht funktioniert. Ordner und mehrere Dateien müssen zuerst in eine ZIP-Datei gelegt werden[^mwb]. Bilder über die Zwischenablage: Nicht überprüft. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. | Nicht überprüft. Die Dokumentation beschreibt einen Sicherheitsschlüssel und sagt nicht, ob die Verbindung verschlüsselt ist[^mwb]. |
| Einrichtung | RoamKey auf jedem Computer öffnen und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; jeden davon in die Anordnung ziehen, an die Stelle, an der er auf Ihrem Schreibtisch steht. | In den PowerToys-Einstellungen. Sie geben den Namen des anderen Computers und den Sicherheitsschlüssel von Hand ein und ziehen dann die Gerätesymbole in Reihenfolge; die Anordnung ist eine Reihe oder ein Raster von 2 mal 2. Es lässt sich als Dienst installieren, sodass es auch den Sperrbildschirm und Programme mit erhöhten Rechten steuert; Microsoft warnt, dass dies zusätzliches Sicherheitsrisiko mit sich bringt[^mwb]. Automatische Erkennung: Nicht überprüft. |
| Wartung | Version 0.19.2, veröffentlicht am 2026-12-25. Die erste öffentliche Version war 0.19.0 vom 2026-12-22. RoamKey aktualisiert sich nicht selbst. | Die neueste Version von PowerToys ist "Release v0.103.3551", veröffentlicht am 2026-12-22[^ptlatest]. Das Repository ist nicht archiviert, und der letzte Push ist vom 2026-12-24[^ptrepo]. Die Dokumentationsseite wurde zuletzt am 2026-06-13 aktualisiert[^mwb]. |

## Wann Mouse Without Borders die bessere Wahl ist

- **Auf jedem Computer läuft Windows.** Mouse Without Borders stammt von Microsoft, kostet nichts und ist Teil von PowerToys[^pt].
- **Sie wollen auf allen Computern gleichzeitig tippen.** Ein Tastenkürzel sendet dieselbe Eingabe an jeden Computer, und ein anderes sperrt alle[^mwb].
- **Sie brauchen den Sperrbildschirm oder Programme mit erhöhten Rechten.** Als Dienst installiert, steuert Mouse Without Borders den Sperrbildschirm und Programme, die mit erhöhten Rechten laufen[^mwb].
- **Sie haben einen Windows-PC mit ARM64-Prozessor.** PowerToys nennt x64 und ARM64[^ptinstall]. Der RoamKey-Installer für Windows ist ein x64-Build.
- **Sie bleiben bei höchstens vier Computern und jeweils einer Datei.** Innerhalb dieser Grenzen sind die Zwischenablage und einzelne Dateien bis 100 MB abgedeckt[^mwb].

## Wann RoamKey die bessere Wahl ist

- **Auf dem Schreibtisch steht ein Mac oder ein Linux-Computer.** RoamKey hat Installer für macOS und Windows und wird unter Linux aus dem Quellcode gebaut. Eine Tastatur und Maus funktionieren dann über alle drei Systeme hinweg. Die Anleitung [Eine Tastatur und Maus zwischen Mac und Windows teilen](/guides/share-keyboard-and-mouse-between-mac-and-windows/) zeigt die Einrichtung.
- **Sie haben mehr als vier Computer.** RoamKey begrenzt die Computeranzahl nicht. Sie ordnen sie auf einer Anordnungsfläche an, auf jeder Seite, und der Zeiger kann mehrere hintereinander durchqueren.
- **Sie kopieren Ordner oder viele Dateien.** Zwischen macOS und Windows kopiert RoamKey eine Datei oder viele und ganze Ordner beliebiger Größe; sie werden gesendet, wenn Sie einfügen. Unter Windows ist das neu und braucht mehr Tests. Siehe [Dateien kopieren](/docs/copying-files/).
- **Sie wollen wissen, dass die Verbindung verschlüsselt ist.** RoamKey verschlüsselt Tastatur- und Mauseingaben immer mit DTLS und Dateien mit TLS, und jeder Computer hat sein eigenes Zertifikat.
- **Sie wollen keine Namen und Schlüssel eintippen.** Der Hauptcomputer findet die anderen Computer im lokalen Netzwerk von selbst, und ein neuer Computer bekommt nichts, bis Sie ihn in die Anordnung ziehen.

RoamKey hat eigene Grenzen: Bilder und formatierter Text werden nicht synchronisiert, und das Kopieren von Dateien von und zu Windows ist neu.

## So wechseln Sie

Läuft auf jedem Computer Windows und tut die jetzige Einrichtung, was Sie brauchen, besteht kein Grund zu wechseln. Kommt ein Mac an den Schreibtisch, kommt RoamKey auf jeden Computer, auch auf die Windows-PCs.

1. Laden Sie die Installer von der [Download-Seite](/download/) herunter. Der Windows-Installer braucht keine Administratorrechte. Hat die Windows-Firewall beim ersten Start noch keine Regel für RoamKey, bittet RoamKey einmal um Bestätigung als Administrator und fügt eine hinzu.
2. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** und ziehen Sie dann jeden der anderen in die Anordnung. Auf einem Mac bittet macOS zuerst darum, „Bedienungshilfen“ und „Eingabeüberwachung“ zu erlauben.

![RoamKey: Das Fenster des Hauptcomputers mit einem verbundenen Computer auf der Anordnungsfläche und darunter den Karten von zwei neuen, die aufs Hinzufügen warten](/media/window-allow.en.webp)

[Erste Schritte](/docs/getting-started/) hat jeden Schritt, und die [Übersicht](/compare/software-kvm-overview/) listet die anderen Programme auf.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, PowerToys installieren, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys-Repository, Lizenzdatei, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub-Schnittstelle, neueste Version von PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: GitHub-Schnittstelle, PowerToys-Repository, <https://api.github.com/repos/microsoft/PowerToys>.

---
title: RoamKey und Lan Mouse im Vergleich
description: RoamKey ist eine veränderte Version von Mousehop, einem Fork von Lan Mouse. Was beide Programme gemeinsam haben, wo sie sich unterscheiden und welches zu welchem Schreibtisch passt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey und Lan Mouse haben dieselben Wurzeln: RoamKey ist eine veränderte Version von Mousehop, das selbst ein Fork von lan-mouse ist[^roamkey]. RoamKey steht mit keinem der beiden Projekte in Verbindung, wird von keinem unterstützt und kann sich nicht mit ihnen verbinden. Der Hauptunterschied ist, was obendrauf hinzugekommen ist. RoamKey findet Computer von selbst, ordnet beliebig viele auf einer Anordnungsfläche an und synchronisiert Text aus der Zwischenablage und Dateien; Lan Mouse hat Pakete in mehreren Linux-Distributionen und unterstützt die Zwischenablage noch nicht[^lmreadme]. Lan Mouse ist für Menschen, die das ursprüngliche Projekt wollen, vor allem unter Linux. RoamKey ist für gemischte Schreibtische aus Macs und Windows-PCs, die auch Kopieren und Einfügen brauchen.

## Was beide gemeinsam haben

Beide sind freie Software unter der GPL, Version 3[^lmlicense]. Beide verschlüsseln Tastatur- und Mauseingaben mit DTLS, und die Lan-Mouse-README enthält denselben Hinweis wie die RoamKey-Anleitung: Gegen Timing-Seitenkanalangriffe gibt es derzeit keine Gegenmaßnahmen[^lmreadme]. Beide nennen dieselben Linux-Desktops, und bei beiden kann ein Linux-Computer unter X11 nur auf der empfangenden Seite stehen[^lmreadme]. Beide haben eine Befehlszeilenschnittstelle und einen Hintergrundmodus[^lmreadme].

## Im direkten Vergleich

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. | Kostenlos und Open Source. Die Lizenzdatei ist die GNU GPL Version 3[^lmlicense], und `Cargo.toml` gibt `GPL-3.0-or-later` an[^lmcargo]. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut: GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und die meisten wlroots-basierten Compositoren. Unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | GNOME >= 45; KDE Plasma >= 6.1; die meisten wlroots-basierten Compositoren, darunter Sway (>= 1.8), Hyprland und Wayfire; Windows; macOS. X11 hat nur Eingabewiedergabe, kann also nur auf der empfangenden Seite stehen. Die README sagt, dass die macOS-App nicht von Apple notarisiert ist. Sie nennt außerdem eine Proof-of-Concept-App für Android und iOS eines anderen Autors, die als Fernbedienung verwendet werden kann[^lmreadme]. Niedrigste Windows- und macOS-Versionen: Nicht überprüft. |
| Konto oder besondere Hardware | Kein Konto. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind. | Ob ein Konto nötig ist: Nicht überprüft. Eine Verbindung wird eingerichtet, indem der Fingerabdruck des Zertifikats des anderen Computers mit **Authorize** in der Oberfläche autorisiert wird[^lmreadme]. |
| Zwischenablage und Dateien | Reiner Text, bis 4 KiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Die Zwischenablage wird noch nicht unterstützt: „Clipboard support“ ist ein offener Punkt der Roadmap in der README[^lmreadme]. Dateiübertragung: Nicht überprüft; die README erwähnt sie nicht. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. | Der gesamte Netzwerkverkehr ist verschlüsselt, mit der DTLS-Implementierung von WebRTC.rs[^lmreadme]. |
| Einrichtung | Auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; bei jedem auf **Erlauben** klicken. Die Kacheln auf jede Seite ziehen, beliebig viele. Das Hinzufügen eines Computers per IP-Adresse ist der Ausweg. | In der Oberfläche auf **Add** klicken und den Hostnamen des anderen Computers eingeben; der empfangende Computer autorisiert den Fingerabdruck. Eine Konfigurationsdatei, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, kennt die Positionen left, right, top und bottom. Es gibt eine Befehlszeilenschnittstelle und einen Hintergrundmodus, `lan-mouse daemon`. Der UDP-Port 4242 oder der von Ihnen gewählte Port muss in der Firewall offen sein[^lmreadme]. Automatische Erkennung: Nicht überprüft. |
| Wartung | Version 0.19.0, veröffentlicht am 2026-12-22, ist die erste öffentliche Version. | Am 2026-12-24 um 15:23 UTC war die neueste Version auf GitHub v0.11.0, veröffentlicht am 2026-06-12[^lmlatest]; die davor, v0.10.0, ist vom 2024-11-07[^lmreleases]. Das Repository hat außerdem einen Tag v0.12.0[^lmtags], auf einem Commit vom 2026-12-24, 12:48 UTC, mit der Nachricht „chore: Release“[^lmcommits], und crates.io zeigte 0.12.0 als neueste stabile Version[^lmcrates]. Zu diesem Zeitpunkt enthielt die Liste der Versionen auf GitHub v0.12.0 nicht[^lmreleases]. Das Repository ist nicht archiviert, und der letzte Push ist vom 2026-12-24[^lmrepo]. |

## Wann Lan Mouse die bessere Wahl ist

- **Sie wollen ein Paket für Linux.** Lan Mouse ist im offiziellen Arch-Repository, in nixpkgs und im Terra-Repository für Fedora, und unter Windows lässt es sich mit winget installieren[^lmreadme]. RoamKey hat noch kein Linux-Paket und wird aus dem Quellcode gebaut.
- **Linux ist Ihr Hauptsystem.** Lan Mouse deckt viele Linux-Desktops ab, insbesondere wlroots-basierte Compositoren wie Sway und Hyprland, und seine README beschreibt einen systemd-Dienst[^lmreadme]. RoamKey nennt dieselben Desktops, aber seine neueren Teile haben dort Grenzen: Das Kopieren von Dateien wird unter Linux noch nicht unterstützt, und das Anordnen mehrerer Computer wurde unter Linux nicht getestet.
- **Sie wollen das ursprüngliche Projekt.** Lan Mouse ist der Ort, an dem dieser Code begann, und sein Repository hat einen neuen Tag, v0.12.0, auf einem Commit vom Tag unserer Prüfung[^lmtags][^lmcommits]. RoamKey gibt es dank dieser Arbeit.
- **Sie brauchen keine gemeinsame Zwischenablage.** Wenn Sie nur den Zeiger bewegen und tippen wollen, leistet Lan Mouse das, mit Verschlüsselung für den gesamten Verkehr[^lmreadme].

## Wann RoamKey die bessere Wahl ist

- **Sie wollen Kopieren und Einfügen zwischen Computern.** RoamKey synchronisiert Text aus der Zwischenablage, bis 4 KiB pro Kopiervorgang, und kopiert Dateien und Ordner zwischen macOS und Windows. In Lan Mouse ist die Unterstützung der Zwischenablage weiterhin ein offener Punkt der Roadmap[^lmreadme].
- **Sie wollen keine Hostnamen eintippen.** In RoamKey findet der Hauptcomputer die anderen Computer im lokalen Netzwerk von selbst, und ein neuer Computer bekommt nichts, bis Sie auf **Erlauben** klicken.
- **Sie wollen die Computer frei platzieren.** RoamKey hat eine Anordnungsfläche, auf der Sie Kacheln auf jede Seite ziehen, und der Zeiger kann mehrere Computer hintereinander durchqueren. Die Lan-Mouse-Konfigurationsdatei hat vier Positionen: left, right, top und bottom[^lmreadme].
- **Sie verwenden einen Mac.** Die RoamKey-App für macOS ist mit einer Developer ID signiert und von Apple notarisiert. Die Lan-Mouse-README sagt, dass ihre macOS-App nicht notarisiert ist[^lmreadme].
- **Sie wollen die Oberfläche in Ihrer Sprache.** RoamKey gibt es in 18 Sprachen, und es wechselt ohne Neustart zwischen ihnen.

## So wechseln Sie

RoamKey kann sich nicht mit lan-mouse verbinden, daher wechseln alle Computer gleichzeitig[^roamkey].

1. Installieren Sie RoamKey auf allen Computern: Die [Download-Seite](/download/) hat die Installer, und [Aus dem Quellcode bauen](/docs/building-from-source/) behandelt Linux.
2. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**, dann bei jedem der anderen auf **Erlauben**; siehe [Erste Schritte](/docs/getting-started/).

RoamKey verwendet einen eigenen Port, standardmäßig 4252: UDP für Eingaben und dieselbe Nummer über TCP für Dateien. Prüfen Sie die Firewall-Regel, falls Sie eine von Hand angelegt haben. [RoamKey unter Linux](/guides/roamkey-on-linux/) behandelt Linux ausführlicher, und die [Übersicht](/compare/software-kvm-overview/) hat die anderen Programme.

[^roamkey]: RoamKey-README für Version 0.19.0, Abschnitt „Credits and license“, <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Lan-Mouse-Repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan-Mouse-Repository, Lizenzdatei, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Lan-Mouse-Repository, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: GitHub-Schnittstelle, neueste Version von Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: GitHub-Schnittstelle, Versionen von Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: GitHub-Schnittstelle, Tags von Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: GitHub-Schnittstelle, Commits von Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: crates.io-Schnittstelle, das Crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: GitHub-Schnittstelle, Lan-Mouse-Repository, <https://api.github.com/repos/feschber/lan-mouse>.

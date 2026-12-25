---
title: "Software-KVM-Programme im Vergleich: RoamKey und neun weitere"
description: Eine Tabelle für RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control und ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Übersicht neben dem RoamKey-Logo
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Diese Seite behandelt zehn Wege, eine Tastatur und Maus auf mehreren Computern funktionieren zu lassen. Sie unterscheiden sich darin, auf welchen Systemen sie laufen, was sie kosten und wie sie eingerichtet werden. Die Tabelle stellt sie nebeneinander, und der Abschnitt danach sagt, welches zu welchem Schreibtisch passt. Jede Aussage über ein anderes Programm als RoamKey hat eine Quelle in den Fußnoten, gelesen am 2026-12-24. Wo eine Seite des Anbieters eine Frage nicht beantwortet hat, steht in der Tabelle „Nicht überprüft“.

![RoamKey: Drei Computer mit drei Tastaturen und drei Mäusen; zwei der Sets verlassen den Schreibtisch, und eines reicht für alle drei Computer](/media/one-desk.webp)

## Alle Programme in einer Tabelle

Jeder Name führt zu einer Seite mit dem vollständigen Vergleich.

| Programm | Preis und Lizenz | Betriebssysteme | Konto oder besondere Hardware | Zwischenablage und Dateien | Verschlüsselung | Einrichtung | Wartung |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Kostenlos; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; unter X11 nur gesteuert) | Kein Konto | Text bis 100 MiB pro Kopiervorgang; Dateien auf macOS und Windows; keine Bilder | Immer aktiv | Automatisch gefunden, dann an seinen Platz gezogen | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Kostenpflichtig, nach Produkt und Stufe; Synergy 3 ab $49 bis $69, einmalig bezahlt, in US-Dollar, wie am 2026-12-24 angezeigt; am 2026-12-25 wurde einigen Besuchern außerdem ein Abonnement für $5 im Monat angeboten[^spurchase] | Windows, macOS, Linux[^sfeatures] | Persönliche Lizenz, die beim ersten Start des Programms aktiviert wird[^spurchase]; keine Aktivierung bei Synergy 4 Dragon während des Early Access[^sfeatures] | Text und Bilder; Dateiübertragung nur in Synergy 4 Dragon Plus und Max[^sfeatures] | TLS hängt von der Stufe ab; nicht in Synergy 1 Basic und Synergy 3 Lite[^sfeatures] | Automatische Erkennung in Synergy 3 und Synergy 4 Dragon; eine IP-Adresse in Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Kostenlos; GPL-2.0 mit einer OpenSSL-Ausnahme[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Nicht überprüft | Teilen der Zwischenablage[^dreadme]; Dateien: Nicht überprüft | TLS, standardmäßig aktiv[^dreadme] | Adresse des Servers auf dem Client eingegeben[^dconfig]; keine automatische Erkennung[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Kostenlos; GNU GPL Version 2 mit einer OpenSSL-Ausnahme[^illicense] | Windows 10 und 11, macOS 10.12 und neuer, Linux, FreeBSD, OpenBSD[^ilreadme] | Nicht überprüft | Teilen der Zwischenablage, nicht unter Linux mit Wayland[^ilreadme] | Nicht überprüft | Bildschirme auf ein Raster gezogen; Adresse des Servers auf dem Client[^ilreadme] | Repository am 26. Juli 2026 archiviert[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Kostenlos; GNU GPL Version 2 mit einer OpenSSL-Ausnahme[^blicense] | Windows 7, 8, 8.1, 10 und 11, macOS, Linux, FreeBSD, OpenBSD; kein Wayland[^breadme] | Nicht überprüft | Teilen der Zwischenablage[^breadme] | Seit v2.4.0 der Standard in der Befehlszeile[^b240] | Bildschirme auf ein Raster gezogen; Adresse des Servers auf dem Client[^breadme] | Nicht mehr gepflegt, sagen die Hinweise zu v2.4.0[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Kostenlos; GNU GPL Version 3[^lmlicense] | Linux (GNOME, KDE Plasma, wlroots-basierte Compositoren), Windows, macOS; X11 nur auf der empfangenden Seite[^lmreadme] | Konto: Nicht überprüft | Zwischenablage noch nicht unterstützt[^lmreadme] | Gesamter Verkehr, mit DTLS[^lmreadme] | Hostname eingegeben, Fingerabdruck autorisiert[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Kostenlos, Teil von Microsoft PowerToys[^pt]; MIT License[^ptlicense] | Windows 11 oder Windows 10 Version 2004 oder neuer; die Anforderungen nennen nur Windows[^ptinstall] | Konto: Nicht überprüft; bis zu 4 Computer[^mwb] | Zwischenablage; eine Datei auf einmal, bis 100 MB[^mwb] | Nicht überprüft | Computername und Sicherheitsschlüssel von Hand eingegeben[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Preis: Nicht überprüft; braucht eine Flow-kompatible Logitech-Maus[^flow] | Windows 10 und höher, macOS 14 und höher[^flow]; kein Linux[^lplus] | Von Flow unterstützte Logitech-Maus[^flow]; bis zu 3 Computer[^lplus] | Text, Bilder und Dateien per Kopieren und Einfügen[^flow] | Verschlüsselt, sagt ein Artikel zur früheren Software Logitech Options[^lold]; für Logi Options+: Nicht überprüft | Mit derselben Maus gekoppelte Computer werden automatisch gefunden, sagt derselbe Artikel[^lold] | Version: Nicht überprüft; Support-Artikel bearbeitet am 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Teil von macOS und iPadOS; die Support-Seite nennt keinen Preis[^uc] | macOS Monterey 12.4 oder neuer, iPadOS 15.4 oder neuer; nur Macs und iPads[^uc] | Derselbe Apple-Account auf jedem Gerät; bis zu 3 Geräte[^uc] | Inhalte kopieren; Drag and Drop zwischen Geräten[^uc] | Nicht überprüft | Den Zeiger über den Bildschirmrand schieben[^uc] | Eine Systemfunktion; die Support-Seite gibt ihr keine eigene Versionsnummer[^uc] |
| [ShareMouse](/compare/sharemouse/) | Edition Free für den privaten Gebrauch[^smhome]; kostenpflichtige Editionen Standard und Professional[^smshop], Preise: Nicht überprüft | Windows 10/11, macOS 14-15, 26-27[^smdl]; kein Linux[^smfaq] | Konto: Nicht überprüft; 2 Computer oder bis zu 9 in Professional[^smshop] | Kostenpflichtige Editionen: formatierter Text, Bitmaps, Dateien und Ordner[^smfeatures]; Edition Free: keine[^smshop] | AES 128, sobald ein Passwort gesetzt ist[^smnet]; nur kostenpflichtige Editionen[^smshop] | Andere Installationen im lokalen Netzwerk werden automatisch hinzugefügt[^smnet] | 7.0.33, veröffentlicht am 12/15/2026[^smdl] |

Die Preise wurden aus einem Netzwerk in den Vereinigten Staaten gelesen und können in anderen Regionen abweichen. Synergy gibt es als drei Produkte mit Stufen[^sfeatures] und ShareMouse als drei Editionen[^smshop], eine Zelle kann also nicht jeden Fall enthalten; die verlinkten Seiten nennen für jede Aussage Produkt, Stufe oder Edition.

## Welches für wen

- **Nur Macs und iPads, unter einem Apple-Account, drei Geräte oder weniger:** Universal Control. Es ist Teil von macOS und iPadOS und unterstützt iPads[^uc].
- **Nur Windows-PCs, vier oder weniger:** Mouse Without Borders, das Teil von Microsoft PowerToys ist[^mwb].
- **Eine von Flow unterstützte Logitech-Maus und -Tastatur, unter Windows und macOS:** Logitech Flow, eine Funktion der App Logi Options+[^flow].
- **Ein Unternehmen mit Kundensupport oder Geschäftslizenzen mit vorrangigem Support und Hilfe bei der Installation auf vielen Computern:** Synergy[^sdeskflow].
- **Kostenlos und Open Source auf vielen Systemen, darunter FreeBSD und Intel-Macs, oder Computer, die schon ein verwandtes Programm ausführen:** Deskflow, das netzwerkkompatibel mit Input Leap, Barrier und Synergy 1 ist[^dreadme].
- **Linux mit einem Paket Ihrer Distribution und ohne Bedarf an einer gemeinsamen Zwischenablage:** Lan Mouse[^lmreadme].
- **Windows und macOS mit formatiertem Text und Bildern in der Zwischenablage, und eine kostenpflichtige Edition ist akzeptabel:** ShareMouse[^smfeatures].
- **Input Leap oder Barrier ist bereits installiert und tut, was Sie brauchen:** Sie können dabei bleiben, lesen Sie aber zuerst den Archivhinweis von Input Leap[^ilreadme] und den Wartungshinweis von Barrier[^b240].
- **Macs, Windows-PCs und Wayland-Linux-Desktops zusammen, kostenlos, mit immer aktiver Verschlüsselung und ohne Adressen einzutippen:** RoamKey.

![RoamKey: Das Fenster des Hauptcomputers mit einem Mac in der Mitte und vier verbundenen Computern darum herum: zwei mit Windows, einer mit Linux und ein weiterer Mac](/media/window-cross.en.webp)

## Wo RoamKey nicht die richtige Wahl ist

RoamKey passt nicht zu jedem Schreibtisch, und es ist besser, das vor der Installation zu wissen.

- Es gibt keine Version für Smartphones oder Tablets.
- Bilder und formatierter Text werden nicht synchronisiert; die Zwischenablage überträgt reinen Text und Dateien.
- Unter X11 kann ein Linux-Computer gesteuert werden, aber nicht Hauptcomputer sein.
- Es gibt noch kein Linux-Paket und keinen Installer für Intel-Macs; beide werden aus dem Quellcode gebaut.
- Das Kopieren von Dateien wird unter Linux noch nicht unterstützt, und unter Windows ist es neu und braucht mehr Tests.
- RoamKey aktualisiert sich nicht selbst.

[Betriebssystem-Unterstützung](/docs/os-support/) hat die vollständige Liste. Ist Ihnen die Idee selbst neu, beginnen Sie mit [Was ist eine Software-KVM?](/guides/what-is-a-software-kvm/). Um RoamKey auszuprobieren, gehen Sie zur [Download-Seite](/download/).

[^rk]: RoamKey-README für Version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; das Veröffentlichungsdatum steht auf der Seite der Version, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Synergy-Website, Kaufseite, <https://symless.com/synergy/purchase>.
[^sfeatures]: Synergy-Website, Funktionen nach Produkt und Stufe, <https://symless.com/synergy/features>.
[^sdownload]: Synergy-Website, Download-Seite, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy-Website, Seite über Synergy und Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Deskflow-Repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow-Repository, Konfigurationsdokumentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Deskflow-Wiki, „Project Forks“, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: GitHub-Schnittstelle, neueste Version von Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Input-Leap-Repository, README und Archivhinweis, <https://github.com/input-leap/input-leap>.
[^illicense]: Input-Leap-Repository, Lizenzdatei, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: GitHub-Schnittstelle, neueste Version von Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Barrier-Repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier-Repository, Lizenzdatei, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, Versionshinweise zu v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub-Schnittstelle, neueste Version von Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Lan-Mouse-Repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan-Mouse-Repository, Lizenzdatei, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: GitHub-Schnittstelle, neueste Version von Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, PowerToys installieren, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys-Repository, Lizenzdatei, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub-Schnittstelle, neueste Version von PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, Produktseite zu Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, Artikel zu Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, Artikel „Logitech Flow“ zur früheren Software Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, der Logi-Options+-Artikel über die Schnittstelle des Hilfecenters, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, Artikel 102459 zu Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: ShareMouse-Website, Startseite, <https://www.sharemouse.com/>.
[^smshop]: ShareMouse-Website, Shop-Seite mit der Editionstabelle, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse-Website, Download-Seite, <https://www.sharemouse.com/download/>.
[^smfaq]: ShareMouse-Website, häufig gestellte Fragen, <https://www.sharemouse.com/faq/>.
[^smfeatures]: ShareMouse-Website, Funktionen, <https://www.sharemouse.com/features/>.
[^smnet]: ShareMouse-Dokumentation, Netzwerkeinstellungen, <https://www.sharemouse.com/doc/settings/network/>.

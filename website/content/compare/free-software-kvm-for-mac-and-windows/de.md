---
title: Kostenlose Software-KVMs für Mac und Windows-PC
description: Welche kostenlosen Programme eine Tastatur und Maus zwischen einem Mac und einem Windows-PC teilen, was sie kopieren und verschlüsseln und welche Namen ausscheiden, mit Quellen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] und Lan Mouse[^lmreadme] sind kostenlos, quelloffen und laufen sowohl unter macOS als auch unter Windows. ShareMouse hat für dieses Paar ebenfalls eine kostenlose Edition für den privaten Gebrauch, ohne gemeinsame Zwischenablage[^smshop]. RoamKey kopiert Text und Dateien zwischen den beiden Computern; der Installer für den Mac braucht Apple Silicon und macOS 15 oder neuer. Deskflow teilt die Zwischenablage ebenfalls und unterstützt auch Intel-Macs[^dreadme]. Lan Mouse teilt die Zwischenablage noch nicht[^lmreadme].

![RoamKey: Der Zeiger wechselt von einem Mac zu einem Windows-Computer, dort wird mit derselben Tastatur Text getippt, und der Zeiger geht zurück](/media/mac-windows.webp)

## Die kostenlosen Programme für dieses Paar

Die Tabelle betrachtet nur, was bei einem Mac und einem Windows-PC auf demselben Schreibtisch zählt. „Nicht überprüft“ heißt, dass die Seiten, die wir am 2026-12-24 gelesen haben, die Frage nicht beantwortet haben.

| Programm | Was kostenlos bedeutet | Auf dem Mac | Auf dem PC | Kopieren und Einfügen | Verschlüsselung |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Alles, unter GPL-3.0-or-later, zu Hause und bei der Arbeit | macOS 15 oder neuer auf Apple Silicon; signierter und notarisierter Installer | 64-Bit-Windows 10 oder neuer; signierter Installer | Reiner Text bis 100 MiB pro Kopiervorgang, und Dateien; keine Bilder | Immer aktiv[^rk] |
| [Deskflow](/compare/deskflow/) | Alles, unter GPL-2.0 mit einer OpenSSL-Ausnahme[^dreadme] | macOS 13 oder höher auf Apple Silicon, macOS 12 oder höher auf Intel; die App ist nicht notarisiert[^dreadme] | Windows 10 v1809 oder höher, dazu das Visual C++ Redistributable[^dreadme] | Teilen der Zwischenablage[^dreadme]; Dateien: Nicht überprüft | TLS, standardmäßig aktiv[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Alles, unter GNU GPL Version 3[^lmlicense] | Pakete für Intel und ARM; die App ist nicht notarisiert[^lmreadme]; niedrigste macOS-Version: Nicht überprüft | Installer oder `winget install lan-mouse`[^lmreadme]; niedrigste Windows-Version: Nicht überprüft | Noch nicht[^lmreadme] | Gesamter Verkehr, mit DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), Edition Free | Privater Gebrauch, 2 Computer mit je einem Bildschirm[^smshop] | macOS 14-15 und 26-27[^smdl] | Windows 10 und 11[^smdl] | Nicht in der Edition Free[^smshop] | Nicht in der Edition Free: Ein Passwort schaltet die Verschlüsselung ein[^smnet], und den Passwortschutz haben nur die kostenpflichtigen Editionen[^smshop] |

Input Leap und Barrier sind kostenlos[^illicense][^blicense] und nennen ebenfalls beide Systeme[^ilreadme][^breadme], werden aber beide nicht weiterentwickelt: Das Repository von Input Leap wurde am 26. Juli 2026 archiviert[^ilreadme], und die letzten Versionshinweise von Barrier nennen es nicht mehr gepflegt[^b240]. Wir würden mit ihnen keine neue Einrichtung beginnen. [Ihre Seite](/compare/input-leap-and-barrier/) behandelt, was zu tun ist, wenn Sie schon eines davon nutzen.

## Namen, die auftauchen, aber nicht passen

Diese vier Namen begegnen Ihnen vielleicht in derselben Suche. Jeder erfüllt seine eigene Aufgabe, aber keiner ist ein kostenloses Programm, das einen Mac und einen Windows-PC mit beliebiger Maus verbindet.

- **Mouse Without Borders** ist kostenlos[^ptlicense], aber seine Systemanforderungen nennen nur Windows[^ptinstall]. Für zwei Windows-PCs ist es [ein guter Kandidat](/compare/mouse-without-borders/).
- **Universal Control** verbindet Macs und iPads[^uc]. Ein Windows-PC kann nicht teilnehmen.
- **Synergy** läuft auf beiden Systemen und lässt sich 30 Tage kostenlos testen; danach ist es ein kostenpflichtiges Produkt. Synergy 3 Lite kostet zum Beispiel $49, einmalig bezahlt[^spurchase].
- **Logitech Flow** funktioniert zwischen Windows und macOS, braucht aber eine Maus, die Flow unterstützt[^flow]. Wenn Sie schon eine besitzen, schauen Sie es sich zuerst an.

## Welches für Ihre zwei Computer

- **Ein Mac mit Apple Silicon, und Sie kopieren Dateien zwischen beiden:** RoamKey. Es kopiert Dateien und Ordner in beide Richtungen mit dem gewohnten Kopieren und Einfügen. Das ist unter Windows neu und braucht mehr Tests.
- **Ein Intel-Mac oder ein macOS älter als 15:** Deskflow, ab macOS 12 auf Intel und macOS 13 auf Apple Silicon[^dreadme]. RoamKey hat für diese Macs keinen Installer. Lan Mouse hat ebenfalls ein Paket für Intel-Macs[^lmreadme].
- **Sie kopieren oft lange Textabschnitte:** Deskflow. Das Limit für die Zwischenablage ist dort eine Einstellung in Megabyte[^dconfig]. RoamKey nimmt reinen Text bis 100 MiB pro Kopiervorgang an, aber das Kopieren langer Texte ist dort neu und wurde unter Windows noch nicht getestet.
- **Nur Zeiger und Tasten zählen:** Lan Mouse leistet das ohne Zwischenablage[^lmreadme], ebenso die Edition Free von ShareMouse für den privaten Gebrauch[^smshop].
- **Ein Arbeitscomputer:** RoamKey, Deskflow oder Lan Mouse. Das kostenlose ShareMouse ist nicht für den Einsatz in einem Unternehmen oder für Arbeit gedacht, mit der Sie Geld verdienen[^smfreeware].

## Was Sie hier von RoamKey erwarten können

RoamKey ist unser eigenes Programm. Es ist eine veränderte Version von Mousehop, das selbst ein Fork von lan-mouse ist[^rk]. Das sind seine Grenzen für dieses Paar. Bilder und formatierter Text werden nicht synchronisiert. Es aktualisiert sich nicht selbst: Sie laden jede neue Version herunter. Version 0.19.0 vom 2026-12-22 ist die erste öffentliche Version, daher hat es eine viel kürzere Geschichte als Deskflow, das bis 2001 zurückreicht[^dreadme].

Dafür ist wenig einzurichten. Sie öffnen es auf beiden Computern, wählen den mit der Tastatur und Maus als Hauptcomputer und ziehen den anderen in die Anordnung. Normalerweise müssen keine Adressen eingetippt werden, und es gibt kein Konto und keine kostenpflichtige Stufe.

![RoamKey: Klick auf „Als Hauptcomputer festlegen“, dann werden die Karten von zwei Computern in die Anordnung gezogen, wo sie zu verbundenen Kacheln werden](/media/setup.en.webp)

[Eine Tastatur und Maus zwischen einem Mac und einem Windows-PC teilen](/guides/share-keyboard-and-mouse-between-mac-and-windows/) führt durch die Schritte, einschließlich der Berechtigungen, die macOS verlangt. Die Installer finden Sie auf der [Download-Seite](/download/).

[^rk]: RoamKey-README für Version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; die Verschlüsselung ist in der Anleitung beschrieben, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Deskflow-Repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow-Repository, Dokumentation der Konfiguration, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Lan-Mouse-Repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan-Mouse-Repository, Lizenzdatei, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: ShareMouse-Website, Shop-Seite mit der Editionstabelle, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse-Website, Download-Seite, <https://www.sharemouse.com/download/>.
[^smnet]: ShareMouse-Dokumentation, Netzwerkeinstellungen, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: ShareMouse-Website, Bedingungen der Edition Free, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Input-Leap-Repository, README und Archivhinweis, <https://github.com/input-leap/input-leap>.
[^illicense]: Input-Leap-Repository, Lizenzdatei, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Barrier-Repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier-Repository, Lizenzdatei, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, Versionshinweise zu v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, Installation von PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys-Repository, Lizenzdatei, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, Artikel 102459 zu Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Synergy-Website, Kaufseite, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, Produktseite zu Flow, <https://www.logitech.com/en-us/software/flow.html>.

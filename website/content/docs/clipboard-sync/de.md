---
title: So funktioniert die Zwischenablage-Synchronisierung zwischen Ihren Computern
description: Was die Zwischenablage-Synchronisierung von RoamKey sendet, welche Schalter für jede Richtung und jeden Computer gelten, wie Passwortmanager ausgeschlossen werden und welche Grenzen es gibt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über die Zwischenablage-Synchronisierung neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Kopieren Sie Text auf einem Computer und fügen Sie ihn auf einem anderen ein: RoamKey synchronisiert die Zwischenablage in beide Richtungen zwischen verbundenen Computern. Sie umfasst reinen Text bis 100 MiB pro Kopiervorgang und auf macOS und Windows auch Dateien und Ordner. Neue Verbindungen haben sie aktiviert, und jede Richtung lässt sich für jedes Paar von Computern abschalten.

![Auf einem Mac kopierter Text wird in ein Fenster auf einem Windows-Computer eingefügt](/media/clipboard.en.webp)

## Was synchronisiert wird

- **Text** auf macOS, Windows und Linux. Er wird gesendet, sobald Sie ihn kopieren.
- **Dateien und Ordner** auf macOS und Windows. Sie werden nur gesendet, wenn Sie einfügen; siehe [Dateien kopieren und ziehen](/docs/copying-files/).

Text aus der Zwischenablage erreicht auch Computer, die in der Anordnung nicht neben dem Hauptcomputer liegen. Ein Computer, der noch aufs Hinzufügen wartet, bekommt nichts; siehe [Computer hinzufügen](/docs/adding-a-computer/).

## Ein Schalter für jede Richtung

Jede Richtung wird für sich freigegeben, und beide Enden müssen sie erlauben, damit Text in diese Richtung fließt.

| Richtung | Schlüssel in `config.toml` | Wo | Im Einstellungsfenster |
| --- | --- | --- | --- |
| Ausgehend | `clipboard_send` | jeder Eintrag in `[[clients]]` | **Zwischenablage mit dem anderen Computer teilen** |
| Eingehend | `clipboard_receive` | jeder Eintrag in `[authorized_fingerprints]` | **Zwischenablage vom anderen Computer annehmen** |

Ist `clipboard_send` aktiviert, geht das, was Sie auf diesem Computer kopieren, an die Gegenstelle. Ist `clipboard_receive` aktiviert, wird Text aus der Zwischenablage der Gegenstelle in die Zwischenablage dieses Computers übernommen.

![Jede Richtung der Zwischenablage hat einen eigenen Schalter: Ist einer davon aus, werden Kopien in dieser Richtung nicht mehr übertragen und kommen in der anderen weiterhin an](/media/clipboard-direction.webp)

Dateien haben ein eigenes Schalterpaar, `file_send` und `file_receive`, an denselben zwei Stellen. Text richtet sich nach den Schlüsseln `clipboard_*` und Dateien nach den Schlüsseln `file_*`; wenn Sie Dateien abschalten, läuft die Textsynchronisierung also weiter, und umgekehrt. In jeder Richtung werden beide Enden geprüft.

In einer von Hand geschriebenen `config.toml` gilt ein fehlender Zwischenablage-Schlüssel als ausgeschaltet, und ein fehlender Datei-Schlüssel folgt dem Zwischenablage-Schlüssel. Die Voreinstellungen neuer Verbindungen stehen unter [Voreinstellungen zum Teilen](/docs/configuration/#sharing-defaults).

## Zwischenablage von einem gesteuerten Computer

Ein Computer, der nur gesteuert wird, hat keinen `[[clients]]`-Eintrag für den Computer, der ihn steuert. Er kann seine Zwischenablage trotzdem senden: Seine Kopien laufen über die bestehende eingehende Verbindung des Steuernden zurück. Ein Computer in der Mitte kann so die anderen steuern, und Sie müssen nicht jeden Computer als Client jedes anderen einrichten. Beide Enden erlauben es:

- **Gesteuerter Computer**: `clipboard_send = true` im Eintrag des steuernden Computers unter `[authorized_fingerprints]` (im Einstellungsfenster: **Zwischenablage an den anderen Computer zurücksenden**).
- **Steuernder Computer**: `clipboard_receive = true` im Eintrag dieses Computers unter `[[clients]]` (im Einstellungsfenster: **Zwischenablage vom anderen Computer annehmen**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Der steuernde Computer übernimmt den Text und leitet ihn an seine anderen Zwischenablage-Gegenstellen weiter, sodass am Ende alle Computer dieselbe Zwischenablage haben. Kopien auf dem gesteuerten Computer werden nur gesendet, solange der steuernde Computer verbunden ist. Eine Kopie, die während einer Trennung entsteht, wird nicht vorgemerkt.

## Apps von der Zwischenablage ausschließen

Eine Ausschlussliste kennzeichnet Anwendungen, deren Zwischenablage-Inhalt nie weitergegeben werden darf, etwa Passwortmanager, sensible Editoren oder Apple Nachrichten. RoamKey prüft die App, die im Moment des Kopierens im Vordergrund ist.

Öffnen Sie im Einstellungsfenster **Datenschutz der Zwischenablage → Verwalten**. Dort gibt es eine durchsuchbare Auswahl der Apps, die gerade auf diesem Computer laufen, mit Name und Symbol, und eine Liste der aktuell ausgeschlossenen Apps, die sich jeweils mit einem Klick entfernen lassen.

![Das Fenster „Datenschutz der Zwischenablage“ mit zwei ausgeschlossenen Apps und einer Auswahl zum Hinzufügen einer weiteren](/media/window-clipboard-privacy.en.webp)

In `config.toml` heißt die Liste `clipboard_suppress_apps`, mit einem Fach pro System:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Jeder Computer liest und schreibt nur das Fach seines eigenen Systems und lässt die anderen unberührt. Eine Konfigurationsdatei lässt sich daher auf mehreren Computern verwenden, zum Beispiel über ein Dotfiles-Repository, ohne dass ein Computer seine Kennungen in das falsche Fach schreibt.

## Automatischer Ausschluss auf macOS

Zusätzlich zu Ihrer Liste lässt RoamKey auf macOS Zwischenablage-Inhalte weg, die den Typ [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) tragen. Das ist die Konvention der Community, die 1Password, Bitwarden, KeePassXC und die meisten modernen Passwortmanager verwenden; deren Kopien werden also ohne Eintrag in der Liste ausgeschlossen.

## Drei oder mehr Computer

Jede Kopie, die RoamKey sendet, trägt den Zertifikat-Fingerabdruck des Computers, von dem sie stammt. RoamKey merkt sich Herkunft und Inhalt jeder Kopie für 1 Sekunde und gibt dieselbe nicht noch einmal weiter. Bei drei oder mehr Computern kommt eine Kopie deshalb nicht dorthin zurück, wo sie begann: A an B an C kehrt nicht zu A zurück.

## Lange Texte

Das Kopieren langer Texte ist neu. Bisher wurde es nur auf macOS getestet, noch nicht unter Windows oder Linux.

Kurzer Text reist zusammen mit der Ankündigung der Kopie. Text, der länger als ein paar Kilobyte ist, holt sich der andere Computer sofort über dieselbe verschlüsselte TCP-Verbindung, die auch Dateien nutzen. Das funktioniert unter diesen Bedingungen:

- **Beide Computer brauchen eine Version, die lange Texte unterstützt.** Ein Computer mit einer älteren Version erhält weiterhin kurzen Text.
- **Der TCP-Port muss erreichbar sein.** Er hat dieselbe Nummer wie der UDP-Port für Eingaben, standardmäßig `4252`; siehe [Firewall und Ports](/docs/command-line/#firewall-and-ports).
- **Nur die Schalter für die Zwischenablage zählen.** Lange Texte richten sich nach `clipboard_send` und `clipboard_receive`, nicht nach den Schaltern für Dateien.

Eine Mitteilung sagt Ihnen, wenn ein Text über der Grenze liegt, wenn ein verbundener Computer eine Version hat, die für lange Texte zu alt ist, und wenn ein langer Text nicht angekommen ist. Während einer langsamen Übertragung sagt eine Mitteilung, dass der Text empfangen wird, und die nächste, dass Sie ihn jetzt einfügen können. Unter Windows und Linux muss dafür der Fensterprozess von RoamKey laufen; läuft nur der Hintergrunddienst, werden diese Mitteilungen nicht angezeigt, und im Protokoll steht nur, dass ein Hinweis nicht angezeigt wurde, ohne dessen Text.

Unter Linux gelten für lange Texte außerdem einige eigene Grenzen:

- Solange die Zwischenablage langen Text enthält, wird sie zweimal pro Sekunde vollständig gelesen, weil Linux keinen günstigen Weg bietet, eine Änderung zu bemerken.
- Wenn Sie denselben langen Text noch einmal kopieren, wird er nicht noch einmal gesendet. Kopieren Sie dazwischen etwas anderes.
- Die Ausschlussliste wird erst geprüft, nachdem der Text gelesen wurde; wechseln Sie also nicht gleich nach dem Kopieren eines langen Textes von einer App auf der Liste weg.
- Unter X11 können manche Programme sehr lange Texte möglicherweise nicht einfügen. Entscheidend ist die maximale Anfragegröße des X-Servers, oft etwa 16 MiB.

## Grenzen

- **Nur Text und Dateien**, und Dateien nur auf macOS und Windows. Bilder und formatierter Text (RTF, HTML) werden nicht synchronisiert, ebenso wenig eine Zwischenablage, die mehrere Formate gleichzeitig enthält.
- **Text bis 100 MiB pro Kopiervorgang.** Längerer Text wird nicht gesendet, und eine Mitteilung weist darauf hin. Die Zwischenablage des Computers, auf dem Sie kopiert haben, bleibt davon unberührt.
- **Nur UTF-8.** Ungültige Bytefolgen werden abgelehnt.
- **Sehr schnelle Kopien können als eine zählen.** RoamKey bemerkt eine Änderung, indem es die Zwischenablage in Abständen prüft, weil macOS dafür kein eigenes Ereignis hat. Zwei Kopien in sehr kurzer Folge innerhalb einer Prüfung können zusammengefasst werden.
- **Verbindungen aus einer früheren Version.** Eine Verbindung, die der Hauptcomputer in einer Version automatisch angelegt hat, die bei neuen Computern noch nicht nachfragte, erhält keinen Text aus der Zwischenablage, bis der Zeiger einmal auf diesen Computer gewechselt ist. Siehe [So verschlüsselt RoamKey die Verbindung](/docs/encryption/#connections-from-earlier-versions).

---
title: "Die RoamKey-Konfigurationsdatei: config.toml erklärt"
description: Wo config.toml liegt, ein Beispiel zum Kopieren, die vier Schalter zum Teilen, Command als Control, Wechsel mit einer Zusatztaste und Verbindungsadressen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über die Konfigurationsdatei neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey liest beim Start die Datei `$XDG_CONFIG_HOME/roamkey/config.toml` und lädt die dort aufgeführten Computer. `$XDG_CONFIG_HOME` ist standardmäßig `~/.config/`; unter Windows liegen die Einstellungen in `%LOCALAPPDATA%\RoamKey\`. Um die Datei anzulegen, kopieren Sie das Beispiel unten. Die Optionen einer Verbindung lassen sich auch im Einstellungsfenster festlegen.

## Beispielkonfiguration

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` kann `left`, `right`, `top` oder `bottom` sein.

![In config.toml legt position fest, auf welcher Seite des Hauptcomputers ein Computer steht: mit left statt right ist seine Kachel auf der anderen Seite](/media/config-file.webp)

Die Tastensymbole in `release_bind` heißen wie in [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs). Diese Namen können sich noch ändern.

## Schlüssel, die RoamKey selbst schreibt

Die auf der Anordnungsfläche erstellte Anordnung wird in einer Tabelle `[arrangement]` mit je einer `[[arrangement.cell]]` pro Computer gespeichert (`fp`, `x`, `y`, `name`, `os`). Der Hauptcomputer liegt bei `x = 0, y = 0`. RoamKey schreibt die Tabelle neu, sobald sich die Anordnung ändert, und jeder Computer behält seine eigene Fassung, die der Hauptcomputer aktualisiert. Bearbeiten Sie sie nicht, während RoamKey läuft: Eine solche Änderung wird nicht wirksam und überschrieben.

RoamKey schreibt außerdem einige Schlüssel von selbst, sobald Sie die Funktionen für Hauptcomputer und Beitreten nutzen:

- auf oberster Ebene: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` und die Tabelle `[arrangement]`;
- bei Verbindungen, die es selbst angelegt hat: `fingerprint`, `managed`, `entered` und `cell`.

Normalerweise schreiben Sie diese nicht von Hand. Sie sind in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys) beschrieben.

## Voreinstellungen zum Teilen

Jede Verbindung hat vier Schalter zum Teilen. Text aus der Zwischenablage und Dateien sind getrennt: Jede Richtung hat pro Computer einen eigenen Schalter.

| Schlüssel | Wo | Bedeutung |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | Text, den Sie hier kopieren, geht an diesen Computer |
| `clipboard_receive` | `[[clients]]` | Text, der auf diesem Computer kopiert wird, wird hier übernommen |
| `file_send` | `[[clients]]` | Dateien, die Sie hier kopieren oder ziehen, können an diesen Computer gehen |
| `file_receive` | `[[clients]]` | Dateien, die auf diesem Computer kopiert oder gezogen werden, können hier ankommen |

Dieselben vier Schlüssel gibt es in jedem Eintrag `[authorized_fingerprints."<fingerprint>"]`. Dort bedeutet `*_send` „an diese Gegenstelle über deren eingehende Verbindung“ und `*_receive` „von dieser Gegenstelle“. Wie die beiden Enden zusammenarbeiten, steht unter [So funktioniert die Zwischenablage-Synchronisierung](/docs/clipboard-sync/).

- **Neue Verbindungen.** Eine Verbindung, die Sie hinzufügen, und ein Computer, den Sie autorisieren, beginnen mit allen vier Schaltern aktiviert. Das Einstellungsfenster zeigt sie als **Zwischenablage mit dem anderen Computer teilen**, **Zwischenablage vom anderen Computer annehmen**, **Dateien senden** und **Dateien empfangen**. Wenn Sie einen bereits autorisierten Computer erneut autorisieren, wird nur sein Name aktualisiert; seine Schalter behalten ihre Werte.
- **Bestehende Einträge.** Ein Eintrag behält die Werte, die er in `config.toml` hat.
- **Von Hand geschriebene Dateien.** Ein fehlender Zwischenablage-Schlüssel gilt als ausgeschaltet. Ein fehlender Datei-Schlüssel folgt dem Zwischenablage-Schlüssel desselben Eintrags: `file_send` folgt `clipboard_send`, und `file_receive` folgt `clipboard_receive`. Beim ersten Speichern der Datei schreibt RoamKey beide Datei-Schlüssel ausdrücklich aus, true oder false, sodass die Datei-Schlüssel ab dann unabhängig sind. Die Kurzform `"<fingerprint>" = "name"` von `authorized_fingerprints` hat jeden Schalter ausgeschaltet.

Das Ausschalten eines Schalters wirkt sofort und bleibt über Neustarts erhalten.

![Die vier Freigabe-Schalter einer Verbindung im Fenster „Einstellungen“: zwei für die Zwischenablage und zwei für Dateien, alle eingeschaltet](/media/window-sharing.en.webp)

## Command als Control auf einem Mac

Auf einem Mac hat jeder ausgehende Client einen optionalen Schalter **Command als Control verwenden**. Er ist standardmäßig aus. Er ist nützlich, wenn die Gegenstelle Windows oder Linux ausführt: Command+C, V, A und Z kommen dort als Strg+C, V, A und Z an.

Das ist ein einseitiger Alias, kein Tausch. Die physische Control-Taste wirkt weiterhin als Control, während Command für diesen Client nicht mehr als Super- oder Windows-Taste der Gegenstelle wirkt. Setzen Sie in der Datei `command_as_ctrl = true` im Eintrag `[[clients]]`. Der Schlüssel wird ignoriert, wenn der sendende Computer nicht macOS ausführt.

## Eine Zusatztaste zum Wechseln verlangen

Jeder ausgehende Client hat einen optionalen Schalter **Zusatztaste zum Wechseln erforderlich**. Ist er aktiviert, passiert beim Bewegen an den Rand dieses Clients nichts, solange die gewählte Zusatztaste nicht gehalten wird. Bei gehaltener Taste verhält sich der Wechsel genau wie der automatische Wechsel. Die linke oder die rechte Taste genügt.

Wählen Sie im Einstellungsfenster Strg, Alt/Option, Umschalt oder Super/Command/Windows. In der Datei lauten die Einstellungen im Eintrag `[[clients]]` `require_crossing_modifier = true` und `crossing_modifier = "control"`, `"alt"`, `"shift"` oder `"super"`. Standard ist aus, sodass bestehende Clients beim automatischen Wechsel bleiben.

Bei Backends, die melden, welche Zusatztasten am Rand gehalten werden, prüft RoamKey das, bevor es den Zeiger sperrt oder ausblendet. Ein blockierter Wechsel bleibt dann am Rand des lokalen Bildschirms, ohne kurzes Greifen und Freigeben. Diese Prüfung entfällt vollständig, solange der Schalter aus ist.

## Computer mit mehr als einer Adresse

Eine Gegenstelle mit mehr als einer Adresse, zum Beispiel ein Laptop, der gleichzeitig am Kabel und im WLAN hängt, kündigt per mDNS die Adresse jeder Schnittstelle an. RoamKey erkennt alle ohne jede Einstellung. Sie gegeneinander antreten zu lassen und die zu nehmen, die zuerst verbindet, kann auf einem langsamen WLAN-Weg enden; deshalb können Sie wählen.

Die Auswahlliste **Verbindungsadresse** im Einstellungsfenster zeigt jeden Kandidaten mit seiner IP-Adresse, der Art der Schnittstelle (Kabelgebunden oder Wi-Fi) und seiner Latenz. Die Art der Schnittstelle wird von der Gegenstelle angekündigt; die Latenz stammt aus einer leichten Messung im Hintergrund. Die Liste bietet:

- **Automatisch**: Alle Kandidaten antreten lassen, mit Vorzug für die über mDNS angekündigte Hauptschnittstelle. Es wechselt nie von selbst.
- **Am schnellsten** (Standard): Den erreichbaren Kandidaten mit der niedrigsten Latenz bevorzugen und bei ihm bleiben. Es wechselt nur, wenn der aktive Weg ausfällt oder ein anderer über längere Zeit deutlich schneller ist. Wechseln bedeutet, die Verbindung neu aufzubauen, und ein Neuaufbau wirft den Zeiger zurück auf diesen Computer. RoamKey wartet deshalb eine Stunde, nachdem der Zeiger zuletzt auf diese Gegenstelle gewechselt ist (bis die Verbindung ohnehin ersetzt wird), und wechselt höchstens alle fünf Minuten pro Gegenstelle. Dieser Modus funktioniert in jedem Netzwerk ohne Konfiguration.
- **Eine bestimmte Adresse**: Die Verbindung nur im aktuellen Netzwerk an diese IP-Adresse binden. Die Bindung bleibt (es gibt keinen stillen Ausweichwechsel). Sie ist an einen Fingerabdruck des Netzwerks gebunden (die MAC-Adresse des Standard-Gateways), sodass eine zu Hause gesetzte Bindung die Verbindung in einem anderen Netzwerk nicht stört. Dort fällt RoamKey auf den Basis-`mode` zurück.

`mode` wird im Eintrag `[[clients]]` gespeichert. Die Bindungen pro Netzwerk werden in einer Tabelle `network_locks` gespeichert, nach Netzwerk-Fingerabdruck geordnet und nur mit numerischen IP-Adressen. Gefundene Adressen, Latenz und Schnittstellenbezeichnungen sind Live-Zustand und werden nicht gespeichert.

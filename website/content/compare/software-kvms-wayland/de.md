---
title: Welche Software-KVMs funktionieren unter Wayland?
description: Ein aktueller Vergleich von RoamKey, Deskflow, Lan Mouse, Input Leap und Barrier unter Wayland mit Anforderungen an Compositoren und bekannten Einschränkungen.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey mit angeordneten Linux-, macOS- und Windows-Computern rund um einen Host
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland ist eine Familie von Compositor-Sitzungen. „Wayland-Unterstützung“ liefert daher nicht auf jedem Desktop dasselbe Ergebnis. Der öffentliche RoamKey-Leitfaden 0.19.2 nennt GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und die meisten wlroots-Compositoren, darunter Sway 1.8 oder neuer, Hyprland und Wayfire. Er nennt auch Einschränkungen für X11, Sway und Wayfire[^rk].

![RoamKey zeigt Linux Desk über dem Studio-Mac-Host, Windows-Computer links und rechts sowie einen Mac mini darunter](/media/window-cross.en.webp)

## Der aktuelle Vergleich

Die Tabelle hält fest, was die offiziellen Seiten der Projekte am 2027-01-01 sagen. „Nicht verifiziert“ bedeutet, dass die geprüfte Seite zu dieser Spalte keine klare Aussage macht. Das bedeutet nicht, dass die Funktion nicht funktionieren kann.

| Programm | Wayland-Eingabe | Bedingungen oder Einschränkungen | Zwischenablage unter Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Ja | GNOME 45+, KDE Plasma 6.1+ und die meisten wlroots-Compositoren, darunter Sway 1.8+, Hyprland und Wayfire. X11 kann nur Eingaben empfangen. In Sway und manchen wlroots-Sitzungen können Modifikatortasten fehlen; Wayfire braucht eine aktuelle Version und `shortcuts-inhibit`. | Nicht verifiziert |
| Deskflow[^deskflow] | Ja | Die README nennt `libei` und `libportal` für Wayland. Linux-Pakete benötigen `libei` 1.3+ und `libportal` 0.8+; einige Funktionen können fehlen oder fehlerhaft sein. | Nicht verifiziert |
| Lan Mouse[^lan] | Ja | Die Matrix nennt wlroots-, KDE- und GNOME-Backends. X11 kann nur Eingaben empfangen. Wayfire braucht eine aktuelle Version und `shortcuts-inhibit`; wlroots-Sitzungen ohne das nötige Backend können Modifikatortasten verlieren. | Nicht verifiziert |
| Input Leap[^input] | Seit v3.0.0 hinzugefügt | Der Hinweis zur Veröffentlichung nennt Wayland-Unterstützung und warnt, dass XWayland nicht richtig funktioniert. Das Repository ist archiviert[^inputarchive]. | Nicht verifiziert |
| Barrier[^barrier] | Nicht verifiziert | Die README beschreibt Wayland als künftiges Ziel und sagt, dass Ende 2021 kein Fertigstellungstermin absehbar war. | Nicht verifiziert |

## Was RoamKeys Wayland-Unterstützung bedeutet

RoamKey kann Eingaben unter X11 empfangen, der öffentliche Leitfaden beschreibt X11 jedoch nicht als sendende Sitzung. Für einen Wayland-Desktop nennt der Leitfaden GNOME 45+, KDE Plasma 6.1+ und die meisten wlroots-Compositoren als unterstützt. Eine Sway- oder andere wlroots-Sitzung ohne die erforderliche `libei`-Unterstützung auf der Empfängerseite kann Control-, Shift-, Alt- oder Super-Ereignisse verlieren, wenn das sendende Gerät nicht das `layer-shell`-Backend verwendet. Wayfire braucht eine aktuelle Version und das Plugin `shortcuts-inhibit` in der Konfiguration[^rk].

Der gleiche Leitfaden sagt, dass Canvas, das Durchqueren mehrerer Computer und die Wallpaper-Kacheln unter Linux noch nicht getestet wurden. Prüfe diese Teile auf deinem eigenen Desktop, auch wenn Maus- und Tastaturweiterleitung funktioniert. Das Verhalten der Zwischenablage speziell unter Wayland ist in diesem Vergleich ebenfalls **nicht verifiziert**.

![Ein Mac-Laptop, ein Windows-Bildschirm und ein Linux-Terminal werden mit einer Tastatur und Maus gesteuert](/media/three-systems.webp)

## Unterschiede der anderen Möglichkeiten

- **Deskflow** dokumentiert Wayland-Unterstützung über `libei` und `libportal` und nennt die erforderlichen Linux-Bibliotheksversionen. Die README warnt außerdem, dass manche Wayland-Funktionen fehlen oder fehlerhaft sein können[^deskflow].
- **Lan Mouse** veröffentlicht eine Backend-Matrix. Sie nennt wlroots-Eingabeerfassung, `libei` für GNOME und KDE sowie ein Remote-Desktop-Portal für die Eingabeemulation. Das X11-Backend ist als nur empfangend markiert, und die Wayfire-Anleitung nennt `shortcuts-inhibit`[^lan].
- **Input Leap** hat Wayland-Unterstützung in v3.0.0 angekündigt und warnt vor XWayland. Das Repository ist jetzt archiviert. Prüfe deshalb die geplante Version und gehe nicht von weiteren Fehlerbehebungen aus[^input][^inputarchive].
- **Barrier** beschreibt Wayland in seiner README weiterhin als künftige Arbeit. Die Seite nennt keine aktuelle Liste unterstützter Compositoren, daher ist die Wayland-Eingabe in diesem Vergleich **nicht verifiziert**[^barrier].

## Welche Lösung solltest du zuerst probieren?

- Wenn dein Desktop GNOME 45+, KDE Plasma 6.1+ oder ein genannter wlroots-Compositor ist, vergleiche die RoamKey-Einschränkungen mit der Lan-Mouse-Backend-Matrix. Beide Projekte dokumentieren Wayland-Wege und Bedingungen je Compositor[^rk][^lan].
- Wenn du eine Einrichtung mit `libei` und `libportal` möchtest, dokumentiert Deskflow diese Abhängigkeiten und seine bekannten Wayland-Probleme[^deskflow].
- Wenn du bereits einen Input-Leap-Build v3.0.0 hast, behandeln die Versionshinweise Wayland und warnen vor XWayland. Das archivierte Repository ist ein Grund, den genauen Build zu prüfen und keine laufende Pflege anzunehmen[^input][^inputarchive].
- Wenn Wayland erforderlich ist, bietet die eigene Barrier-README heute keinen unterstützten Weg, auf den du dich verlassen kannst[^barrier].

Kein Programm in dieser Tabelle überträgt den Bildschirm des anderen Computers. Sie teilen Eingaben über ein Netzwerk, daher bestimmen Compositor und Eingabeerlaubnisse auf jedem Computer weiterhin das Ergebnis. Installiere für RoamKey dieselbe öffentliche Version auf jedem Computer und beginne mit dem [Linux-Leitfaden](/guides/roamkey-on-linux/). Der [Vergleich für Mac und Windows](/compare/free-software-kvm-for-mac-and-windows/) behandelt ein anderes Systempaar.

[^rk]: Öffentlicher RoamKey-Leitfaden für Version 0.19.2, Betriebssystemunterstützung und Einschränkungen, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow-README, Wayland-FAQ und Linux-Anforderungen, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan-Mouse-README, Betriebssystemunterstützung und Backend-Matrix, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Versionshinweise zu Input Leap v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Archivhinweis im Input-Leap-Repository, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier-README, Wayland-FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.

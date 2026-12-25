---
title: "RoamKey unter macOS, Windows und Linux: was wo funktioniert"
description: Welche Systeme und Linux-Desktops RoamKey unterstützt, was jedes davon kann, die bekannten Probleme und welches Backend RoamKey auf jedem Desktop verwendet.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über unterstützte Systeme neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey läuft unter macOS, Windows und Linux. Für macOS und Windows gibt es Installer; Linux wird aus dem Quellcode gebaut. Unter Linux kann ein Computer auf den unterstützten Wayland-Desktops Hauptcomputer sein, unter X11 aber nur gesteuert werden. Das Kopieren von Dateien funktioniert unter macOS und Windows und wird unter Linux noch nicht unterstützt. Es gibt keine Version für Smartphones oder Tablets.

## Was wo funktioniert

| Funktion | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Andere Computer steuern | Ja | Ja | Wayland; nicht X11 |
| Gesteuert werden | Ja | Ja | Wayland und X11 |
| Text aus der Zwischenablage | Ja | Ja | Ja |
| Dateien kopieren und ziehen | Ja | Neu, braucht Tests | Noch nicht |
| Mehrere Computer anordnen | Ja | Ja | Noch nicht getestet |

Die Zwischenablage-Synchronisierung umfasst reinen Text bis 100 MiB pro Kopiervorgang und Dateien. Bilder und formatierter Text werden nicht synchronisiert.

![Eine Tastatur und eine Maus am Windows-Computer in der Mitte steuern auch einen Mac-Laptop und einen Linux-Computer; eine Anordnung mehrerer Computer mit Linux ist noch nicht getestet](/media/three-systems.webp)

## Unterstützte Systeme und Desktops

- **macOS**: Der Installer braucht Apple Silicon und macOS 15 oder neuer. Auf einem Intel-Mac bauen Sie RoamKey aus dem Quellcode.
- **Windows**: Der Installer braucht 64-Bit-Windows 10 oder neuer.
- **Linux**: GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und die meisten wlroots-basierten Compositoren, darunter Sway 1.8 oder neuer, Hyprland und Wayfire. Es gibt noch kein Linux-Paket; siehe [RoamKey aus dem Quellcode bauen](/docs/building-from-source/).

Die Installation ist unter [RoamKey installieren](/docs/installation/) beschrieben.

## Bekannte Probleme

- **X11** hat derzeit nur Eingabewiedergabe. Ein Computer unter X11 lässt sich nur auf der empfangenden Seite verwenden: Er kann gesteuert werden, aber keine anderen Computer steuern.
- **Sway und andere wlroots-basierte Compositoren.** Compositoren ohne libei auf der empfangenden Seite behandeln Zusatztasten-Ereignisse auf der Client-Seite derzeit nicht. Die Tasten Strg, Umschalt, Alt und Super funktionieren dann nicht, wenn der sendende Computer nicht das Backend `layer-shell` verwendet.
- **Wayfire.** Verwenden Sie eine aktuelle Version von [Wayfire](https://github.com/WayfireWM/wayfire) (sie muss neuer als der 23. Oktober sein) und fügen Sie `shortcuts-inhibit` zur Plugin-Liste in Ihrer Wayfire-Konfiguration hinzu. Sonst funktioniert die Eingabeerfassung nicht.
- **Windows.** Der Mauszeiger ist unsichtbar, wenn Eingaben an ein Windows-System gesendet werden und an diesem Rechner keine echte Maus angeschlossen ist.
- **Computer anordnen.** Die Anordnungsfläche, der Wechsel über mehrere Computer und die Hintergrundkacheln wurden unter Linux noch nicht getestet und funktionieren dort möglicherweise nicht wie beschrieben. Die übrigen Grenzen der Anordnung stehen unter [Computer anordnen](/docs/arranging-computers/#limits).
- **Lange Texte.** Das Kopieren von Text, der länger als ein paar Kilobyte ist, ist neu. Bisher wurde es nur auf macOS getestet, noch nicht unter Windows oder Linux, und unter Linux gelten einige eigene Grenzen; siehe [Lange Texte](/docs/clipboard-sync/#long-text).
- **Dateien.** Die Grenzen beim Kopieren und Ziehen von Dateien stehen unter [Dateien kopieren und ziehen](/docs/copying-files/).

## Smartphones und Tablets

RoamKey ist Desktop-Software für macOS, Windows und Linux. Es gibt keine Version für Smartphones oder Tablets.

## Erfassungs- und Wiedergabe-Backends

Um Ereignisse zu senden, braucht ein Computer ein Eingabeerfassungs-Backend. Um Ereignisse zu empfangen, braucht er ein Eingabewiedergabe-Backend und ein Eingabeerfassungs-Backend. RoamKey wählt anhand der aktiven Desktop-Umgebung oder des Compositors automatisch ein passendes Backend.

### Eingabewiedergabe

| Desktop | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Ja | | | | | |
| Wayland (KDE) | | Ja | Ja | | | |
| Wayland (GNOME) | | Ja | Ja | | | |
| Windows | | | | Ja | | |
| macOS | | | | | Ja | |
| X11 | | | | | | Ja |

- `wlroots` verwendet die Protokolle [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) und [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). Die meisten wlroots-basierten Compositoren haben sie.
- `libei` verwendet [libei](https://gitlab.freedesktop.org/libinput/libei). Es ist unter GNOME 45 oder neuer und KDE Plasma 6.1 oder neuer verfügbar.
- `xdp` verwendet das [freedesktop-Remote-Desktop-Portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Es ist unter GNOME und Plasma verfügbar.
- `x11`, `windows` und `macos` sind die Backends für X11-Sitzungen, Windows und macOS.

### Eingabeerfassung

| Desktop | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Ja | | | | |
| Wayland (KDE) | Ja | Ja | | | |
| Wayland (GNOME) | | Ja | | | |
| Windows | | | Ja | | |
| macOS | | | | Ja | |
| X11 | | | | | Noch nicht |

- `layer-shell` erzeugt an den Rändern der Displays ein ein Pixel breites Fenster, um den Zeiger zu erfassen, mit dem [Layer-Shell-Protokoll](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` verwendet [libei](https://gitlab.freedesktop.org/libinput/libei). Es ist unter GNOME 45 oder neuer und KDE Plasma 6.1 oder neuer verfügbar.
- `windows` und `macos` sind die Backends für die Eingabeerfassung unter Windows und macOS.
- Die Erfassung mit `x11` ist noch nicht verfügbar; daran wird gearbeitet.
- Unter Hyprland bevorzugt RoamKey automatisch die Erfassung mit `layer-shell`, weil das Ein- und Ausstecken von Monitoren dort die Erfassung über das Portal stören kann. Eine ausdrückliche Backend-Wahl hat weiterhin Vorrang.
- Computer mit der aktuellen Version tauschen ihr vollständiges Monitor-Layout aus. Das Betreten eines Bildschirms, das Zurückkehren und das Platzieren des Zeigers folgen dann den echten äußeren Rändern, auch wenn die Monitore versetzt sind oder bei negativen Koordinaten liegen. Ältere Gegenstellen verwenden weiterhin ein Rechteck um alle Displays.
- Gibt RoamKey bei `layer-shell` den Zeiger als lokalen Ausweg an diesen Computer zurück, setzt es den Zeiger nach dem Aufheben der Zeigersperre an den aktuellen Displayrand, sofern der Compositor virtuelle Zeigereingaben hat. Andere Compositoren verwenden den Positionshinweis der Zeigersperre.

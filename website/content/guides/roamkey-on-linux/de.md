---
title: "RoamKey unter Linux verwenden: Wayland, X11 und Bauen aus dem Quellcode"
description: Was RoamKey unter Linux mit Wayland und mit X11 leistet, was dort noch nicht funktioniert und wie Sie es aus dem Quellcode bauen, da es kein Paket gibt.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Der Titel dieser Anleitung neben dem RoamKey-Logo
topic: t005
product: 0.19.5
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey läuft unter Linux, aber es gibt noch kein Paket, daher bauen Sie es aus dem Quellcode. Unter Wayland kann ein Linux-Computer andere Computer steuern und gesteuert werden. Unter X11 kann er nur gesteuert werden. Text aus der Zwischenablage funktioniert. Das Kopieren von Dateien wird unter Linux noch nicht unterstützt, und das Anordnen mehrerer Computer wurde dort nicht getestet.

## Was unter Linux funktioniert

| Funktion | Unter Linux |
| --- | --- |
| Andere Computer steuern | Unter Wayland; nicht unter X11 |
| Gesteuert werden | Unter Wayland und X11 |
| Text aus der Zwischenablage | Ja |
| Dateien kopieren und ziehen | Noch nicht |
| Mehrere Computer anordnen | Noch nicht getestet |
| Installer oder Paket | Keines; aus dem Quellcode bauen |

Dieselbe Tabelle für alle drei Systeme steht unter [Betriebssystem-Unterstützung](/docs/os-support/).

![Eine Tastatur und eine Maus am Windows-Computer in der Mitte steuern auch einen Mac-Laptop und einen Linux-Computer; eine Anordnung mehrerer Computer mit Linux ist noch nicht getestet](/media/three-systems.webp)

## Unter Wayland

Diese Desktops werden unterstützt:

- GNOME 45 oder neuer
- KDE Plasma 6.1 oder neuer
- Die meisten Compositoren auf Basis von wlroots, darunter Sway 1.8 oder neuer, Hyprland und Wayfire

RoamKey wählt je nach Desktop selbst, wie es Eingaben liest und wiedergibt. Unter GNOME und KDE Plasma verwendet es libei, und zum Wiedergeben von Eingaben kann es auch das `RemoteDesktop`-Portal des Desktops nutzen. Auf wlroots-Compositoren nutzt es das Layer-Shell-Protokoll zum Lesen der Eingaben und die virtuellen Zeiger- und Tastaturprotokolle von wlroots zum Wiedergeben.

Drei bekannte Probleme:

- **Zusatztasten auf wlroots-Compositoren.** Ein wlroots-Compositor ohne libei-Unterstützung behandelt als gesteuerter Computer die Zusatztasten Strg, Umschalt, Alt und Super nur, wenn der sendende Computer das Layer-Shell-Verfahren verwendet. Bei einem anderen Sender funktionieren diese Tasten nicht.
- **Wayfire.** Verwenden Sie eine aktuelle Version und fügen Sie `shortcuts-inhibit` zur Plugin-Liste in der Wayfire-Konfiguration hinzu. Ohne das kann RoamKey keine Eingaben lesen.
- **Mehrere Computer anordnen.** Die Anordnungsfläche, der Wechsel über mehrere Computer hintereinander und die Hintergrundkacheln wurden unter Linux nicht getestet. Sie funktionieren dort möglicherweise nicht wie beschrieben.

## Unter X11

Unter X11 kann RoamKey Eingaben wiedergeben, aber nicht lesen. In der Praxis kann ein X11-Computer von einem Hauptcomputer gesteuert werden, der macOS, Windows oder Linux unter Wayland ausführt, und seine eigene Tastatur und Maus können nicht zu anderen Computern wechseln. Das Lesen von Eingaben unter X11 steht auf der Roadmap und ist nicht umgesetzt.

## Aus dem Quellcode bauen

RoamKey ist noch nicht in den Paketquellen von Arch, Fedora oder nixpkgs. Sie brauchen Rust und die Entwicklungspakete von GTK 4 und libadwaita. Dann baut und installiert es ein einziger Befehl:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Das Programm landet in `~/.cargo/bin`. Die Paketnamen für Debian und Ubuntu, Arch, Fedora und Nix stehen unter [Aus dem Quellcode bauen](/docs/building-from-source/).

## Nach dem Bauen

- **Starten.** Führen Sie `roamkey` aus. Das Fenster öffnet sich, und die Schritte sind dieselben wie auf den anderen Systemen: siehe [Erste Schritte](/docs/getting-started/).
- **Firewall.** RoamKey verwendet den UDP-Port 4252, es sei denn, Sie haben einen anderen gewählt, und für lange Texte dieselbe Portnummer über TCP. Führen Sie `sudo roamkey firewall` aus. Bei ufw oder firewalld fügt der Befehl die Regel selbst hinzu; bei nftables oder iptables gibt er den nötigen Befehl nur aus, und Sie führen ihn selbst aus. Er öffnet nur UDP. Geben Sie für lange Texte dieselbe Portnummer auch über TCP selbst frei.
- **Beim Anmelden starten.** RoamKey trägt sich selbst für den Start beim Anmelden ein, mit einer Datei in `~/.config/autostart/`. Eine Kopie, die aus dem Verzeichnis `target` eines Quellcode-Checkouts läuft, wird nie eingetragen.
- **Ohne Fenster.** `roamkey daemon` führt RoamKey im Hintergrund aus, zum Beispiel als systemd-Benutzerdienst. Siehe [Befehlszeile](/docs/command-line/).
- **Einstellungen und Protokolle.** Die Konfigurationsdatei ist `~/.config/roamkey/config.toml`, und das Protokoll liegt in `~/.local/state/roamkey/`. Siehe [Konfiguration](/docs/configuration/).

## Was noch nicht funktioniert

- **Dateien.** Ein Linux-Computer nimmt nicht am Kopieren oder Ziehen von Dateien teil. Tastatur, Maus und Text aus der Zwischenablage funktionieren wie gewohnt. In den Einstellungen der anderen Computer lassen sich **Dateien senden** und **Dateien empfangen** für einen Linux-Computer nicht verwenden: Sie sind ausgegraut.
- **Lange Texte, noch nicht getestet.** Das Kopieren von Text, der länger als ein paar Kilobyte ist, ist neu und wurde unter Linux noch nicht getestet. Außerdem gelten einige Grenzen nur unter Linux. Sie stehen unter [Zwischenablage-Synchronisierung](/docs/clipboard-sync/#long-text).
- **Hauptcomputer unter X11 sein.** Siehe oben.
- **Ein Paket.** Es gibt noch kein Linux-Paket, und RoamKey aktualisiert sich nicht selbst. Zum Aktualisieren beenden Sie RoamKey, bauen die neue Version und installieren sie über die alte. Verwenden Sie auf allen Computern dieselbe Version.
- **Einige Texte in Ihrer Sprache.** Der Desktop-Eintrag existiert nur auf Englisch, Deutsch und vereinfachtem Chinesisch.

Mehrere Teile von RoamKey wurden unter Linux noch nicht getestet. Funktioniert auf Ihrem Desktop etwas nicht, [öffnen Sie ein Issue auf GitHub](https://github.com/xanto-ai/roamkey/issues) und nennen Sie Ihre Distribution, Ihren Desktop und ob die Sitzung Wayland oder X11 ist. Berichte von Linux-Desktops helfen derzeit am meisten.

---
title: "RoamKey op macOS, Windows en Linux: wat werkt waar"
description: Welke systemen en Linux-bureaubladen RoamKey ondersteunt, wat elk kan, de bekende problemen en de backend die RoamKey op elk bureaublad gebruikt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: De titel van deze pagina over ondersteunde systemen, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey draait op macOS, Windows en Linux. macOS en Windows hebben installatieprogramma’s; Linux wordt vanuit de broncode gebouwd. Op Linux kan een computer onder de ondersteunde Wayland-bureaubladen de hoofdcomputer zijn, maar onder X11 kan hij alleen bestuurd worden. Bestanden kopiëren werkt op macOS en Windows en wordt op Linux nog niet ondersteund. Er is geen versie voor telefoons of tablets.

## Wat werkt waar

| Functie | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Andere computers besturen | Ja | Ja | Wayland; niet X11 |
| Bestuurd worden | Ja | Ja | Wayland en X11 |
| Klembordtekst | Ja | Ja | Ja |
| Bestanden kopiëren en slepen | Ja | Nieuw, moet nog getest worden | Nog niet |
| Meerdere computers schikken | Ja | Ja | Nog niet getest |

Klembordsynchronisatie omvat platte tekst tot 100 MiB per keer kopiëren, en bestanden. Afbeeldingen en opgemaakte tekst worden niet gesynchroniseerd.

![Eén toetsenbord en muis, aangesloten op de Windows-computer in het midden, besturen ook een Mac-laptop en een Linux-computer; een opstelling van meerdere computers met Linux erbij is nog niet getest](/media/three-systems.webp)

## Ondersteunde systemen en bureaubladen

- **macOS**: het installatieprogramma vereist Apple silicon en macOS 15 of hoger. Bouw RoamKey op een Intel-Mac vanuit de broncode.
- **Windows**: het installatieprogramma vereist 64-bits Windows 10 of hoger.
- **Linux**: GNOME 45 of hoger, KDE Plasma 6.1 of hoger en de meeste compositors op basis van wlroots, waaronder Sway 1.8 of hoger, Hyprland en Wayfire. Er is nog geen Linux-pakket; zie [RoamKey bouwen vanuit de broncode](/docs/building-from-source/).

Installeren wordt beschreven in [RoamKey installeren](/docs/installation/).

## Bekende problemen

- **X11** heeft momenteel alleen invoeremulatie. Een computer onder X11 kan alleen aan de ontvangende kant worden gebruikt: hij kan bestuurd worden, maar kan geen andere computers besturen.
- **Sway en andere compositors op basis van wlroots.** Compositors zonder libei aan de ontvangende kant verwerken momenteel geen modifiergebeurtenissen aan de clientzijde. De toetsen Ctrl, Shift, Alt en Super werken dan niet als de verzendende computer de backend `layer-shell` niet gebruikt.
- **Wayfire.** Gebruik een recente versie van [Wayfire](https://github.com/WayfireWM/wayfire) (hij moet nieuwer zijn dan 23 oktober) en voeg `shortcuts-inhibit` toe aan de lijst met plug-ins in je Wayfire-configuratie. Anders werkt het vastleggen van invoer niet.
- **Windows.** De muisaanwijzer is onzichtbaar als invoer naar een Windows-systeem wordt gestuurd en er geen echte muis op die machine is aangesloten.
- **Computers schikken.** Het canvas, het oversteken van meerdere computers en de tegels met achtergrond zijn op Linux nog niet getest en werken daar mogelijk niet zoals beschreven. De andere beperkingen van de opstelling staan in [Schik je computers](/docs/arranging-computers/#limits).
- **Lange tekst.** Het kopiëren van tekst die langer is dan een paar kilobyte, is nieuw. Tot nu toe is het alleen op macOS getest, nog niet op Windows of Linux, en op Linux heeft het enkele eigen beperkingen; zie [Lange tekst](/docs/clipboard-sync/#long-text).
- **Bestanden.** De beperkingen van het kopiëren en slepen van bestanden staan in [Bestanden kopiëren en slepen](/docs/copying-files/).

## Telefoons en tablets

RoamKey is bureaubladsoftware voor macOS, Windows en Linux. Er is geen versie voor telefoons of tablets.

## Backends voor capture en emulatie

Om gebeurtenissen te versturen, heeft een computer een backend voor het vastleggen van invoer (capture) nodig. Om gebeurtenissen te ontvangen, heeft hij een backend voor invoeremulatie en een backend voor het vastleggen van invoer nodig. RoamKey kiest automatisch een geschikte backend, op basis van de actieve bureaubladomgeving of compositor.

### Invoeremulatie

| Bureaublad | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Ja | | | | | |
| Wayland (KDE) | | Ja | Ja | | | |
| Wayland (GNOME) | | Ja | Ja | | | |
| Windows | | | | Ja | | |
| macOS | | | | | Ja | |
| X11 | | | | | | Ja |

- `wlroots` gebruikt de protocollen [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) en [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). De meeste compositors op basis van wlroots hebben ze.
- `libei` gebruikt [libei](https://gitlab.freedesktop.org/libinput/libei). Het is beschikbaar op GNOME 45 of hoger en KDE Plasma 6.1 of hoger.
- `xdp` gebruikt de [freedesktop remote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Het is beschikbaar op GNOME en Plasma.
- `x11`, `windows` en `macos` zijn de backends voor X11-sessies, Windows en macOS.

### Invoer vastleggen

| Bureaublad | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Ja | | | | |
| Wayland (KDE) | Ja | Ja | | | |
| Wayland (GNOME) | | Ja | | | |
| Windows | | | Ja | | |
| macOS | | | | Ja | |
| X11 | | | | | Nog niet |

- `layer-shell` maakt een venster van één pixel breed aan de randen van de schermen om de aanwijzer vast te leggen, met het [layer-shell-protocol](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` gebruikt [libei](https://gitlab.freedesktop.org/libinput/libei). Het is beschikbaar op GNOME 45 of hoger en KDE Plasma 6.1 of hoger.
- `windows` en `macos` zijn de backends voor het vastleggen van invoer op Windows en macOS.
- `x11`-capture is nog niet beschikbaar; er wordt aan gewerkt.
- Op Hyprland geeft RoamKey automatisch de voorkeur aan `layer-shell`-capture, omdat het aansluiten of loskoppelen van monitoren daar het vastleggen via de portal kan verstoren. Een expliciet gekozen backend gaat nog steeds voor.
- Computers met de huidige versie wisselen hun volledige monitorindeling uit. Een scherm betreden, ervan terugkeren en de aanwijzer plaatsen volgen dan de echte buitenranden, ook als de monitoren getrapt staan of op negatieve coördinaten liggen. Oudere computers blijven een rechthoek om alle schermen gebruiken.
- Als RoamKey op `layer-shell` de aanwijzer als lokale terugval aan deze computer teruggeeft, plaatst het de aanwijzer aan de rand van het huidige scherm nadat het de vergrendeling van de aanwijzer heeft opgeheven, als de compositor virtuele-aanwijzerinvoer heeft. Andere compositors gebruiken de positietip van de aanwijzervergrendeling.

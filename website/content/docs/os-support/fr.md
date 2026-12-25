---
title: "RoamKey sous macOS, Windows et Linux : ce qui fonctionne où"
description: Quels systèmes et quels bureaux Linux RoamKey prend en charge, ce que chacun peut faire, les problèmes connus et le backend que RoamKey utilise sur chaque bureau.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur les systèmes pris en charge, à côté du logo RoamKey sur fond sombre
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey fonctionne sous macOS, Windows et Linux. macOS et Windows ont des installateurs ; Linux se compile depuis les sources. Sous Linux, un ordinateur peut être l’ordinateur principal avec les bureaux Wayland pris en charge, mais sous X11 il ne peut être que contrôlé. La copie de fichiers fonctionne sous macOS et Windows et n’est pas encore prise en charge sous Linux. Il n’existe pas de version pour téléphones ou tablettes.

## Ce qui fonctionne où

| Fonction | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Contrôler d’autres ordinateurs | Oui | Oui | Wayland ; pas X11 |
| Être contrôlé | Oui | Oui | Wayland et X11 |
| Texte du presse-papiers | Oui | Oui | Oui |
| Copier et glisser des fichiers | Oui | Nouveau, à tester | Pas encore |
| Disposer plusieurs ordinateurs | Oui | Oui | Pas encore testé |

La synchronisation du presse-papiers couvre le texte brut jusqu’à 100 Mio par copie, et les fichiers. Les images et le texte enrichi ne sont pas synchronisés.

![Un seul clavier et une seule souris, branchés sur l’ordinateur Windows au milieu, contrôlent aussi un Mac portable et un ordinateur Linux ; une disposition de plusieurs ordinateurs avec Linux n’a pas encore été testée](/media/three-systems.webp)

## Systèmes et bureaux pris en charge

- **macOS** : l’installateur exige Apple silicon et macOS 15 ou ultérieur. Sur un Mac Intel, compilez RoamKey depuis les sources.
- **Windows** : l’installateur exige Windows 10 ou ultérieur en 64 bits.
- **Linux** : GNOME 45 ou ultérieur, KDE Plasma 6.1 ou ultérieur, et la plupart des compositeurs basés sur wlroots, dont Sway 1.8 ou ultérieur, Hyprland et Wayfire. Il n’existe pas encore de paquet Linux ; voir [Compiler RoamKey depuis les sources](/docs/building-from-source/).

L’installation est décrite dans [Installer RoamKey](/docs/installation/).

## Problèmes connus

- **X11** n’a pour l’instant que l’émulation de saisie. Un ordinateur sous X11 ne peut servir que côté réception : il peut être contrôlé, mais il ne peut pas en contrôler d’autres.
- **Sway et autres compositeurs basés sur wlroots.** Les compositeurs sans libei côté réception ne gèrent actuellement pas les événements de touches modificatrices côté client. Les touches Ctrl, Maj, Alt et Super ne fonctionnent alors pas quand l’ordinateur émetteur n’utilise pas le backend `layer-shell`.
- **Wayfire.** Utilisez une version récente de [Wayfire](https://github.com/WayfireWM/wayfire) (elle doit être postérieure au 23 octobre) et ajoutez `shortcuts-inhibit` à la liste des modules de votre configuration Wayfire. Sinon, la capture de la saisie ne fonctionne pas.
- **Windows.** Le curseur de la souris est invisible quand on envoie la saisie vers un système Windows s’il n’y a pas de vraie souris branchée à cette machine.
- **Disposition des ordinateurs.** La zone de disposition, le passage par plusieurs ordinateurs et les vignettes avec fond d’écran n’ont pas encore été testés sous Linux et peuvent ne pas y fonctionner comme décrit. Les autres limites de la disposition sont dans [Disposer vos ordinateurs](/docs/arranging-computers/#limits).
- **Longs textes.** La copie de textes de plus de quelques kilo-octets est nouvelle. Jusqu’ici, elle n’a été testée que sous macOS, pas encore sous Windows ni sous Linux, et elle a quelques limites propres sous Linux ; voir [Longs textes](/docs/clipboard-sync/#long-text).
- **Fichiers.** Les limites de la copie et du glissement de fichiers sont dans [Copier et glisser des fichiers](/docs/copying-files/).

## Téléphones et tablettes

RoamKey est un logiciel de bureau pour macOS, Windows et Linux. Il n’existe pas de version pour téléphones ou tablettes.

## Backends de capture et d’émulation

Pour envoyer des événements, un ordinateur a besoin d’un backend de capture de la saisie. Pour en recevoir, il a besoin d’un backend d’émulation de la saisie et d’un backend de capture de la saisie. RoamKey choisit automatiquement un backend adapté, selon l’environnement de bureau ou le compositeur actif.

### Émulation de la saisie

| Bureau | wlroots | libei | portail remote-desktop | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Oui | | | | | |
| Wayland (KDE) | | Oui | Oui | | | |
| Wayland (GNOME) | | Oui | Oui | | | |
| Windows | | | | Oui | | |
| macOS | | | | | Oui | |
| X11 | | | | | | Oui |

- `wlroots` utilise les protocoles [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) et [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). La plupart des compositeurs basés sur wlroots les ont.
- `libei` utilise [libei](https://gitlab.freedesktop.org/libinput/libei). Il est disponible sous GNOME 45 ou ultérieur et KDE Plasma 6.1 ou ultérieur.
- `xdp` utilise le [portail remote-desktop de freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Il est disponible sous GNOME et Plasma.
- `x11`, `windows` et `macos` sont les backends pour les sessions X11, Windows et macOS.

### Capture de la saisie

| Bureau | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Oui | | | | |
| Wayland (KDE) | Oui | Oui | | | |
| Wayland (GNOME) | | Oui | | | |
| Windows | | | Oui | | |
| macOS | | | | Oui | |
| X11 | | | | | Pas encore |

- `layer-shell` crée une fenêtre d’un pixel de large sur les bords des écrans pour capturer le curseur, avec le [protocole layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` utilise [libei](https://gitlab.freedesktop.org/libinput/libei). Il est disponible sous GNOME 45 ou ultérieur et KDE Plasma 6.1 ou ultérieur.
- `windows` et `macos` sont les backends de capture de la saisie sous Windows et macOS.
- La capture `x11` n’est pas encore disponible ; elle est en cours de développement.
- Sous Hyprland, RoamKey préfère automatiquement la capture `layer-shell`, car le branchement à chaud d’un écran peut y perturber la capture par le portail. Un choix explicite de backend reste prioritaire.
- Les ordinateurs qui exécutent la version actuelle échangent la disposition complète de leurs écrans. L’entrée sur un écran, le retour depuis celui-ci et le placement du curseur suivent alors les vrais bords extérieurs, y compris quand les écrans sont décalés ou situés à des coordonnées négatives. Les anciens ordinateurs continuent d’utiliser un rectangle autour de tous les écrans.
- Avec `layer-shell`, quand RoamKey rend le pointeur à cet ordinateur comme solution locale de repli, il place le curseur au bord actuel de l’écran après avoir libéré le verrouillage du pointeur, si le compositeur accepte la saisie par pointeur virtuel. Les autres compositeurs utilisent l’indication de position du verrouillage du pointeur.

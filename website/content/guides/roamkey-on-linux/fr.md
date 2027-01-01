---
title: "Utiliser RoamKey sous Linux : Wayland, X11 et compilation depuis les sources"
description: Ce que fait RoamKey sous Linux avec Wayland et avec X11, ce qui n’y fonctionne pas encore, et comment le compiler depuis les sources, faute de paquet.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Le titre de ce guide à côté du logo RoamKey
topic: t005
product: 0.19.5
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey fonctionne sous Linux, mais il n’existe pas encore de paquet : vous le compilez donc depuis les sources. Sous Wayland, un ordinateur Linux peut contrôler d’autres ordinateurs et être contrôlé. Sous X11, il ne peut être que contrôlé. Le texte du presse-papiers fonctionne. La copie de fichiers n’est pas encore prise en charge sous Linux, et la disposition de plusieurs ordinateurs n’y a pas été testée.

## Ce qui fonctionne sous Linux

| Fonction | Sous Linux |
| --- | --- |
| Contrôler d’autres ordinateurs | Sous Wayland ; pas sous X11 |
| Être contrôlé | Sous Wayland et X11 |
| Texte du presse-papiers | Oui |
| Copier et glisser des fichiers | Pas encore |
| Disposer plusieurs ordinateurs | Pas encore testé |
| Installateur ou paquet | Aucun ; compilation depuis les sources |

Le même tableau pour les trois systèmes est dans [Prise en charge des systèmes](/docs/os-support/).

![Un seul clavier et une seule souris, branchés sur l’ordinateur Windows au milieu, contrôlent aussi un Mac portable et un ordinateur Linux ; une disposition de plusieurs ordinateurs avec Linux n’a pas encore été testée](/media/three-systems.webp)

## Sous Wayland

Ces bureaux sont pris en charge :

- GNOME 45 ou ultérieur
- KDE Plasma 6.1 ou ultérieur
- La plupart des compositeurs basés sur wlroots, dont Sway 1.8 ou ultérieur, Hyprland et Wayfire

RoamKey choisit lui-même comment lire et rejouer la saisie, selon le bureau. Sous GNOME et KDE Plasma, il utilise libei, et pour rejouer la saisie il peut aussi utiliser le portail `RemoteDesktop` du bureau. Sur les compositeurs wlroots, il utilise le protocole layer-shell pour lire la saisie et les protocoles de pointeur et de clavier virtuels de wlroots pour la rejouer.

Trois problèmes connus :

- **Touches modificatrices sur les compositeurs wlroots.** Un compositeur wlroots sans prise en charge de libei, quand il est l’ordinateur contrôlé, ne gère les touches modificatrices Ctrl, Maj, Alt et Super que si l’ordinateur qui envoie la saisie utilise la méthode layer-shell. Avec un autre émetteur, ces touches ne fonctionnent pas.
- **Wayfire.** Utilisez une version récente, et ajoutez `shortcuts-inhibit` à la liste des modules de la configuration de Wayfire. Sans cela, RoamKey ne peut pas lire la saisie.
- **Disposition de plusieurs ordinateurs.** La zone de disposition, le passage par plusieurs ordinateurs de suite et les vignettes avec fond d’écran n’ont pas été testés sous Linux. Ils peuvent ne pas y fonctionner comme décrit.

## Sous X11

Sous X11, RoamKey peut rejouer la saisie mais ne peut pas la lire. En pratique, un ordinateur X11 peut être contrôlé par un ordinateur principal sous macOS, Windows ou Linux avec Wayland, et son propre clavier et sa propre souris ne peuvent pas passer sur d’autres ordinateurs. La lecture de la saisie sous X11 est prévue dans la feuille de route et n’est pas réalisée.

## Le compiler depuis les sources

RoamKey n’est pas encore dans les dépôts de paquets d’Arch, de Fedora ni de nixpkgs. Il vous faut Rust et les paquets de développement de GTK 4 et de libadwaita. Une seule commande le compile ensuite et l’installe :

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Le programme se retrouve dans `~/.cargo/bin`. Les noms de paquets pour Debian et Ubuntu, Arch, Fedora et Nix sont dans [Compiler depuis les sources](/docs/building-from-source/).

## Après la compilation

- **Le lancer.** Exécutez `roamkey`. La fenêtre s’ouvre, et les étapes sont les mêmes que sur les autres systèmes : voir [Premiers pas](/docs/getting-started/).
- **Pare-feu.** RoamKey utilise le port UDP 4252, sauf si vous en avez choisi un autre, et le même numéro de port en TCP pour les longs textes. Exécutez `sudo roamkey firewall`. Avec ufw ou firewalld, la commande ajoute la règle elle-même ; avec nftables ou iptables, elle affiche seulement la commande à exécuter, et vous la lancez vous-même. Elle n’ouvre que l’UDP. Pour les longs textes, autorisez aussi vous-même le même numéro de port en TCP.
- **Démarrage à l’ouverture de session.** RoamKey s’enregistre pour démarrer à l’ouverture de session, avec un fichier dans `~/.config/autostart/`. Une copie lancée depuis le répertoire `target` d’une copie des sources n’est jamais enregistrée.
- **Sans fenêtre.** `roamkey daemon` fait tourner RoamKey en arrière-plan, par exemple comme service utilisateur systemd. Voir [Ligne de commande](/docs/command-line/).
- **Réglages et journaux.** Le fichier de configuration est `~/.config/roamkey/config.toml`, et le journal est dans `~/.local/state/roamkey/`. Voir [Configuration](/docs/configuration/).

## Ce qui ne fonctionne pas encore

- **Fichiers.** Un ordinateur Linux ne participe pas à la copie ni au glissement de fichiers. Le clavier, la souris et le texte du presse-papiers fonctionnent comme d’habitude. Dans les réglages des autres ordinateurs, **Envoyer des fichiers** et **Recevoir des fichiers** ne sont pas utilisables pour un ordinateur Linux : ils sont grisés.
- **Longs textes, pas encore testés.** La copie de textes de plus de quelques kilo-octets est nouvelle et n’a pas encore été testée sous Linux. Elle a aussi quelques limites qui ne concernent que Linux. Elles sont listées dans [Synchronisation du presse-papiers](/docs/clipboard-sync/#long-text).
- **Être l’ordinateur principal sous X11.** Voir plus haut.
- **Un paquet.** Il n’existe pas encore de paquet Linux, et RoamKey ne se met pas à jour tout seul. Pour mettre à jour, quittez RoamKey, compilez la nouvelle version et installez-la par-dessus l’ancienne. Utilisez la même version sur tous les ordinateurs.
- **Certains textes dans votre langue.** L’entrée de bureau n’existe qu’en anglais, en allemand et en chinois simplifié.

Plusieurs parties de RoamKey n’ont pas encore été testées sous Linux. Si quelque chose ne fonctionne pas sur votre bureau, [ouvrez un ticket sur GitHub](https://github.com/xanto-ai/roamkey/issues) en indiquant votre distribution, votre bureau et si la session est Wayland ou X11. Les retours des bureaux Linux sont ce qui aide le plus en ce moment.

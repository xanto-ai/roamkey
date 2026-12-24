---
title: Comparaison de RoamKey et de Lan Mouse
description: RoamKey est une version modifiée de Mousehop, un fork de Lan Mouse. Ce que les deux programmes ont en commun, où ils diffèrent et lequel convient à quel bureau.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey et Lan Mouse ont les mêmes racines : RoamKey est une version modifiée de Mousehop, lui-même un fork de lan-mouse[^roamkey]. RoamKey n’est affilié à aucun de ces deux projets ni approuvé par eux, et ne peut pas se connecter à eux. La principale différence tient à ce qui a été ajouté par-dessus. RoamKey trouve lui-même les ordinateurs, en dispose autant que vous voulez dans une zone de disposition, et synchronise le texte du presse-papiers et les fichiers ; Lan Mouse a des paquets dans plusieurs distributions Linux et ne prend pas encore en charge le presse-papiers[^lmreadme]. Lan Mouse s’adresse à ceux qui veulent le projet d’origine, surtout sous Linux. RoamKey s’adresse aux bureaux mixtes de Mac et de PC Windows qui ont aussi besoin du copier-coller.

## Ce que les deux ont en commun

Les deux sont des logiciels libres sous GPL, version 3[^lmlicense]. Les deux chiffrent la saisie du clavier et de la souris avec DTLS, et le README de Lan Mouse porte la même remarque que le guide de RoamKey : il n’existe actuellement aucune parade contre les attaques par canal auxiliaire temporel[^lmreadme]. Les deux listent les mêmes bureaux Linux, et dans les deux un ordinateur Linux sous X11 ne peut être que du côté de la réception[^lmreadme]. Les deux ont une interface en ligne de commande et un mode en arrière-plan[^lmreadme].

## Côte à côte

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. | Libre et gratuit. Le fichier de licence est la GNU GPL version 3[^lmlicense], et `Cargo.toml` indique `GPL-3.0-or-later`[^lmcargo]. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources : GNOME 45 ou ultérieur, KDE Plasma 6.1 ou ultérieur et la plupart des compositeurs basés sur wlroots. Sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | GNOME >= 45 ; KDE Plasma >= 6.1 ; la plupart des compositeurs basés sur wlroots, dont Sway (>= 1.8), Hyprland et Wayfire ; Windows ; macOS. X11 n’a que l’émulation de saisie : il ne peut donc être que du côté de la réception. Le README dit que l’application macOS n’est pas notarisée par Apple. Il nomme aussi une application de démonstration pour Android et iOS d’un autre auteur, utilisable comme télécommande[^lmreadme]. Versions minimales de Windows et de macOS : Non vérifié. |
| Compte ou matériel particulier | Aucun compte. L’ordinateur principal est celui auquel le clavier et la souris sont branchés. | Si un compte est nécessaire : Non vérifié. Une connexion s’établit en autorisant l’empreinte du certificat de l’autre ordinateur, avec **Authorize** dans l’interface[^lmreadme]. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 4 Kio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Le presse-papiers n’est pas encore pris en charge : « Clipboard support » est un point ouvert de la feuille de route dans le README[^lmreadme]. Transfert de fichiers : Non vérifié ; le README ne le mentionne pas. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. | Tout le trafic réseau est chiffré, avec l’implémentation DTLS de WebRTC.rs[^lmreadme]. |
| Configuration | Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; cliquez sur **Autoriser** pour chacun. Faites glisser les vignettes de n’importe quel côté, en nombre quelconque. L’ajout d’un ordinateur par adresse IP est la solution de repli. | Dans l’interface, cliquez sur **Add** et saisissez le nom d’hôte de l’autre ordinateur ; l’ordinateur récepteur autorise l’empreinte. Un fichier de configuration, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, a les positions gauche, droite, haut et bas. Il existe une interface en ligne de commande et un mode en arrière-plan, `lan-mouse daemon`. Le port UDP 4242, ou celui que vous choisissez, doit être ouvert dans le pare-feu[^lmreadme]. Détection automatique : Non vérifié. |
| Maintenance | La version 0.19.0, sortie le 2026-12-22, est la première version publique. | Le 2026-12-24 à 15:23 UTC, la dernière version sur GitHub était la v0.11.0, publiée le 2026-06-12[^lmlatest] ; la précédente, la v0.10.0, date du 2024-11-07[^lmreleases]. Le dépôt a aussi une étiquette v0.12.0[^lmtags], sur un commit du 2026-12-24, 12:48 UTC, avec le message « chore: Release »[^lmcommits], et crates.io affichait 0.12.0 comme version stable la plus récente[^lmcrates]. À ce moment-là, la liste des versions sur GitHub ne contenait pas la v0.12.0[^lmreleases]. Le dépôt n’est pas archivé, et son dernier push date du 2026-12-24[^lmrepo]. |

## Quand Lan Mouse est le meilleur choix

- **Vous voulez un paquet pour Linux.** Lan Mouse est dans le dépôt officiel d’Arch, dans nixpkgs et dans le dépôt Terra pour Fedora, et sous Windows il peut s’installer avec winget[^lmreadme]. RoamKey n’a pas encore de paquet Linux et se compile depuis les sources.
- **Linux est votre système principal.** Lan Mouse couvre de nombreux bureaux Linux, en particulier les compositeurs basés sur wlroots comme Sway et Hyprland, et son README décrit un service systemd[^lmreadme]. RoamKey liste les mêmes bureaux, mais ses parties les plus récentes y ont des limites : la copie de fichiers n’est pas encore prise en charge sous Linux, et la disposition de plusieurs ordinateurs n’y a pas été testée.
- **Vous voulez le projet d’origine.** Lan Mouse est l’endroit où ce code est né, et son dépôt a une nouvelle étiquette, v0.12.0, sur un commit du jour où nous avons vérifié[^lmtags][^lmcommits]. RoamKey existe grâce à ce travail.
- **Vous n’avez pas besoin d’un presse-papiers partagé.** Si déplacer le pointeur et taper est tout ce que vous voulez, Lan Mouse le fait avec un chiffrement de tout le trafic[^lmreadme].

## Quand RoamKey est le meilleur choix

- **Vous voulez du copier-coller entre ordinateurs.** RoamKey synchronise le texte du presse-papiers, jusqu’à 4 Kio par copie, et copie des fichiers et des dossiers entre macOS et Windows. Dans Lan Mouse, la prise en charge du presse-papiers reste un point ouvert de la feuille de route[^lmreadme].
- **Vous ne voulez pas saisir de noms d’hôte.** Dans RoamKey, l’ordinateur principal trouve lui-même les autres ordinateurs sur le réseau local, et un nouvel ordinateur ne reçoit rien tant que vous n’avez pas cliqué sur **Autoriser**.
- **Vous voulez placer les ordinateurs librement.** RoamKey a une zone de disposition où vous faites glisser des vignettes de n’importe quel côté, et le pointeur peut traverser plusieurs ordinateurs de suite. Le fichier de configuration de Lan Mouse a quatre positions : gauche, droite, haut et bas[^lmreadme].
- **Vous utilisez un Mac.** L’application RoamKey pour macOS est signée avec un Developer ID et notarisée par Apple. Le README de Lan Mouse dit que son application macOS n’est pas notarisée[^lmreadme].
- **Vous voulez l’interface dans votre langue.** RoamKey existe en 18 langues et passe de l’une à l’autre sans redémarrage.

## Comment passer de l’un à l’autre

RoamKey ne peut pas se connecter à lan-mouse : tous les ordinateurs changent donc en même temps[^roamkey].

1. Installez RoamKey sur tous les ordinateurs : la [page de téléchargement](/download/) a les installateurs, et [Compiler depuis les sources](/docs/building-from-source/) couvre Linux.
2. Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris, puis sur **Autoriser** pour chacun des autres ; voir [Premiers pas](/docs/getting-started/).

RoamKey utilise son propre port, 4252 par défaut : UDP pour la saisie, et le même numéro en TCP pour les fichiers. Vérifiez la règle du pare-feu si vous en avez créé une à la main. [RoamKey sous Linux](/guides/roamkey-on-linux/) couvre Linux plus en détail, et [l’aperçu](/compare/software-kvm-overview/) présente les autres programmes.

[^roamkey]: README de RoamKey pour la version 0.19.0, section « Credits and license », <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Dépôt Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Dépôt Lan Mouse, fichier de licence, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Dépôt Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Interface GitHub, dernière version de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Interface GitHub, versions de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: Interface GitHub, étiquettes de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: Interface GitHub, commits de Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: Interface crates.io, le crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: Interface GitHub, dépôt Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.

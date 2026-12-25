---
title: Comparaison de RoamKey avec Input Leap et Barrier
description: Input Leap est archivé et Barrier n’est plus maintenu. Ce que couvrent les deux programmes, avec une source pour chaque affirmation, et ce que RoamKey fait autrement.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier et Input Leap sont des programmes libres et gratuits de la même famille : Barrier est un fork du code de Synergy 1.9[^breadme], et Input Leap est un fork de Barrier réalisé par les personnes qui maintenaient Barrier[^ilreadme]. La principale différence avec RoamKey aujourd’hui est la maintenance. Le dépôt d’Input Leap a été archivé le 26 juillet 2026 et est en lecture seule[^ilreadme], et les notes de Barrier v2.4.0 disent que Barrier n’est plus maintenu[^b240]. Les deux restent une option pour ceux qui les utilisent déjà ou qui ont des systèmes que les programmes plus récents ne couvrent pas. RoamKey s’adresse à ceux qui mettent en place quelque chose de nouveau sur des Mac, des PC Windows et des bureaux Linux Wayland actuels.

![RoamKey : Trois ordinateurs avec trois claviers et trois souris ; deux des ensembles quittent le bureau, et un seul suffit pour les trois ordinateurs](/media/one-desk.webp)

## Côte à côte

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. | Libre et gratuit. Le fichier de licence est la GNU GPL version 2 avec une exemption qui autorise OpenSSL[^illicense]. | Libre et gratuit. Le fichier de licence est la GNU GPL version 2 avec une exception OpenSSL[^blicense]. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources, pour les bureaux Wayland ; sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | Windows 10 et 11 ; macOS 10.12 et ultérieur ; Linux ; FreeBSD ; OpenBSD. Pas de Windows 32 bits[^ilreadme]. La prise en charge de Wayland est venue avec la v3.0.0, avec la remarque que XWayland ne fonctionnera pas correctement[^il300]. | Windows 7, 8, 8.1, 10 et 11 ; macOS, où l’interface exige 10.12 Sierra ou ultérieur ; Linux ; FreeBSD ; OpenBSD. Pas de Windows 32 bits. Wayland n’est pas pris en charge : « As of late 2021, there is no expected completion date for Wayland support »[^breadme]. |
| Compte ou matériel particulier | Aucun compte. L’ordinateur principal est celui auquel le clavier et la souris sont branchés. | Non vérifié. Les pages que nous avons lues ne mentionnent ni l’un ni l’autre. | Non vérifié. Les pages que nous avons lues ne mentionnent ni l’un ni l’autre. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 100 Mio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Le partage du presse-papiers est pris en charge, mais pas actuellement sous Linux avec Wayland. Le glisser-déposer ne fonctionne pas sous Linux[^ilreadme]. La v3.0.0 a ajouté une limite de taille du presse-papiers et, sous X11, une conversion lors de la copie et du collage d’images png, tiff, jpg et webp[^il300]. | Le partage du presse-papiers est pris en charge. Le glisser-déposer ne fonctionne pas sous Linux[^breadme]. La v2.4.0 a ajouté `--drop-target`, qui « improves drag and drop support on Windows when Barrier is being run as a portable app »[^b240]. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. | Non vérifié. Le README et les notes de version que nous avons lus ne disent pas si le chiffrement est activé par défaut. | Depuis la v2.4.0, le chiffrement est la valeur par défaut en ligne de commande : `--enable-crypto` est devenu la valeur par défaut et `--disable-crypto` le désactive. Les connexions SSL sont confirmées avec des empreintes SHA256. La vérification de l’identité des clients est désactivée par défaut[^b240]. |
| Configuration | Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; faites glisser chacun d’eux dans la disposition, à la place qu’il occupe sur votre bureau. | Sur le serveur, faites glisser un nouvel écran sur la grille ; les noms d’écran doivent correspondre exactement, majuscules et minuscules comprises. Sur le client, saisissez l’adresse IP du serveur, ou utilisez Bonjour ou la configuration automatique quand on vous le propose. `--config` charge un fichier de configuration[^ilreadme]. | Les mêmes étapes : écrans glissés sur une grille sur le serveur, adresse IP du serveur ou configuration automatique Bonjour sur le client, et `--config` pour un fichier de configuration[^breadme]. |
| Maintenance | Version 0.19.2, sortie le 2026-12-25. La première version publique était la 0.19.0, sortie le 2026-12-22. | La page du dépôt dit : "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Dernière version v3.0.3, publiée le 2025-06-13[^illatest]. Dernier commit sur la branche par défaut : 2025-11-27[^ilcommits]. | Les notes de la v2.4.0 disent : "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Dernière version v2.4.0, publiée le 2021-11-01[^blatest]. Dernier commit sur la branche par défaut : 2022-02-04[^bcommits]. Le dépôt lui-même n’est pas archivé[^brepo]. |

## Quand Input Leap ou Barrier est le meilleur choix

- **Ils fonctionnent déjà pour vous.** Si votre installation fonctionne aujourd’hui, rien ne vous force à changer. Avant de compter sur l’un ou l’autre pour des années, lisez l’avis d’archivage d’Input Leap[^ilreadme] et la note de maintenance de Barrier[^b240] citées dans le tableau.
- **Vous avez un système ancien.** Barrier liste Windows 7, 8 et 8.1[^breadme], et Input Leap liste macOS 10.12 et ultérieur[^ilreadme]. Les installateurs de RoamKey exigent Windows 10 ou ultérieur en 64 bits, ou macOS 15 ou ultérieur sur Apple silicon.
- **Vous utilisez FreeBSD ou OpenBSD.** Les deux programmes les listent[^ilreadme][^breadme]. RoamKey couvre macOS, Windows et Linux.
- **Vous voulez un paquet de votre distribution.** Le README de Barrier renvoie à une liste de paquets dans de nombreuses distributions[^breadme]. RoamKey n’a pas encore de paquet Linux et se compile depuis les sources.
- **Vous copiez des images sous X11.** Input Leap v3.0.0 a ajouté la conversion des images png, tiff, jpg et webp dans le presse-papiers sous X11[^il300]. RoamKey synchronise le texte brut et les fichiers, pas les images.

## Quand RoamKey est le meilleur choix

- **Vous voulez un programme avec une version récente.** RoamKey 0.19.2 est sorti le 2026-12-25. Pour l’état d’Input Leap et de Barrier, voir la ligne de maintenance ci-dessus[^ilreadme][^b240].
- **Votre bureau Linux utilise Wayland.** RoamKey peut contrôler et être contrôlé sous Wayland avec GNOME 45 ou ultérieur, KDE Plasma 6.1 ou ultérieur et la plupart des compositeurs basés sur wlroots, et le texte du presse-papiers fonctionne sous Linux. Barrier ne prend pas en charge Wayland[^breadme], et Input Leap ne partage actuellement pas le presse-papiers sous Linux avec Wayland[^ilreadme].
- **Vous ne voulez pas saisir de noms d’écran ni d’adresses.** Dans RoamKey, l’ordinateur principal trouve lui-même les autres ordinateurs sur le réseau local. Un nouvel ordinateur ne reçoit rien tant que vous ne l’avez pas fait glisser dans la disposition.
- **Vous copiez des fichiers entre un Mac et un PC Windows.** RoamKey copie des fichiers et des dossiers entre macOS et Windows ; sous Windows, c’est nouveau et cela demande davantage de tests. Voir [Copier des fichiers](/docs/copying-files/).
- **Vous voulez un chiffrement sans interrupteur.** RoamKey chiffre toujours la saisie du clavier et de la souris avec DTLS et les fichiers avec TLS. [Chiffrement](/docs/encryption/) décrit ce que cela protège.

## Comment passer de l’un à l’autre

Si vous voulez rester proche de ce que vous avez, regardez d’abord Deskflow : son README indique que Deskflow à partir de la v1.17.0.96 est compatible par le réseau avec Input Leap et Barrier[^dreadme]. Voir [Comparaison de RoamKey et de Deskflow](/compare/deskflow/).

Avec RoamKey, chaque ordinateur doit exécuter RoamKey : tous les ordinateurs changent donc ensemble :

1. Installez RoamKey sur chaque ordinateur depuis la [page de téléchargement](/download/).
2. Cliquez sur **Devenir l’ordinateur principal** sur l’ordinateur qui a le clavier et la souris, puis faites glisser chacun des autres dans la disposition. [Premiers pas](/docs/getting-started/) donne les détails.

Les noms d’écran ne sont pas nécessaires : chaque ordinateur apparaît sous son propre nom. Tous les programmes sont dans [l’aperçu](/compare/software-kvm-overview/).

![RoamKey : Trois ordinateurs côte à côte dans la zone de disposition, chacun sous son propre nom, avec l’ordinateur principal au milieu](/media/window-three.en.webp)

[^ilreadme]: Dépôt Input Leap, README et avis d’archivage, <https://github.com/input-leap/input-leap>.
[^illicense]: Dépôt Input Leap, fichier de licence, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, notes de version de la v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: Interface GitHub, dernière version d’Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: Interface GitHub, commits d’Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Dépôt Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Dépôt Barrier, fichier de licence, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notes de version de la v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interface GitHub, dernière version de Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: Interface GitHub, commits de Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: Interface GitHub, dépôt Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Dépôt Deskflow, README, <https://github.com/deskflow/deskflow>.

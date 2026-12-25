---
title: Comparaison de RoamKey et de Deskflow
description: RoamKey et Deskflow sont tous deux libres et gratuits. Cette page compare systèmes, presse-papiers, chiffrement, configuration et maintenance, avec des sources pour Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette comparaison à côté du logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey et Deskflow sont tous deux des programmes libres et gratuits qui partagent un clavier et une souris, et Deskflow, comme RoamKey, chiffre la connexion par défaut[^dreadme]. La principale différence oppose portée et configuration. Deskflow liste davantage de systèmes, dont FreeBSD et les Mac Intel, et déclare une compatibilité réseau avec Input Leap, Barrier et Synergy 1[^dreadme]. RoamKey trouve lui-même les autres ordinateurs et a des installateurs signés pour macOS et Windows. Deskflow s’adresse à ceux qui ont besoin de ces systèmes ou de cette compatibilité. RoamKey s’adresse à ceux qui ont des Mac, des PC Windows et des bureaux Linux Wayland et ne veulent pas saisir d’adresses.

![RoamKey : Le pointeur passe d’un Mac à un ordinateur Windows, du texte y est saisi avec le même clavier, puis le pointeur revient](/media/mac-windows.webp)

## Côte à côte

| | RoamKey | Deskflow |
| --- | --- | --- |
| Prix et licence | Gratuit. GPL-3.0-or-later. Aucune offre payante. | Libre et gratuit, sous GPL-2.0 avec une exception OpenSSL[^dreadme]. |
| Systèmes d’exploitation | Installateurs pour macOS 15 ou ultérieur sur Apple silicon et pour Windows 10 ou ultérieur en 64 bits. Linux se compile depuis les sources : GNOME 45 ou ultérieur, KDE Plasma 6.1 ou ultérieur et la plupart des compositeurs basés sur wlroots. Sous X11, un ordinateur Linux peut être contrôlé mais ne peut pas contrôler d’autres ordinateurs. | Windows 10 v1809 ou supérieur. macOS 13 ou supérieur pour les versions du projet destinées à Apple silicon ; macOS 12 ou supérieur pour les Mac Intel ou les compilations locales. Linux exige libei 1.3+ et libportal 0.8+ pour le serveur et le client, et Qt 6.7+ pour l’interface ; pour les systèmes qui ne le satisfont pas, le README suggère Flatpak. FreeBSD est officiellement pris en charge. Wayland est pris en charge, avec la remarque « Some features may be unavailable or broken on Wayland »[^dreadme]. |
| Compte ou matériel particulier | Aucun compte. L’ordinateur principal est celui auquel le clavier et la souris sont branchés. | Non vérifié. Les pages que nous avons lues ne mentionnent ni compte ni matériel particulier. |
| Presse-papiers et fichiers | Texte brut, jusqu’à 100 Mio par copie. Fichiers et dossiers sous macOS et Windows (nouveau sous Windows, à tester davantage ; pas encore sous Linux). Les images et le texte enrichi ne sont pas synchronisés. | Le partage du presse-papiers est pris en charge[^dreadme]. Un réglage limite la taille du presse-papiers, en mégaoctets, et un autre désactive le partage du presse-papiers[^dconfig]. Les notes de la v1.27.0 listent la prise en charge du presse-papiers pour Wayland[^d127]. Quels formats, comme le texte et les images : Non vérifié. Copie ou glissement de fichiers : Non vérifié. |
| Chiffrement | Toujours activé : DTLS pour la saisie du clavier et de la souris, TLS pour les fichiers. Chaque ordinateur a son propre certificat. | Le chiffrement TLS est activé par défaut[^dreadme]. Le réglage `tlsEnabled` a pour valeur par défaut `true`[^dconfig]. |
| Configuration | Ouvrez RoamKey sur chaque ordinateur et cliquez sur **Devenir l’ordinateur principal** sur celui qui a le clavier et la souris. Les autres sont trouvés d’eux-mêmes ; faites glisser chacun d’eux dans la disposition. Les installateurs sont signés, et l’application macOS est notarisée par Apple. | Une interface et un fichier de configuration en texte brut ; on donne au client l’adresse IP ou le nom d’hôte du serveur[^dconfig]. Pas de détection automatique, et le projet n’a pas l’intention d’en développer une, d’après une page du wiki marquée comme exacte en octobre 2024[^forks]. Il peut fonctionner en ligne de commande sans l’interface[^dwiki]. Le README indique que macOS signale les applications non signées comme endommagées, parce que le projet n’utilise pas de certificat Apple pour la notarisation, et que Windows exige que le Microsoft Visual C++ Redistributable soit installé séparément[^dreadme]. Disposer les ordinateurs par glisser-déposer : Non vérifié. |
| Maintenance | Version 0.19.2, sortie le 2026-12-25. La première version publique était la 0.19.0, sortie le 2026-12-22. RoamKey ne se met pas à jour tout seul. | Dernière version v1.27.0, publiée le 2026-10-01[^dlatest]. Une version préliminaire continue, « Continuous v1.27.0.38 », est datée du 2026-12-23[^dreleases]. Le dépôt n’est pas archivé, et son dernier push date du 2026-12-23[^drepo]. |

## Quand Deskflow est le meilleur choix

- **Il vous faut un système que RoamKey ne couvre pas.** Deskflow nomme Windows, macOS, Linux et des systèmes dérivés de BSD, prend officiellement en charge FreeBSD, et prend en charge les Mac Intel à partir de macOS 12[^dreadme]. RoamKey n’a d’installateurs que pour les Mac Apple silicon et Windows 64 bits.
- **Certains de vos ordinateurs exécutent déjà un programme apparenté.** Deskflow, à partir de la v1.17.0.96, est compatible par le réseau avec Input Leap, Barrier et Synergy 1 ; Synergy 3 n’est pas encore compatible[^dreadme]. Avec RoamKey, chaque ordinateur doit exécuter RoamKey.
- **Vous ne voulez pas compiler depuis les sources sous Linux.** Pour les systèmes Linux qui ne satisfont pas ses exigences en bibliothèques, le README de Deskflow suggère le Flatpak[^dreadme]. RoamKey n’a pas encore de paquet Linux.
- **Vous voulez fixer vous-même la limite du presse-papiers.** Deskflow a un réglage pour la limite de taille du presse-papiers, comptée en mégaoctets[^dconfig]. Dans RoamKey, la limite du texte est fixée à 100 Mio par copie, et un texte plus long n’est pas envoyé.
- **Vous appréciez une longue histoire.** Deskflow a d’abord été créé sous le nom de Synergy en 2001 par Chris Schoeneman[^dreadme]. C’est le projet amont officiel de Synergy, qui le parraine en contribuant du code et en apportant un soutien financier[^drel].

## Quand RoamKey est le meilleur choix

- **Vous ne voulez pas saisir d’adresses.** Dans RoamKey, l’ordinateur principal trouve lui-même les autres ordinateurs sur le réseau local, et un nouvel ordinateur ne reçoit rien tant que vous ne l’avez pas fait glisser dans la disposition. D’après son wiki, Deskflow n’a pas de détection automatique[^forks].
- **Vous voulez des installateurs qui s’ouvrent sans étapes supplémentaires.** L’application RoamKey pour macOS est signée avec un Developer ID et notarisée par Apple, et l’installateur Windows est signé et ne demande aucun droit d’administrateur. Pour Deskflow, voir les remarques sur la notarisation et sur le Visual C++ Redistributable dans son README[^dreadme].
- **Vos bureaux Linux utilisent Wayland.** RoamKey peut contrôler et être contrôlé sous Wayland avec GNOME 45 ou ultérieur, KDE Plasma 6.1 ou ultérieur et la plupart des compositeurs basés sur wlroots, et le texte du presse-papiers y fonctionne. Le README de Deskflow indique que Wayland est pris en charge et que certaines fonctions peuvent être indisponibles ou défaillantes sous Wayland[^dreadme]. RoamKey a ses propres limites sous Linux : pas encore de copie de fichiers, et ni les longs textes ni la disposition de plusieurs ordinateurs n’y ont été testés.

![RoamKey : La fenêtre de l’ordinateur principal avec un ordinateur connecté dans la zone de disposition et, en dessous, les cartes de deux nouveaux ordinateurs en attente d’ajout](/media/window-allow.en.webp)

## Comment passer de l’un à l’autre

Deskflow se configure avec un serveur et des clients, et chaque client reçoit l’adresse du serveur[^dconfig]. RoamKey n’a pas d’adresses à saisir : vous choisissez l’ordinateur principal, c’est-à-dire l’ordinateur qui a le clavier et la souris, et il trouve les autres.

1. Installez RoamKey sur chaque ordinateur, depuis la [page de téléchargement](/download/) ou, sous Linux, en [compilant depuis les sources](/docs/building-from-source/).
2. Suivez [Premiers pas](/docs/getting-started/) : **Devenir l’ordinateur principal**, puis faites glisser les autres dans la disposition.

Si un ordinateur n’est pas trouvé, RoamKey peut aussi l’ajouter par adresse IP ; voir [Ajouter un ordinateur](/docs/adding-a-computer/). Les autres programmes sont dans [l’aperçu](/compare/software-kvm-overview/).

[^dreadme]: Dépôt Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Dépôt Deskflow, documentation de configuration, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, notes de version de la v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki de Deskflow, « Project Forks », <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki de Deskflow, page d’accueil, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki de Deskflow, « Relationship with Synergy », <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: Interface GitHub, dernière version de Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: Interface GitHub, versions de Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: Interface GitHub, dépôt Deskflow, <https://api.github.com/repos/deskflow/deskflow>.

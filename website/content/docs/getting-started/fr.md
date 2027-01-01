---
title: Comment configurer RoamKey sur deux ordinateurs ou plus
description: Ouvrez RoamKey sur chaque ordinateur, désignez-en un comme ordinateur principal, faites glisser les autres dans la disposition et passez le bord de l’écran. Avec les trois rôles.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Le titre de cette page sur la première configuration, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Ouvrez RoamKey sur chaque ordinateur. Sur celui qui a le clavier et la souris, cliquez sur **Devenir l’ordinateur principal**. Les autres ordinateurs apparaissent d’eux-mêmes, et vous faites glisser dans la disposition chacun de ceux que vous reconnaissez. Poussez ensuite le pointeur au-delà du bord de l’écran pour contrôler l’ordinateur voisin. Vous n’avez aucune adresse à saisir.

## Avant de commencer

Installez RoamKey sur chaque ordinateur ; voir [Installer RoamKey](/docs/installation/). Les ordinateurs doivent être sur le même réseau local. N’utilisez RoamKey que sur un réseau de confiance ; les raisons sont dans [Comment RoamKey chiffre la connexion](/docs/encryption/).

![La fenêtre de RoamKey avant toute connexion : le nom et l’adresse de l’ordinateur et le bouton « Devenir l’ordinateur principal »](/media/window-home.en.webp)

## Configurer l’ordinateur principal et connecter les autres

1. Ouvrez RoamKey sur chaque ordinateur. Chacun affiche la même petite fenêtre : le nom de l’ordinateur, son adresse sur le réseau local, un bouton **Devenir l’ordinateur principal** et l’indication « L’ordinateur principal est celui qui a le clavier et la souris ». La ligne d’état indique « En attente d’un ordinateur principal… ».
2. Sur l’ordinateur auquel le clavier et la souris sont branchés, cliquez sur **Devenir l’ordinateur principal**. La fenêtre s’agrandit et affiche « Recherche d’ordinateurs à proximité… ».
3. Les autres ordinateurs apparaissent un à un dans cette fenêtre, sous forme de cartes dans une section **Ordinateurs en attente d’ajout** sous la zone de disposition. L’état de chaque carte indique « En attente d’ajout ». Un ordinateur qui n’a encore jamais rejoint un ordinateur principal n’a rien à confirmer de son côté, mais l’ordinateur principal ne s’y connecte pas encore.
4. Faites glisser la carte de chaque ordinateur que vous reconnaissez dans la disposition au-dessus, et relâchez là où vous voulez placer cet ordinateur. L’ordinateur principal s’y connecte, place sa vignette à cet endroit et le mémorise. Ensuite, il se connecte tout seul et on ne vous redemande rien. Le bouton de fermeture d’une carte (**Ne pas ajouter**) laisse l’ordinateur non connecté et retire la carte.
5. Faites glisser les vignettes jusqu’à ce qu’elles correspondent à la place des ordinateurs sur votre bureau.
6. Déplacez le pointeur au-delà du bord d’écran où la vignette d’un ordinateur touche celle de cet ordinateur. Le clavier et la souris contrôlent alors cet ordinateur. Vous pouvez continuer : pour atteindre une vignette située plus loin, on franchit à son tour le bord de cet ordinateur.

![Clic sur « Devenir l’ordinateur principal », puis glissement des cartes de deux ordinateurs dans la disposition, où elles deviennent des vignettes connectées](/media/setup.en.webp)

Les étapes 3 et 4 sont décrites en détail dans [Ajouter un ordinateur](/docs/adding-a-computer/), l’étape 5 dans [Disposer vos ordinateurs](/docs/arranging-computers/). Un ordinateur qui appartient déjà à un autre ordinateur principal, ou qui demande d’abord votre accord, se comporte différemment ; voir [Qui peut contrôler un ordinateur](/docs/who-may-control/).

## Après la première configuration

Fermer la fenêtre ne déconnecte rien : RoamKey continue de tourner dans la barre des menus ou dans la zone de notification.

Un ordinateur qui ouvre RoamKey plus tard, alors que la fenêtre de l’ordinateur principal est affichée, apparaît de lui-même sous forme de carte en attente d’ajout. Cliquez sur **Rechercher** si l’un d’eux a été manqué.

Si la détection automatique ne trouve pas un ordinateur, par exemple sur un Wi-Fi invité qui empêche les appareils de se voir, ajoutez-le à la main. Voir [Ajouter un ordinateur par son adresse IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Les trois rôles

Chaque ordinateur est dans exactement un de ces trois états.

| Rôle | Ce que vous voyez | Ce que cela signifie |
| --- | --- | --- |
| En attente | L’écran d’accueil avec **Devenir l’ordinateur principal** | Rien n’est partagé. L’ordinateur peut être trouvé par un ordinateur principal. |
| Ordinateur principal | Une fenêtre plus grande avec la zone de disposition (une vignette par ordinateur), dessous une section **Ordinateurs en attente d’ajout** avec une carte pour chaque nouvel ordinateur, **Rechercher** et **Ne plus être l’ordinateur principal** | Le clavier et la souris sont branchés ici. Seuls le clavier et la souris de l’ordinateur principal peuvent passer sur d’autres ordinateurs. L’ordinateur principal garde une connexion ouverte avec chaque ordinateur activé, si bien que chaque vignette indique s’il est connecté. Un ordinateur qui n’a pas encore été ajouté n’est pas connecté. |
| Contrôlé | « Connecté à l’ordinateur principal », le nom de l’ordinateur principal, **Prendre le rôle d’ordinateur principal** et **Déconnecter** | Un ordinateur principal contrôle cet ordinateur ; le clavier, la souris, le presse-papiers et les fichiers sont partagés. Le clavier et la souris de cet ordinateur ne servent qu’à lui-même. |

![La fenêtre d’un ordinateur contrôlé : connecté à son ordinateur principal, avec les boutons « Déconnecter » et « Prendre le rôle d’ordinateur principal »](/media/window-member.en.webp)

Pour transférer le rôle d’ordinateur principal à un ordinateur contrôlé, voir [Faire d’un autre ordinateur l’ordinateur principal](/docs/changing-the-host/).

## Ne plus être l’ordinateur principal

**Ne plus être l’ordinateur principal** ramène l’ordinateur principal à l’écran d’accueil, et les ordinateurs qu’il contrôlait repassent en attente. Les connexions créées par l’ordinateur principal restent dans ses réglages, désactivées, de même que la disposition. Les positions sont toujours là la prochaine fois que cet ordinateur devient l’ordinateur principal.

Les connexions que vous aviez configurées à la main dans une version antérieure continuent de fonctionner dans les deux sens comme avant ; voir [Mise à jour](/docs/installation/#upgrade-to-a-new-version).
